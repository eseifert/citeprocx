//! Runs an engine adapter as a sandboxed child process.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use serde_json::{Value, json};

#[derive(Clone)]
pub struct Paths {
    pub root: PathBuf,
    pub upstream: PathBuf,
    pub engines: PathBuf,
}

impl Paths {
    pub fn new() -> Self {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        Self::below(here.parent().unwrap_or(here).to_path_buf())
    }

    /// The paths in a copy of this repository.
    pub fn below(root: PathBuf) -> Self {
        let target = root.join("target");
        Paths {
            upstream: target.join("upstream"),
            engines: target.join("engines"),
            root,
        }
    }
}

#[derive(Clone)]
pub struct Spec {
    command: Vec<String>,
    /// The adapter accepts single edits, not only whole documents.
    pub steps: bool,
}

pub fn registry(paths: &Paths) -> Result<Value, String> {
    let path = paths.root.join("conformance/engines.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

impl Spec {
    pub fn find(name: &str, paths: &Paths) -> Result<Self, String> {
        let registry = registry(paths)?;
        let command = registry[name]["command"]
            .as_array()
            .ok_or(format!("no engine {name}"))?;
        let fill = |s: &str| {
            s.replace("{root}", &paths.root.to_string_lossy())
                .replace("{upstream}", &paths.upstream.to_string_lossy())
                .replace("{engines}", &paths.engines.to_string_lossy())
        };
        Ok(Spec {
            command: command.iter().filter_map(Value::as_str).map(fill).collect(),
            steps: registry[name]["steps"] != false,
        })
    }
}

pub struct Process {
    spec: Spec,
    running: Option<(Child, Receiver<String>)>,
    /// The thread that started it.
    starter: Option<std::thread::ThreadId>,
}

impl Process {
    pub fn new(spec: Spec) -> Self {
        Process {
            spec,
            running: None,
            starter: None,
        }
    }

    /// Starts the adapter with no network and a read-only file system.
    fn start(&self) -> Result<(Child, Receiver<String>), String> {
        let mut child = Command::new("bwrap")
            .args(["--unshare-all", "--die-with-parent", "--new-session"])
            .args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"])
            .args(["--tmpfs", "/tmp", "--setenv", "DENO_DIR", "/tmp/deno"])
            // The upstream files may themselves live below /tmp.
            .args(
                self.spec
                    .command
                    .iter()
                    .filter(|a| a.starts_with("/tmp/"))
                    .flat_map(|a| ["--ro-bind".to_owned(), a.clone(), a.clone()]),
            )
            .arg("--")
            .args(&self.spec.command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot start bwrap (bubblewrap): {e}"))?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let (send, receive) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Ok((child, receive))
    }

    fn ensure_running(&mut self) -> Result<(), String> {
        if self.running.is_none() {
            self.running = Some(self.start()?);
            self.starter = Some(std::thread::current().id());
        }
        Ok(())
    }

    /// Sends one job. A crash or a timeout is an error answer, and the next
    /// job gets a new process.
    pub fn ask(&mut self, job: &Value, timeout: Duration) -> Value {
        if let Err(e) = self.ensure_running() {
            return json!({ "error": e });
        }
        let Some((child, receive)) = &mut self.running else {
            return json!({ "error": "not running" });
        };
        let sent = child.stdin.as_mut().is_some_and(|stdin| {
            writeln!(stdin, "{job}")
                .and_then(|()| stdin.flush())
                .is_ok()
        });
        let problem = match receive.recv_timeout(timeout) {
            Ok(line) => match serde_json::from_str::<Value>(&line) {
                Ok(mut answer) => {
                    answer["peak_kb"] = peak_kb(child.id()).into();
                    return answer;
                }
                Err(e) => format!("bad answer: {e}"),
            },
            Err(RecvTimeoutError::Timeout) => format!("timeout after {} s", timeout.as_secs()),
            Err(RecvTimeoutError::Disconnected) if sent => "crash".to_owned(),
            Err(RecvTimeoutError::Disconnected) => "engine does not start".to_owned(),
        };
        self.stop();
        json!({ "error": problem })
    }

    fn stop(&mut self) {
        if let Some((mut child, _)) = self.running.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The largest resident memory that a process or one of its descendants has had
/// so far, in kB. All engines are measured like this, from the outside.
fn peak_kb(pid: u32) -> u64 {
    let read = |file: &str| std::fs::read_to_string(format!("/proc/{pid}/{file}"));
    let status = read("status").unwrap_or_default();
    let own = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|value| value.split_whitespace().next()?.parse::<u64>().ok());
    let children = read(&format!("task/{pid}/children")).unwrap_or_default();
    let children = children
        .split_whitespace()
        .filter_map(|id| id.parse::<u32>().ok());
    children.map(peak_kb).chain(own).max().unwrap_or(0)
}

/// Runs jobs on several processes of one engine. Answers keep the job order.
pub fn ask_all(spec: &Spec, jobs: &[Value], workers: usize, timeout: Duration) -> Vec<Value> {
    let workers = workers.clamp(1, jobs.len().max(1));
    let mut processes: Vec<_> = (0..workers).map(|_| Process::new(spec.clone())).collect();
    ask_with(&mut processes, jobs, timeout)
}

/// The same with processes that may already run and stay for the next jobs.
pub fn ask_with(processes: &mut [Process], jobs: &[Value], timeout: Duration) -> Vec<Value> {
    let count = processes.len().min(jobs.len());
    let processes = &mut processes[..count];
    // bubblewrap ends together with the thread that started it, so processes
    // that stay cannot be started below. If it fails, `ask` says why.
    for process in &mut *processes {
        let _ = process.ensure_running();
    }
    let next = &std::sync::atomic::AtomicUsize::new(0);
    let mut answers = vec![Value::Null; jobs.len()];
    std::thread::scope(|scope| {
        let handles: Vec<_> = processes
            .iter_mut()
            .map(|process| {
                scope.spawn(move || {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else { break };
                        done.push((i, process.ask(job, timeout)));
                    }
                    if process.starter == Some(std::thread::current().id()) {
                        process.stop();
                    }
                    done
                })
            })
            .collect();
        for handle in handles {
            for (i, answer) in handle.join().expect("worker thread") {
                answers[i] = answer;
            }
        }
    });
    answers
}
