//! Reads values in the way in which many programs and people store them.

use std::borrow::Cow;

use crate::vocab::{ItemType, Variable};

/// The type of a reference. The address of a DOI answers a request for CSL-JSON
/// with the names that Crossref has for its types.
pub fn item_type(text: &str) -> Option<ItemType> {
    ItemType::parse(text).or(match text {
        "journal-article" => Some(ItemType::ArticleJournal),
        "proceedings-article" => Some(ItemType::PaperConference),
        "book-chapter" | "book-part" | "book-section" | "book-track" => Some(ItemType::Chapter),
        "edited-book" | "monograph" | "proceedings" | "reference-book" => Some(ItemType::Book),
        "reference-entry" => Some(ItemType::Entry),
        "dissertation" => Some(ItemType::Thesis),
        // These are preprints.
        "posted-content" => Some(ItemType::Article),
        "peer-review" => Some(ItemType::Review),
        "journal" | "journal-issue" | "journal-volume" => Some(ItemType::Periodical),
        _ => None,
    })
}

/// A text as its author wrote it, on a single line.
pub fn text(text: Cow<'_, str>) -> Cow<'_, str> {
    one_line(unescaped(text))
}

/// A text with `&` in place of `&amp;`, which is left over when a program takes
/// data out of XML or HTML. Sometimes this happens twice: `&amp;amp;`.
pub fn unescaped(text: Cow<'_, str>) -> Cow<'_, str> {
    // Nearly all texts end here, and looking for a single byte is fast.
    if !text.contains('&') {
        return text;
    }
    let mut parts = text.split("&amp;");
    let mut out = String::with_capacity(text.len());
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        out.push('&');
        out.push_str(part.trim_start_matches("amp;"));
    }
    Cow::Owned(out)
}

/// A text without line breaks and the indentation around them, which often
/// come from the XML of a publisher. A text that is borrowed from the JSON has
/// none, because they need an escape there.
pub fn one_line(text: Cow<'_, str>) -> Cow<'_, str> {
    let is_break = |c: char| matches!(c, '\t'..='\r');
    let whole = match text {
        Cow::Owned(text) if text.contains(is_break) => text,
        _ => return text,
    };
    let mut out = String::with_capacity(whole.len());
    let mut rest = whole.as_str();
    while let Some((front, behind)) = rest.split_once(is_break) {
        out.push_str(front.trim_end());
        rest = behind.trim_start();
        if !out.is_empty() && !rest.is_empty() {
            out.push(' ');
        }
    }
    Cow::Owned(out + rest)
}

/// The part of a text that belongs to the variable.
pub fn value(variable: Variable, text: &str) -> &str {
    let labels: &[&str] = match variable {
        Variable::Page => &["pp", "p"],
        Variable::Volume => &["vol"],
        Variable::Issue => &["no"],
        Variable::Doi => return doi(text),
        _ => return text,
    };
    let labels = labels.iter();
    let mut found = labels.filter_map(|label| behind_label(text.trim_start(), label));
    found.next().unwrap_or(text)
}

/// A DOI without the address or the label in front of it. All DOIs start with
/// "10.".
fn doi(text: &str) -> &str {
    let mut rest = text.trim();
    for prefix in [
        "doi:", "doi ", "https://", "http://", "dx.", "www.", "doi.org/", "doi:",
    ] {
        rest = strip_prefix(rest, prefix).unwrap_or(rest).trim_start();
    }
    if rest.starts_with("10.") { rest } else { text }
}

/// The number behind this label. A period may be missing, and so may a space
/// behind it, if a digit follows.
fn behind_label<'a>(text: &'a str, label: &str) -> Option<&'a str> {
    let rest = strip_prefix(text, label)?;
    let without_period = rest.strip_prefix('.').unwrap_or(rest);
    let number = without_period.trim_start();
    let has_period = without_period.len() < rest.len();
    let has_space = number.len() < without_period.len();
    let is_certain = match number.chars().next()? {
        '0'..='9' => has_period || has_space,
        _ => has_period && has_space,
    };
    is_certain.then_some(number)
}

fn strip_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let (start, rest) = text.split_at_checked(prefix.len())?;
    start.eq_ignore_ascii_case(prefix).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_types_of_crossref() {
        assert_eq!(item_type("book"), Some(ItemType::Book));
        assert_eq!(item_type("journal-article"), Some(ItemType::ArticleJournal));
        assert_eq!(item_type("component"), None);
    }

    #[test]
    fn puts_texts_on_one_line() {
        for (text, expected) in [
            ("a  b", "a  b"),
            ("a\n    b", "a b"),
            ("a \r\n\r\n<i>b</i>\tc", "a <i>b</i> c"),
            ("\n a\n", "a"),
            (" \n ", ""),
        ] {
            assert_eq!(one_line(text.to_owned().into()), expected);
        }
    }

    #[test]
    fn reads_escaped_ampersands() {
        for (text, expected) in [
            ("a & b", "a & b"),
            ("a &amp; b", "a & b"),
            ("&amp;&amp;amp;a&amp;amp;amp;", "&&a&"),
            ("&amp;lt; &lt; &amp &AMP; amp;", "&lt; &lt; &amp &AMP; amp;"),
        ] {
            assert_eq!(unescaped(text.into()), expected);
        }
        assert_eq!(super::text("a\n &amp;\n b".to_owned().into()), "a & b");
    }

    #[test]
    fn removes_labels() {
        for (variable, text, expected) in [
            (Variable::Page, "pp. 101-119", "101-119"),
            (Variable::Page, "p. xii", "xii"),
            (Variable::Page, "Pp 5", "5"),
            (Variable::Page, " p.5", "5"),
            (Variable::Page, "p. 5, p. 7", "5, p. 7"),
            (Variable::Volume, "Vol. 3", "3"),
            (Variable::Issue, "no. 4", "4"),
        ] {
            assert_eq!(value(variable, text), expected, "{text}");
        }
        for text in [
            "10.1/x",
            "https://www.doi.org/10.1/x",
            "https://doi.org/10.1/x",
            "http://dx.doi.org/10.1/x",
            "doi.org/10.1/x",
            "DOI: 10.1/x",
            "DOI 10.1/x",
            "doi:https://doi.org/10.1/x",
            " doi:10.1/x ",
        ] {
            assert_eq!(value(Variable::Doi, text), "10.1/x");
        }
        for (variable, text) in [
            (Variable::Doi, "https://doi.org/abc"),
            (Variable::Doi, "é"),
            (Variable::Page, "p5"),
            (Variable::Page, "p."),
            (Variable::Page, "p. "),
            (Variable::Page, "pp passim"),
            (Variable::Page, "é"),
            (Variable::Page, "vol. 5"),
            (Variable::Volume, "vol. "),
            (Variable::Issue, "November"),
            (Variable::Title, "p. 5"),
        ] {
            assert_eq!(value(variable, text), text);
        }
    }
}
