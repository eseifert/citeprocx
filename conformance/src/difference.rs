//! Finds the differences between two answers and gives equal ones the same
//! name, whatever the style and the references are.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::compare;

/// The place where a difference shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// The citation with this index.
    Citation(usize),
    Bibliography,
}

/// A text of citeproc-js and the one of the engine.
pub type Texts = (String, String);

pub struct Difference {
    /// The same for all texts that differ in a similar way.
    pub kind: String,
    pub texts: Texts,
    /// The ids of the entries that show it, if the engines name them.
    pub entries: Vec<String>,
}

impl Difference {
    fn new(kind: impl Into<String>, texts: Texts) -> Self {
        Difference {
            kind: kind.into(),
            texts,
            entries: Vec::new(),
        }
    }

    fn between(texts: Texts) -> Self {
        Self::new(kind(&texts), texts)
    }
}

/// Splits a text into tags, words and single other characters.
fn tokens(text: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let word = rest.find(|c: char| !c.is_alphanumeric());
        let len = match first {
            '<' => rest.find('>').map_or(1, |end| end + 1),
            c if c.is_alphanumeric() => word.unwrap_or(rest.len()),
            c => c.len_utf8(),
        };
        let (token, behind) = rest.split_at(len);
        tokens.push(token);
        rest = behind;
    }
    tokens
}

/// The pieces that differ between two lists of tokens, by their longest
/// common subsequence.
fn pieces(a: &[&str], b: &[&str]) -> Vec<Texts> {
    // `common[i][j]` is the length of the sequence behind these positions.
    let mut common = vec![vec![0_u32; b.len() + 1]; a.len() + 1];
    for (i, x) in a.iter().enumerate().rev() {
        for (j, y) in b.iter().enumerate().rev() {
            common[i][j] = match x == y {
                true => common[i + 1][j + 1] + 1,
                false => common[i + 1][j].max(common[i][j + 1]),
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut pieces = Vec::new();
    let mut piece = Texts::default();
    loop {
        let is_same = i < a.len() && j < b.len() && a[i] == b[j];
        if (is_same || (i, j) == (a.len(), b.len())) && piece != Texts::default() {
            pieces.push(std::mem::take(&mut piece));
        }
        if is_same {
            (i, j) = (i + 1, j + 1);
        } else if j == b.len() && i == a.len() {
            return pieces;
        } else if j == b.len() || (i < a.len() && common[i + 1][j] >= common[i][j + 1]) {
            piece.0 += a[i];
            i += 1;
        } else {
            piece.1 += b[j];
            j += 1;
        }
    }
}

/// Makes texts alike that only differ in their numbers and names.
fn pattern(text: &str) -> String {
    let token = |token: &str| {
        let mut chars = token.chars();
        let is_name = chars.next().is_some_and(char::is_uppercase)
            && chars.next().is_some_and(char::is_lowercase);
        if is_name {
            return "Xx".to_owned();
        }
        let mut out = String::new();
        for c in token.chars() {
            match c.is_ascii_digit() {
                true if out.ends_with('9') => {}
                true => out.push('9'),
                false => out.push(c),
            }
        }
        out
    };
    tokens(text).into_iter().map(token).collect()
}

/// A name for the difference between two texts, which is the same for all
/// texts that differ in a similar way.
fn kind((js, other): &Texts) -> String {
    // The first pieces are enough, and the work grows with the square.
    const LONGEST: usize = 2000;
    let (mut a, mut b) = (tokens(js), tokens(other));
    a.truncate(LONGEST);
    b.truncate(LONGEST);
    let name = |(a, b): &Texts| format!("'{}' > '{}'", pattern(a), pattern(b));
    let names: Vec<String> = pieces(&a, &b).iter().take(2).map(name).collect();
    names.join(", ")
}

/// The entries of a bibliography with the ids of their references. Not every
/// engine names them.
fn entries(answer: &Value) -> (Option<Vec<&str>>, Vec<String>) {
    let texts = compare::split(&answer["bibliography"]);
    let ids = answer["entry_ids"].as_array();
    let ids = ids.and_then(|ids| ids.iter().map(Value::as_str).collect::<Option<Vec<_>>>());
    let is_unique = |ids: &Vec<&str>| ids.iter().collect::<BTreeSet<_>>().len() == texts.len();
    (ids.filter(is_unique), texts)
}

/// Compares the entries of the same reference, wherever they stand, and the
/// order of the entries.
fn entry_differences(js: &Value, other: &Value) -> Vec<Difference> {
    let ((js_ids, js), (other_ids, other)) = (entries(js), entries(other));
    if js == other {
        return Vec::new();
    }
    let whole = |kind: &str| {
        let texts = (js.join("\n"), other.join("\n"));
        Difference::new(kind, texts)
    };
    let (Some(js_ids), Some(other_ids)) = (js_ids, other_ids) else {
        if js.len() != other.len() {
            return vec![whole("number of entries")];
        }
        let sorted = |list: &[String]| {
            let mut list = list.to_vec();
            list.sort();
            list
        };
        if sorted(&js) == sorted(&other) {
            return vec![whole("order of entries")];
        }
        let pairs = js.into_iter().zip(other).filter(|(a, b)| a != b);
        return pairs.map(Difference::between).collect();
    };
    let owned = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect();
    let mut found = Vec::new();
    let places: BTreeMap<&str, usize> = other_ids.iter().copied().zip(0..).collect();
    let mut common = Vec::new();
    for (id, text) in js_ids.iter().copied().zip(&js) {
        let Some(&place) = places.get(id) else {
            continue;
        };
        common.push((id, place));
        if *text != other[place] {
            let texts = (text.clone(), other[place].clone());
            let mut difference = Difference::between(texts);
            difference.entries = owned(&[id]);
            found.push(difference);
        }
    }
    if common.len() < js.len().max(other.len()) {
        let is_common = |id: &&&str| common.iter().any(|(other, _)| *other == **id);
        let all = js_ids.iter().chain(&other_ids);
        let first = all.copied().find(|id| !is_common(&id));
        let mut difference = whole("number of entries");
        difference.entries = owned(first.as_slice());
        found.push(difference);
    }
    let turned = common.windows(2).find(|pair| pair[0].1 > pair[1].1);
    if let Some(pair) = turned {
        let mut difference = whole("order of entries");
        difference.entries = owned(&[pair[0].0, pair[1].0]);
        found.push(difference);
    }
    found
}

/// The differences between two answers at a place.
pub fn differences(place: Place, js: &Value, other: &Value) -> Vec<Difference> {
    let error = |answer: &Value| answer["error"].as_str().map(crate::cause);
    if let (js, other) = (error(js), error(other))
        && (js.is_some() || other.is_some())
    {
        let texts = (js.unwrap_or_default(), other.unwrap_or_default());
        let is_one = texts.0.is_empty() || texts.1.is_empty();
        let kind = format!("error '{}' > '{}'", texts.0, texts.1);
        return match is_one && place == Place::Bibliography {
            true => vec![Difference::new(kind, texts)],
            false => Vec::new(),
        };
    }
    let Place::Citation(i) = place else {
        return entry_differences(js, other);
    };
    let text = |answer: &Value| {
        let text = answer["citations"][i].as_str().unwrap_or_default();
        compare::unify(text).trim().to_owned()
    };
    let texts = (text(js), text(other));
    match texts.0 == texts.1 {
        true => Vec::new(),
        false => vec![Difference::between(texts)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn kind(a: &str, b: &str) -> String {
        super::kind(&(a.to_owned(), b.to_owned()))
    }

    #[test]
    fn names_equal_kinds_equally() {
        assert_eq!(
            kind("(Doe 2005a)", "(Jane Doe 2005)"),
            "'' > 'Xx ', '9a' > '9'"
        );
        assert_eq!(
            kind("(Roe 1999b)", "(Ada Roe 1999)"),
            "'' > 'Xx ', '9b' > '9'"
        );
        assert_eq!(kind("<i>A</i>, b", "<i>A</i>; b"), "',' > ';'");
        assert_eq!(kind("a b", "a b c"), "'' > ' c'");
        assert_eq!(kind("ä < 5", "ä > 5"), "'<' > '>'");
    }

    #[test]
    fn finds_differences_at_a_place() {
        let answer = |cite: &str, entries: &[&str]| {
            let entry = |e: &&str| format!("<div class=\"csl-entry\">{e}</div>\n");
            let entries: String = entries.iter().map(entry).collect();
            json!({ "citations": ["A", cite], "bibliography": format!("<div>\n{entries}</div>") })
        };
        let kinds = |place, a: &Value, b: &Value| {
            let found = differences(place, a, b).into_iter();
            found.map(|found| found.kind).collect::<Vec<_>>()
        };
        let js = answer("B &#38; C", &["One.", "Two."]);
        let other = answer("B &amp; C", &["One.", "Two"]);
        assert!(kinds(Place::Citation(1), &js, &other).is_empty());
        assert_eq!(kinds(Place::Bibliography, &js, &other), ["'.' > ''"]);
        let turned = answer("B", &["Two.", "One."]);
        assert_eq!(kinds(Place::Citation(1), &js, &turned), ["' & C' > ''"]);
        assert_eq!(
            kinds(Place::Bibliography, &js, &turned),
            ["order of entries"]
        );
        // One entry more at the start must not move all others.
        let with_ids = |ids: &[&str], entries: &[&str]| {
            let mut answer = answer("B", entries);
            answer["entry_ids"] = json!(ids);
            answer
        };
        let js = with_ids(&["a", "b", "c"], &["One.", "Two.", "Three."]);
        let other = with_ids(&["c", "a", "b"], &["Three", "One.", "Two."]);
        let found = differences(Place::Bibliography, &js, &other);
        let found: Vec<_> = found
            .iter()
            .map(|d| (d.kind.as_str(), &d.entries))
            .collect();
        assert_eq!(found[0], ("'.' > ''", &vec!["c".to_owned()]));
        let turned = vec!["b".to_owned(), "c".to_owned()];
        assert_eq!(found[1..], [("order of entries", &turned)]);
        let less = with_ids(&["a", "c"], &["One.", "Three."]);
        let found = differences(Place::Bibliography, &js, &less);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].kind.as_str(), &found[0].entries[..]),
            ("number of entries", &["b".to_owned()][..])
        );
        let failed = json!({ "error": "no" });
        assert!(kinds(Place::Citation(1), &js, &failed).is_empty());
        assert_eq!(
            kinds(Place::Bibliography, &js, &failed),
            ["error '' > 'no'"]
        );
    }
}
