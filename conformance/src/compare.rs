//! Compares engine output with an expected text.

use crate::fixture::Fixture;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Identical, apart from white space at the ends and between block tags.
    Exact,
    /// Identical after unifying the spelling of character entities, and for
    /// batch engines without the marks for changed citations.
    Equivalent,
    Different,
}

/// Removes the line breaks and indentation around block tags. The suite wraps
/// bibliographies for readability; engines do not.
fn join_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    for line in html.trim().split('\n') {
        let line = line.trim_end_matches('\r');
        let text = line.trim_start();
        let block = text.starts_with("<div") || text.starts_with("</div");
        if block {
            out.truncate(out.trim_end_matches('\n').len());
        }
        if out.is_empty() || block || out.ends_with("</div>") {
            out.push_str(text);
        } else {
            out.push('\n');
            out.push_str(line);
        }
    }
    out
}

/// Spells the characters that HTML must escape in one way.
fn unify_entities(html: &str) -> String {
    let mut out = html.to_owned();
    for (from, to) in [
        ("&#38;", "&"),
        ("&amp;", "&"),
        ("&#60;", "&lt;"),
        ("&#62;", "&gt;"),
        ("&#34;", "\""),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&#160;", "\u{a0}"),
    ] {
        out = out.replace(from, to);
    }
    out
}

pub fn texts(expected: &str, actual: &str, bibliography: bool) -> Verdict {
    let clean = |s: &str| {
        if bibliography {
            join_blocks(s)
        } else {
            s.trim().to_owned()
        }
    };
    let (expected, actual) = (clean(expected), clean(actual));
    if expected == actual {
        Verdict::Exact
    } else if unify_entities(&expected) == unify_entities(&actual) {
        Verdict::Equivalent
    } else {
        Verdict::Different
    }
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// The text of an engine's answer in the form of the suite's `RESULT` section.
pub fn actual(fixture: &Fixture, answer: &Value) -> String {
    if fixture.bibliography {
        return answer["bibliography"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
    }
    let citations = strings(&answer["citations"]);
    if !fixture.steps {
        return citations.join("\n");
    }
    let updated = answer["updated"].as_array();
    let lines: Vec<String> = citations
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let mark = match updated {
                Some(u) if u.get(i) == Some(&Value::Bool(true)) => ">>",
                _ => "..",
            };
            format!("{mark}[{i}] {text}")
        })
        .collect();
    lines.join("\n")
}

pub fn fixture(fixture: &Fixture, answer: &Value) -> Verdict {
    let actual = actual(fixture, answer);
    if fixture.steps && answer["updated"].is_null() {
        let unmark = |s: &str| {
            let line = |l: &str| {
                l.strip_prefix(">>[")
                    .map_or(l.to_owned(), |r| format!("..[{r}"))
            };
            s.trim().lines().map(line).collect::<Vec<_>>().join("\n")
        };
        return match texts(&unmark(&fixture.expected), &actual, false) {
            Verdict::Different => Verdict::Different,
            _ => Verdict::Equivalent,
        };
    }
    texts(&fixture.expected, &actual, fixture.bibliography)
}

/// Counts the citations that agree, and all expected citations.
pub fn lines(expected: &Value, actual: &Value) -> (usize, usize) {
    let (expected, actual) = (strings(expected), strings(actual));
    let same = |(e, a): &(&&str, &&str)| texts(e, a, false) != Verdict::Different;
    (
        expected.iter().zip(&actual).filter(same).count(),
        expected.len(),
    )
}

/// Counts the bibliography entries that agree in any position, and all
/// expected entries. The order of entries shows in whole-style agreement.
pub fn entries(expected: &Value, actual: &Value) -> (usize, usize) {
    let split = |v: &Value| -> Vec<String> {
        let html = unify_entities(&join_blocks(v.as_str().unwrap_or_default()));
        let html = html.trim_end_matches("</div>");
        html.split("<div class=\"csl-entry\">")
            .skip(1)
            .map(|e| e.trim_end_matches("</div>").trim().to_owned())
            .collect()
    };
    let (expected, mut actual) = (split(expected), split(actual));
    let total = expected.len();
    let same = expected
        .iter()
        .filter(|e| {
            actual
                .iter()
                .position(|a| a == *e)
                .map(|i| actual.swap_remove(i))
                .is_some()
        })
        .count();
    (same, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_entries_in_any_order_but_only_once() {
        let bib = |entries: &[&str]| {
            let inner: String = entries
                .iter()
                .map(|e| format!("<div class=\"csl-entry\">{e}</div>\n"))
                .collect();
            Value::from(format!("<div class=\"csl-bib-body\">\n{inner}</div>"))
        };
        assert_eq!(
            entries(&bib(&["A", "B", "B"]), &bib(&["B", "A", "C"])),
            (2, 3)
        );
    }

    #[test]
    fn ignores_layout_white_space_but_not_text() {
        let wrapped = "<div class=\"a\">\n\n  <div>One\n  two</div>\n</div>";
        assert_eq!(
            texts(
                wrapped,
                "<div class=\"a\"><div>One\n  two</div></div>",
                true
            ),
            Verdict::Exact
        );
        assert_eq!(
            texts(wrapped, "<div class=\"a\"><div>One two</div></div>", true),
            Verdict::Different
        );
    }

    #[test]
    fn entity_spelling_is_equivalent_but_escaping_is_not() {
        assert_eq!(texts("A &#38; B", "A &amp; B", false), Verdict::Equivalent);
        assert_eq!(texts("&#60;i&#62;", "<i>", false), Verdict::Different);
    }

    #[test]
    fn markup_matters() {
        assert_eq!(texts("<i>A</i>", "A", false), Verdict::Different);
    }
}
