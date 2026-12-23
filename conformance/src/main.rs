//! Scores CSL engines against the test suite. See `conformance/README.md`.

mod compare;
mod engine;
mod fixture;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Duration;

use compare::Verdict;
use engine::{Paths, Spec, ask_all};
use serde_json::{Value, json};

const USAGE: &str = "usage: conformance COMMAND
  fetch                        download the pinned test data
  build                        build the Rust engine adapters
  suite ENGINE [FILTER]        run the test suite; with FILTER, show differences";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let paths = Paths::new();
    let result = match args[..] {
        ["fetch"] => fetch(&paths),
        ["build"] => build(&paths),
        ["suite", engine] => suite(&paths, engine, None),
        ["suite", engine, filter] => suite(&paths, engine, Some(filter)),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{command:?}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?}: {status}"))
    }
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Downloads each repository at its pinned commit, all at the same time.
fn fetch(paths: &Paths) -> Result<(), String> {
    let pins = read_json(&paths.root.join("conformance/upstream.json"))?;
    let pins = pins.as_object().ok_or("upstream.json: not an object")?;
    std::thread::scope(|scope| {
        let handles: Vec<_> = pins
            .iter()
            .map(|(name, pin)| {
                scope.spawn(move || -> Result<(), String> {
                    let dir = paths.upstream.join(name);
                    let url = pin["url"].as_str().ok_or("no url")?;
                    let commit = pin["commit"].as_str().ok_or("no commit")?;
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let git =
                        |args: &[&str]| run(Command::new("git").arg("-C").arg(&dir).args(args));
                    git(&["init", "--quiet"])?;
                    git(&["fetch", "--quiet", "--depth=1", url, commit])?;
                    git(&[
                        "-c",
                        "advice.detachedHead=false",
                        "checkout",
                        "--quiet",
                        "--force",
                        commit,
                    ])?;
                    println!("{name} {commit}");
                    Ok(())
                })
            })
            .collect();
        handles
            .into_iter()
            .try_for_each(|h| h.join().expect("download thread"))
    })
}

/// Builds the adapters at the same time, each in its own target directory.
fn build(paths: &Paths) -> Result<(), String> {
    let registry = engine::registry(paths)?;
    let engines = registry.as_object().ok_or("engines.json: not an object")?;
    let dirs: Vec<&str> = engines
        .values()
        .filter_map(|e| e["build"].as_str())
        .collect();
    let jobs = (workers() / dirs.len().max(1)).max(1).to_string();
    std::thread::scope(|scope| {
        let handles: Vec<_> = dirs
            .iter()
            .map(|dir| {
                let mut cargo = Command::new("cargo");
                cargo
                    .args(["build", "--release", "--locked", "--jobs", &jobs])
                    .current_dir(paths.root.join("conformance/engines").join(dir))
                    .env("CARGO_TARGET_DIR", paths.engines.join(dir));
                scope.spawn(move || run(&mut cargo))
            })
            .collect();
        handles
            .into_iter()
            .try_for_each(|h| h.join().expect("build thread"))
    })
}

fn workers() -> usize {
    std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1))
}

fn save(paths: &Paths, kind: &str, engine: &str, report: &Value) -> Result<(), String> {
    let dir = paths.root.join("target/conformance");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{kind}-{engine}.json"));
    let text = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("details: {}", path.display());
    Ok(())
}

fn suite(paths: &Paths, engine: &str, filter: Option<&str>) -> Result<(), String> {
    let dir = paths.upstream.join("test-suite/processor-tests/humans");
    let mut fixtures = fixture::read_all(&dir)?;
    if let Some(filter) = filter {
        fixtures.retain(|f| f.name.contains(filter));
    }
    let jobs: Vec<Value> = fixtures.iter().map(|f| f.job.clone()).collect();
    let spec = Spec::find(engine, paths)?;
    let answers = ask_all(&spec, &jobs, workers(), Duration::from_secs(20));

    let mut groups: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut report = serde_json::Map::new();
    let (mut exact, mut equivalent, mut errors) = (0, 0, 0);
    for (f, answer) in fixtures.iter().zip(&answers) {
        let error = answer["error"].as_str();
        let verdict = if error.is_some() {
            Verdict::Different
        } else {
            compare::fixture(f, answer)
        };
        let group = groups
            .entry(f.name.split('_').next().unwrap_or_default())
            .or_default();
        group.1 += 1;
        let state = match verdict {
            Verdict::Exact => "exact",
            Verdict::Equivalent => "equivalent",
            Verdict::Different if error.is_some() => "error",
            Verdict::Different => "different",
        };
        match verdict {
            Verdict::Exact => exact += 1,
            Verdict::Equivalent => equivalent += 1,
            Verdict::Different => errors += usize::from(error.is_some()),
        }
        if verdict == Verdict::Different {
            let actual = error.map_or_else(|| compare::actual(f, answer), str::to_owned);
            if filter.is_some() {
                println!(
                    "--- {} ({state})\nexpected: {}\nactual:   {actual}",
                    f.name, f.expected
                );
            }
            report.insert(f.name.clone(), json!({ "state": state, "actual": actual }));
        } else {
            group.0 += 1;
            report.insert(f.name.clone(), json!({ "state": state }));
        }
    }
    let total = fixtures.len();
    let passed = exact + equivalent;
    println!(
        "{engine}: {passed} of {total} pass ({exact} exact, {equivalent} equivalent), {errors} errors"
    );
    if filter.is_some() {
        return Ok(());
    }
    let weak: Vec<String> = groups
        .iter()
        .filter(|(_, (p, t))| p < t)
        .map(|(name, (p, t))| format!("{name} {p}/{t}"))
        .collect();
    println!("groups with failures: {}", weak.join(", "));
    save(paths, "suite", engine, &Value::Object(report))
}
