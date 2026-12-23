//! Compiles all published styles, modules and locales with citeprocx.
//!
//! The parsers run in this process and not in a sandbox. They contain no
//! `unsafe` code and do no input or output.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use citeprocx::{Limits, Locale, StyleFile};

use crate::engine::Paths;

type Outcome = Result<Vec<String>, String>;

/// Compiles one kind of file and returns the number of failures.
fn check(
    kind: &str,
    files: &[(String, Vec<u8>)],
    verbose: bool,
    parse: impl Fn(&[u8]) -> Outcome,
) -> usize {
    let (mut failed, mut warned) = (0, 0);
    let mut slowest = (Duration::ZERO, "");
    for (name, content) in files {
        let started = Instant::now();
        let outcome = parse(content);
        slowest = slowest.max((started.elapsed(), name));
        match outcome {
            Err(e) => {
                failed += 1;
                println!("{name}: {e}");
            }
            Ok(warnings) => {
                warned += usize::from(!warnings.is_empty());
                for w in warnings.iter().filter(|_| verbose) {
                    println!("{name}: warning: {w}");
                }
            }
        }
    }
    println!(
        "{kind}: {} of {} compile, {warned} with warnings; slowest {:.1} ms ({})",
        files.len() - failed,
        files.len(),
        slowest.0.as_secs_f64() * 1000.0,
        slowest.1
    );
    failed
}

fn style(content: &[u8]) -> Outcome {
    match StyleFile::parse(content, &Limits::default()) {
        Ok(StyleFile::Independent(style)) => {
            Ok(style.warnings().iter().map(ToString::to_string).collect())
        }
        Ok(StyleFile::Dependent(_)) => Ok(Vec::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn locale(content: &[u8]) -> Outcome {
    let locale = Locale::parse(content, &Limits::default());
    locale.map(|_| Vec::new()).map_err(|e| e.to_string())
}

/// Reads the files of a directory whose names have this start and end.
fn read(dir: &Path, start: &str, end: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let error = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    let entries = std::fs::read_dir(dir).map_err(|e| error(dir, e))?;
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if name.starts_with(start) && name.ends_with(end) {
            files.push((name, std::fs::read(&path).map_err(|e| error(&path, e))?));
        }
    }
    Ok(files)
}

pub fn run(paths: &Paths, verbose: bool) -> Result<(), String> {
    let dir = |name: &str| paths.upstream.join(name);
    let mut failed = check(
        "locales",
        &read(&dir("locales"), "locales-", ".xml")?,
        verbose,
        locale,
    );
    for (kind, name) in [
        ("independent styles", "styles"),
        ("dependent styles", "styles/dependent"),
        ("CSL-M styles", "csl-m-styles"),
        ("CSL-M modules", "csl-m-modules"),
    ] {
        failed += check(kind, &read(&dir(name), "", ".csl")?, verbose, style);
    }
    let fixtures = crate::fixture::read_all(&dir("test-suite/processor-tests/humans"))?;
    let styles: Vec<_> = fixtures
        .into_iter()
        .map(|f| {
            (
                f.name,
                f.job["style"]
                    .as_str()
                    .unwrap_or_default()
                    .as_bytes()
                    .to_vec(),
            )
        })
        .collect();
    failed += check("styles of the test suite", &styles, verbose, style);
    if failed > 0 {
        return Err(format!("{failed} files do not compile"));
    }
    Ok(())
}
