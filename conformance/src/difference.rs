//! Finds the differences between two answers and gives equal ones the same
//! name, whatever the style and the references are.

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

/// The differences between two answers at a place, with the name of each.
pub fn differences(place: Place, js: &Value, other: &Value) -> Vec<(String, Texts)> {
    let error = |answer: &Value| answer["error"].as_str().map(crate::cause);
    if let (js, other) = (error(js), error(other))
        && (js.is_some() || other.is_some())
    {
        let texts = (js.unwrap_or_default(), other.unwrap_or_default());
        let is_one = texts.0.is_empty() || texts.1.is_empty();
        let kind = format!("error '{}' > '{}'", texts.0, texts.1);
        return match is_one && place == Place::Bibliography {
            true => vec![(kind, texts)],
            false => Vec::new(),
        };
    }
    let (js, other) = match place {
        Place::Citation(i) => {
            let text = |answer: &Value| {
                let text = answer["citations"][i].as_str().unwrap_or_default();
                vec![compare::unify(text).trim().to_owned()]
            };
            (text(js), text(other))
        }
        Place::Bibliography => (
            compare::split(&js["bibliography"]),
            compare::split(&other["bibliography"]),
        ),
    };
    let all = || (js.join("\n"), other.join("\n"));
    let sorted = |list: &[String]| {
        let mut list = list.to_vec();
        list.sort();
        list
    };
    if js == other {
        Vec::new()
    } else if js.len() != other.len() {
        vec![("number of entries".to_owned(), all())]
    } else if sorted(&js) == sorted(&other) {
        vec![("order of entries".to_owned(), all())]
    } else {
        let pairs = js.into_iter().zip(other).filter(|(a, b)| a != b);
        pairs.map(|texts| (kind(&texts), texts)).collect()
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
            found.map(|(kind, _)| kind).collect::<Vec<_>>()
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
        let failed = json!({ "error": "no" });
        assert!(kinds(Place::Citation(1), &js, &failed).is_empty());
        assert_eq!(
            kinds(Place::Bibliography, &js, &failed),
            ["error '' > 'no'"]
        );
    }
}
