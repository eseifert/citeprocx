//! The list of tests that citeprocx is known to fail, with the reasons.

use std::collections::BTreeSet;

use serde_json::Value;

/// Compares the failed tests of a run with `known`, an object that lists test
/// names under each reason. Both kinds of difference are errors: a new failure,
/// and a test that passes or no longer exists but is still on the list.
pub fn check(known: &Value, failed: &BTreeSet<&str>) -> Result<(), String> {
    let reasons = known.as_object().ok_or("known failures: not an object")?;
    let mut listed = BTreeSet::new();
    let mut problems = Vec::new();
    for (reason, names) in reasons {
        let names = names.as_array().map(Vec::as_slice).unwrap_or_default();
        println!("known failures: {} {reason}", names.len());
        for name in names {
            let name = name.as_str().ok_or("known failures: a name is no text")?;
            if !listed.insert(name) {
                problems.push(format!("listed twice: {name}"));
            }
        }
    }
    let new = failed.difference(&listed).map(|n| format!("fails: {n}"));
    let old = listed.difference(failed);
    problems.extend(new);
    problems.extend(old.map(|n| format!("listed, but does not fail: {n}")));
    if problems.is_empty() {
        return Ok(());
    }
    problems.push("Fix the cause or update conformance/known-failures.json.".to_owned());
    Err(problems.join("\n"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finds_differences() {
        let known = json!({"needs sorting": ["a", "b"], "on purpose": ["c"]});
        let run = |failed: &[&str]| check(&known, &failed.iter().copied().collect());
        assert_eq!(run(&["a", "b", "c"]), Ok(()));
        let error = run(&["a", "b", "d"]).unwrap_err();
        assert!(error.starts_with("fails: d\nlisted, but does not fail: c\n"));
        let twice = json!({"x": ["a"], "y": ["a"]});
        let error = check(&twice, &BTreeSet::from(["a"])).unwrap_err();
        assert!(error.starts_with("listed twice: a\n"));
    }
}
