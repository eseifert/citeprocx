//! Keeps the answers of citeproc-js, which takes most of the time of a
//! comparison and always answers the same.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::engine::{Paths, Spec, ask_all};
use crate::{read_json, workers};

/// The answers to these jobs. They are only taken from the last run if the
/// jobs, the engine, its adapter and the locales are the same byte for byte.
pub fn answers(paths: &Paths, jobs: &[Value]) -> Result<Vec<Value>, String> {
    let known = file(paths, jobs)?;
    if known.exists()
        && let Value::Array(answers) = read_json(&known)?
        && answers.len() == jobs.len()
    {
        return Ok(answers);
    }
    let spec = Spec::find("citeproc-js", paths)?;
    let answers = ask_all(&spec, jobs, workers(), Duration::from_secs(20));
    // These depend on the machine and must be tried again.
    let is_final = |answer: &Value| {
        let error = answer["error"].as_str().unwrap_or_default();
        !["timeout", "crash", "engine", "cannot start", "bad answer"]
            .iter()
            .any(|cause| error.starts_with(cause))
    };
    if answers.iter().all(is_final) {
        let write = |text: String| std::fs::write(&known, text).map_err(|e| e.to_string());
        write(Value::Array(answers.clone()).to_string())?;
    }
    Ok(answers)
}

/// The file for the answers. Its name contains a hash of everything that they
/// depend on.
fn file(paths: &Paths, jobs: &[Value]) -> Result<PathBuf, String> {
    let mut hasher = DefaultHasher::new();
    let read = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let adapter = paths.root.join("conformance/engines/citeproc-js");
    let mut files = vec![
        paths.root.join("conformance/engines.json"),
        // It pins the style modules.
        paths.root.join("conformance/upstream.json"),
        adapter.join("main.mjs"),
        adapter.join("serve.mjs"),
        paths.upstream.join("citeproc-js/citeproc_commonjs.js"),
    ];
    let locales = paths.upstream.join("locales");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&locales)
        .map_err(|e| format!("{}: {e}", locales.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "xml"))
        .collect();
    names.sort();
    files.append(&mut names);
    for path in files {
        path.hash(&mut hasher);
        read(&path)?.hash(&mut hasher);
    }
    for job in jobs {
        job.to_string().hash(&mut hasher);
    }
    let dir = paths.root.join("target/conformance/reference");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{:016x}.json", hasher.finish())))
}
