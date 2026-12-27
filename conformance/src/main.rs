//! Scores CSL engines against the test suite, compares them with citeproc-js
//! and measures their speed. See `conformance/README.md`.

mod cases;
mod changes;
mod check;
mod compare;
mod corpus;
mod difference;
mod document;
mod engine;
mod fixture;
mod known;
mod random;
mod ranking;
mod reduce;
mod reference;
mod whole;
mod workload;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Duration;

use compare::Verdict;
use engine::{Paths, Process, Spec, ask_all};
use serde_json::{Value, json};

const USAGE: &str = "usage: conformance COMMAND
  fetch                        download the pinned test data
  build                        build the Rust engine adapters
  check [--warnings]           compile all styles and locales with citeprocx
  cases [--update]             run the cases for the packages of all languages,
                               or write down the answers
  corpus ENGINE [FILTER]       run the cases of this project, whose files also
                               say what citeproc-js answers
  corpus --export DIRECTORY    write them in the format of the test suite
  suite ENGINE [FILTER]        run the test suite; with FILTER, show differences
  csl-m ENGINE [FILTER]        run the tests of CSL-M in the same way
  styles ENGINE...             compare with citeproc-js over the styles repository
  csl-m-styles ENGINE...       compare with it over the published styles of CSL-M
  reduce ENGINE FILE...        make documents that it renders differently than
                               citeproc-js as small as possible
  random ENGINE SEED COUNT [LANG]
                               do so for random documents in COUNT styles
  random-csl-m ENGINE SEED COUNT [LANG]
                               the same for the published styles of CSL-M
  changes REVISION             list how the texts differ from an older version
                               of citeprocx, such as v0.6.0
  bench ENGINE STYLE COUNT [document|append]
                               measure speed and memory
  prepare                      install the engines for other languages
  ranking [COUNT]              compare the conformance, speed and memory of
                               all engines";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let paths = Paths::new();
    let result = match args[..] {
        ["fetch"] => fetch(&paths, |_, _| true),
        ["build"] => build(&paths),
        ["check"] => check::run(&paths, false),
        ["check", "--warnings"] => check::run(&paths, true),
        ["cases"] => cases::run(&paths.root, false),
        ["cases", "--update"] => cases::run(&paths.root, true),
        ["corpus", "--export", dir] => corpus::export(&paths, dir),
        ["corpus", engine] => corpus::run(&paths, engine, ""),
        ["corpus", engine, filter] => corpus::run(&paths, engine, filter),
        ["suite", engine] => suite(&paths, Suite::Official, engine, None),
        ["suite", engine, filter] => suite(&paths, Suite::Official, engine, Some(filter)),
        ["csl-m", engine] => suite(&paths, Suite::CslM, engine, None),
        ["csl-m", engine, filter] => suite(&paths, Suite::CslM, engine, Some(filter)),
        ["styles", ref engines @ ..] if !engines.is_empty() => {
            styles(&paths, "styles", "sample.json", engines)
        }
        ["csl-m-styles", ref engines @ ..] if !engines.is_empty() => {
            styles(&paths, "csl-m-styles", "legal.json", engines)
        }
        ["reduce", engine, ref files @ ..] if !files.is_empty() => {
            reduce::run(&paths, engine, files)
        }
        [
            kind @ ("random" | "random-csl-m"),
            engine,
            seed,
            count,
            ref lang @ ..,
        ] if lang.len() <= 1 => {
            let is_csl_m = kind == "random-csl-m";
            random(&paths, engine, is_csl_m, seed, count, lang.first().copied())
        }
        ["changes", revision] => changes::list(&paths, revision),
        ["bench", engine, style, count] => bench(&paths, engine, style, count, Work::Document),
        ["bench", engine, style, count, "document"] => {
            bench(&paths, engine, style, count, Work::Document)
        }
        ["bench", engine, style, count, "append"] => {
            bench(&paths, engine, style, count, Work::Append)
        }
        ["prepare"] => ranking::prepare(&paths),
        ["ranking"] => ranking::print(&paths, 200),
        ["ranking", count] => number(count).and_then(|count| ranking::print(&paths, count)),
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

/// Downloads the wanted repositories at their pinned commits, all at the same
/// time.
fn fetch(paths: &Paths, is_wanted: impl Fn(&str, &str) -> bool) -> Result<(), String> {
    let pins = read_json(&paths.root.join("conformance/upstream.json"))?;
    let pins = pins.as_object().ok_or("upstream.json: not an object")?;
    std::thread::scope(|scope| {
        let handles: Vec<_> = pins
            .iter()
            .filter(|(name, pin)| is_wanted(name, pin["commit"].as_str().unwrap_or_default()))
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

/// The command that builds an adapter.
fn build_adapter(paths: &Paths, dir: &str, jobs: usize) -> Command {
    let mut cargo = Command::new("cargo");
    cargo
        .args([
            "build",
            "--release",
            "--locked",
            "--jobs",
            &jobs.to_string(),
        ])
        .current_dir(paths.root.join("conformance/engines").join(dir))
        .env("CARGO_TARGET_DIR", paths.engines.join(dir));
    cargo
}

/// Builds the adapters at the same time, each in its own target directory.
fn build(paths: &Paths) -> Result<(), String> {
    let registry = engine::registry(paths)?;
    let engines = registry.as_object().ok_or("engines.json: not an object")?;
    let dirs: Vec<&str> = engines
        .values()
        .filter_map(|e| e["build"].as_str())
        .collect();
    let jobs = (workers() / dirs.len().max(1)).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = dirs
            .iter()
            .map(|dir| {
                let mut cargo = build_adapter(paths, dir, jobs);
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

/// Shortens a message so that equal causes count as one.
fn cause(error: &str) -> String {
    error
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(70)
        .collect()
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Suite {
    /// The test suite of the CSL project.
    Official,
    /// The tests for CSL-M in the repository of citeproc-js.
    CslM,
}

/// Runs all fixtures of a test suite with `filter` in their name.
fn answers(
    paths: &Paths,
    suite: Suite,
    engine: &str,
    filter: Option<&str>,
) -> Result<Vec<(fixture::Fixture, Value)>, String> {
    let mut fixtures = match suite {
        Suite::Official => {
            let dir = paths.upstream.join("test-suite/processor-tests/humans");
            fixture::read_all(&dir, |_| true)?
        }
        Suite::CslM => {
            let dir = paths.upstream.join("citeproc-js/fixtures/local");
            fixture::read_all(&dir, fixture::is_csl_m)?
        }
    };
    if let Some(filter) = filter {
        fixtures.retain(|f| f.name.contains(filter));
    }
    let spec = Spec::find(engine, paths)?;
    let job = |f: &fixture::Fixture| match spec.steps {
        true => f.job.clone(),
        false => whole::job(&f.job),
    };
    let jobs: Vec<Value> = fixtures.iter().map(job).collect();
    let answers = ask_all(&spec, &jobs, workers(), Duration::from_secs(20));
    Ok(fixtures.into_iter().zip(answers).collect())
}

fn verdict(fixture: &fixture::Fixture, answer: &Value) -> Verdict {
    match answer["error"].as_str() {
        Some(_) => Verdict::Different,
        None => compare::fixture(fixture, answer),
    }
}

/// How many tests of a suite an engine passes, and how many there are.
fn rating(paths: &Paths, suite: Suite, engine: &str) -> Result<(usize, usize), String> {
    let answers = answers(paths, suite, engine, None)?;
    let passed = answers
        .iter()
        .filter(|(f, a)| verdict(f, a) != Verdict::Different);
    Ok((passed.count(), answers.len()))
}

fn suite(paths: &Paths, suite: Suite, engine: &str, filter: Option<&str>) -> Result<(), String> {
    let answers = answers(paths, suite, engine, filter)?;
    let mut groups: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut report = serde_json::Map::new();
    let mut failed: BTreeSet<&str> = answers.iter().map(|(f, _)| f.name.as_str()).collect();
    let (mut exact, mut equivalent, mut errors) = (0, 0, 0);
    for (f, answer) in &answers {
        let error = answer["error"].as_str();
        let verdict = verdict(f, answer);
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
            failed.remove(f.name.as_str());
            report.insert(f.name.clone(), json!({ "state": state }));
        }
    }
    let total = answers.len();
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
    let (kind, known) = match suite {
        Suite::Official => ("suite", "conformance/known-failures.json"),
        Suite::CslM => ("csl-m", "conformance/known-failures-csl-m.json"),
    };
    save(paths, kind, engine, &Value::Object(report))?;
    if engine != "citeprocx" {
        return Ok(());
    }
    known::check(&read_json(&paths.root.join(known))?, &failed)
}

/// The names of all files with an ending, without it and in order.
fn names_in(dir: &Path, ending: &str) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            Some(name.strip_suffix(ending)?.to_owned())
        })
        .collect();
    names.sort();
    Ok(names)
}

/// Renders the same document in all styles of a directory.
fn styles(paths: &Paths, kind: &str, sample: &str, engines: &[&str]) -> Result<(), String> {
    let sample = read_json(&paths.root.join("conformance/data").join(sample))?;
    let dir = paths.upstream.join(kind);
    let names = names_in(&dir, ".csl")?;
    let mut jobs = Vec::new();
    for name in &names {
        let style = std::fs::read_to_string(dir.join(format!("{name}.csl")))
            .map_err(|e| format!("{name}: {e}"))?;
        jobs.push(json!({
            "work": "document",
            "style": style,
            "items": sample["items"],
            "citations": sample["citations"],
            "modules": kind == "csl-m-styles",
        }));
    }
    let ask = |engine: &str| -> Result<Vec<Value>, String> {
        Ok(ask_all(
            &Spec::find(engine, paths)?,
            &jobs,
            workers(),
            Duration::from_secs(20),
        ))
    };
    let reference = reference::answers(paths, &jobs)?;
    engines.iter().try_for_each(|engine| {
        compare_styles(paths, (kind, engine), &names, &reference, &ask(engine)?)
    })
}

fn compare_styles(
    paths: &Paths,
    (kind, engine): (&str, &str),
    names: &[String],
    reference: &[Value],
    answers: &[Value],
) -> Result<(), String> {
    let mut causes: BTreeMap<String, usize> = BTreeMap::new();
    let mut report = serde_json::Map::new();
    let (mut both, mut errors, mut unusable) = (0, 0, 0);
    // Matching and total numbers of single citations and bibliography entries.
    let (mut cites, mut entries) = ((0, 0), (0, 0));
    let text = |a: &Value| {
        let lines: Vec<&str> = a["citations"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        (
            lines.join("\n"),
            a["bibliography"].as_str().unwrap_or_default().to_owned(),
        )
    };
    for ((name, want), got) in names.iter().zip(reference).zip(answers) {
        if want["error"].is_string() {
            unusable += 1;
            report.insert(name.clone(), json!({ "reference": want["error"] }));
            continue;
        }
        if let Some(e) = got["error"].as_str() {
            errors += 1;
            *causes.entry(cause(e)).or_default() += 1;
            report.insert(name.clone(), json!({ "error": e }));
            continue;
        }
        let (same, total) = compare::lines(&want["citations"], &got["citations"]);
        cites = (cites.0 + same, cites.1 + total);
        let (same, total) = compare::entries(&want["bibliography"], &got["bibliography"]);
        entries = (entries.0 + same, entries.1 + total);
        let ((want_cites, want_bib), (got_cites, got_bib)) = (text(want), text(got));
        let same_cites = compare::texts(&want_cites, &got_cites, false) != Verdict::Different;
        let same_bib = compare::texts(&want_bib, &got_bib, true) != Verdict::Different;
        both += usize::from(same_cites && same_bib);
        if !(same_cites && same_bib) {
            report.insert(name.clone(), json!({ "expected": want_cites + "\n" + &want_bib, "actual": got_cites + "\n" + &got_bib }));
        }
    }
    let compared = names.len() - unusable;
    println!(
        "{engine} and citeproc-js agree on {both} of {compared} whole styles, \
         {} of {} citations, {} of {} entries; {errors} errors; \
         citeproc-js fails on {unusable}",
        cites.0, cites.1, entries.0, entries.1
    );
    for (cause, count) in causes {
        println!("  {count} x {cause}");
    }
    save(paths, kind, engine, &Value::Object(report))
}

fn random(
    paths: &Paths,
    engine: &str,
    csl_m: bool,
    seed: &str,
    count: &str,
    lang: Option<&str>,
) -> Result<(), String> {
    let seed = seed.parse().map_err(|_| "SEED is not a number")?;
    random::run(paths, engine, csl_m, seed, number(count)?, lang)
}

fn number(count: &str) -> Result<usize, String> {
    count
        .parse()
        .map_err(|_| "COUNT is not a number".to_owned())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Work {
    /// A whole document at once.
    Document,
    /// One citation after the other.
    Append,
}

#[derive(Debug)]
struct Measured {
    fastest_ms: f64,
    peak_mb: f64,
    rounds: usize,
    /// The median time of the last citations if they were added one by one,
    /// which is the cost of an edit in a long document.
    edit_ms: Option<f64>,
}

/// Renders a synthetic document in several rounds. The inner error is one of
/// the engine.
fn measure(
    paths: &Paths,
    engine: &str,
    style: &str,
    count: usize,
    work: Work,
) -> Result<Result<Measured, String>, String> {
    let path = paths.upstream.join(format!("styles/{style}.csl"));
    let xml = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let items = workload::items(count);
    let citations = workload::citations(&items);
    let kind = match work {
        Work::Document => "document",
        Work::Append => "append",
    };
    let job = json!({ "work": kind, "style": xml, "items": items, "citations": citations });
    let spec = Spec::find(engine, paths)?;

    // A new process per round, so that memory and warm-up are comparable.
    let mut rounds = Vec::new();
    let started = std::time::Instant::now();
    while rounds.is_empty() || (rounds.len() < 5 && started.elapsed().as_secs() < 5) {
        let answer = Process::new(spec.clone()).ask(&job, Duration::from_secs(60));
        if let Some(e) = answer["error"].as_str() {
            return Ok(Err(cause(e)));
        }
        // An engine that leaves something out would look too fast.
        let is_text = |text: &Value| text.as_str().is_some_and(|text| !text.is_empty());
        let texts = answer["citations"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        if texts.len() != count || !texts.iter().all(is_text) || !is_text(&answer["bibliography"]) {
            return Ok(Err("incomplete output".to_owned()));
        }
        rounds.push(answer);
    }
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
    };
    // Other programs can only slow a round down, so the fastest one is the best
    // estimate on a busy machine.
    let fastest = |v: Vec<f64>| v.into_iter().fold(f64::INFINITY, f64::min);
    let field = |key: &str| {
        rounds
            .iter()
            .filter_map(|r| r[key].as_f64())
            .collect::<Vec<_>>()
    };
    let last = |r: &Value| {
        let all: Vec<f64> = r["append_us"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_f64)
            .collect();
        median(all[all.len().saturating_sub(50)..].to_vec())
    };
    Ok(Ok(Measured {
        fastest_ms: fastest(field("elapsed_us")) / 1000.0,
        peak_mb: median(field("peak_kb")) / 1024.0,
        rounds: rounds.len(),
        edit_ms: (work == Work::Append)
            .then(|| fastest(rounds.iter().map(last).collect()) / 1000.0),
    }))
}

fn bench(paths: &Paths, engine: &str, style: &str, count: &str, work: Work) -> Result<(), String> {
    let count = number(count)?;
    let mut line = format!("{engine:18} {style:28} {count:6} ");
    match measure(paths, engine, style, count, work)? {
        Err(e) => line += &format!("error: {e}"),
        Ok(m) => {
            let Measured {
                fastest_ms,
                peak_mb,
                rounds,
                ..
            } = m;
            line += &format!("{fastest_ms:10.1} ms {peak_mb:6.1} MB  {rounds} rounds");
            if let Some(edit) = m.edit_ms {
                line += &format!("  last edits {edit:.3} ms");
            }
        }
    }
    println!("{line}");
    Ok(())
}
