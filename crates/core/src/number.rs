//! Numbers in the text of variables, such as "2-4 & 6" or "L2d".

use crate::options::PageRangeFormat;

/// What stands between two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separator<'a> {
    Comma,
    Ampersand,
    /// Any dash, as it stands in the text.
    Dash(&'a str),
    And,
}

impl Separator<'_> {
    /// The separator with the space that the specification wants around it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Comma => ", ",
            Self::Ampersand => " & ",
            Self::Dash(dash) => dash,
            Self::And => " and ",
        }
    }
}

/// A part of a text between separators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part<'a> {
    pub text: &'a str,
    /// The separator in front of it. Only the first part has none.
    pub separator: Option<Separator<'a>>,
    /// The part with the white space around it and without the separator.
    raw: &'a str,
}

/// Splits a text at its separators.
pub fn parts(text: &str) -> impl Iterator<Item = Part<'_>> + Clone {
    let mut rest = Some(text);
    let mut separator = None;
    std::iter::from_fn(move || {
        let text = rest?;
        let found = find_separator(text);
        let raw = found.map_or(Some(text), |(at, _, _)| text.get(..at))?;
        let part = Part {
            text: raw.trim(),
            separator,
            raw,
        };
        rest = found.and_then(|(_, end, _)| text.get(end..));
        separator = found.map(|(_, _, separator)| separator);
        Some(part)
    })
}

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '–')
}

/// Finds the first separator with its start and end.
fn find_separator(text: &str) -> Option<(usize, usize, Separator<'_>)> {
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        let rest = text.get(at..).unwrap_or_default();
        match c {
            ',' => return Some((at, at + 1, Separator::Comma)),
            '&' => return Some((at, at + 1, Separator::Ampersand)),
            // The input can protect a hyphen that is no range with "\-".
            _ if is_dash(c) && !escaped => {
                let behind = rest.trim_start_matches(is_dash);
                let end = text.len() - behind.len();
                return Some((at, end, Separator::Dash(text.get(at..end)?)));
            }
            ' ' if rest.starts_with(" and ") => return Some((at, at + 5, Separator::And)),
            _ => {}
        }
        escaped = c == '\\';
    }
    None
}

/// The digits of a number and the letters around them, as in "L2d".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Affixed<'a> {
    prefix: &'a str,
    digits: &'a str,
    suffix: &'a str,
}

fn affixed(text: &str) -> Option<Affixed<'_>> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let (prefix, rest) = text.split_at_checked(start)?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let (digits, suffix) = rest.split_at_checked(end)?;
    let is_plain = |affix: &str| affix.chars().all(char::is_alphabetic);
    (is_plain(prefix) && is_plain(suffix)).then_some(Affixed {
        prefix,
        digits,
        suffix,
    })
}

fn is_roman(text: &str) -> bool {
    let is = |digits: &str| text.chars().all(|c| digits.contains(c));
    !text.is_empty() && (is("ivxlcdm") || is("IVXLCDM"))
}

fn is_fraction(text: &str) -> bool {
    let is_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    text.split_once('/')
        .is_some_and(|(a, b)| is_digits(a) && is_digits(b))
}

/// Roman numerals only count in lower case, because "C" or "MIX" are more
/// often something else.
fn is_number(text: &str) -> bool {
    affixed(text).is_some()
        || (is_roman(text) && text.starts_with(|c: char| c.is_ascii_lowercase()))
        || is_fraction(text)
}

/// Whether a text consists of nothing but numbers and separators.
pub fn is_numeric(text: &str) -> bool {
    parts(text).all(|part| is_number(part.text))
}

/// Whether a text has more than one number.
pub fn is_plural(text: &str) -> bool {
    let counts = |part: &Part| is_number(part.text) || is_roman(part.text);
    parts(text).filter(counts).nth(1).is_some()
}

/// The value of a number without letters and leading zeros.
pub fn value(text: &str) -> Option<u32> {
    let is_plain = text.bytes().all(|b| b.is_ascii_digit()) && !text.starts_with('0');
    is_plain.then(|| text.parse().ok()).flatten()
}

/// Whether a dash between these parts stands for a range, unlike the one in
/// the number "N110-5".
fn is_range(first: &str, last: &str) -> bool {
    match (affixed(first), affixed(last)) {
        (Some(a), Some(b)) => a.prefix.eq_ignore_ascii_case(b.prefix),
        _ => is_roman(first) && is_roman(last),
    }
}

/// Writes a text with proper dashes in its ranges. The ends of ranges are
/// shortened or completed if a format says so.
pub fn write_ranges(
    text: &str,
    format: Option<PageRangeFormat>,
    delimiter: &str,
    out: &mut String,
) {
    let numeric = is_numeric(text);
    let mut parts = parts(text).peekable();
    let mut before: Option<Part> = None;
    while let Some(part) = parts.next() {
        let range_with = before.filter(|b| {
            // In "1-2-3" the hyphens are part of a longer number.
            let is_dash = |part: &Part| matches!(part.separator, Some(Separator::Dash(_)));
            matches!(part.separator, Some(Separator::Dash("-" | "–")))
                && !is_dash(b)
                && !parts.peek().is_some_and(is_dash)
                && is_range(b.text, part.text)
        });
        if let Some(first) = range_with {
            out.truncate(out.trim_end().len());
            out.push_str(delimiter);
            write_end(first.text, part.text, format, out);
            let space = part.raw.len() - part.raw.trim_end().len();
            if !numeric {
                out.push_str(part.raw.get(part.raw.len() - space..).unwrap_or_default());
            }
        } else {
            match part.separator {
                Some(separator) if numeric => out.push_str(separator.as_str()),
                Some(Separator::Comma) => out.push(','),
                Some(Separator::Ampersand) => out.push('&'),
                Some(separator) => out.push_str(separator.as_str()),
                None => {}
            }
            let text = if numeric { part.text } else { part.raw };
            // The backslash only protects the hyphen.
            let mut pieces = text.split("\\-");
            out.push_str(pieces.next().unwrap_or_default());
            pieces.for_each(|piece| {
                out.push('-');
                out.push_str(piece);
            });
        }
        before = Some(part);
    }
}

/// Writes the end of a range that starts with `first`.
fn write_end(first: &str, last: &str, format: Option<PageRangeFormat>, out: &mut String) {
    let (Some(format), Some(a), Some(b)) = (format, affixed(first), affixed(last)) else {
        out.push_str(last);
        return;
    };
    if !a.suffix.is_empty() || !b.suffix.is_empty() {
        out.push_str(last);
        return;
    }
    if format == PageRangeFormat::Expanded {
        out.push_str(b.prefix);
    }
    // Complete the end first: "321-28" means 321 to 328.
    let missing = a.digits.len().saturating_sub(b.digits.len());
    let mut full = a.digits.get(..missing).unwrap_or_default().to_owned();
    full.push_str(b.digits);
    let common = if a.digits.len() == full.len() {
        common_start(a.digits, &full)
    } else {
        0
    };
    let changed = full.len() - common;
    let shown = match least_digits(a.digits, changed, format) {
        Some(least) => changed.max(least).min(full.len()),
        None => full.len(),
    };
    out.push_str(full.get(full.len() - shown..).unwrap_or_default());
}

fn common_start(a: &str, b: &str) -> usize {
    a.bytes().zip(b.bytes()).take_while(|(a, b)| a == b).count()
}

/// How many digits of the end must be shown at least, or `None` for all. The
/// rules stand in appendix V of the specification.
fn least_digits(first: &str, changed: usize, format: PageRangeFormat) -> Option<usize> {
    let is_chicago_15 = match format {
        PageRangeFormat::Expanded => return None,
        PageRangeFormat::Minimal => return Some(1),
        PageRangeFormat::MinimalTwo => return Some(2),
        PageRangeFormat::Chicago | PageRangeFormat::Chicago15 => true,
        PageRangeFormat::Chicago16 => false,
    };
    let last_two = first.len().checked_sub(2).and_then(|at| first.get(at..))?;
    if first.len() < 3 || last_two == "00" {
        return None;
    }
    if is_chicago_15 && first.len() == 4 && changed >= 3 {
        return None;
    }
    Some(if last_two.starts_with('0') { 1 } else { 2 })
}

/// Writes a number in Roman numerals. There is no usual way to write numbers
/// from 4000 on, so these are refused.
pub fn write_roman(number: u32, out: &mut String) -> bool {
    const NUMERALS: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    if !(1..4000).contains(&number) {
        return false;
    }
    let mut rest = number;
    for (value, numeral) in NUMERALS {
        while rest >= value {
            out.push_str(numeral);
            rest -= value;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_what_is_numeric() {
        for text in [
            "5", "5a", "L2d", "2nd", "iv", "1/2", "1-3", "1 - 3", "2,3", "1–3", "2 & 4", "1 and 3",
        ] {
            assert!(is_numeric(text), "{text}");
        }
        for text in [
            "",
            "second",
            "2nd edition",
            "5 ed.",
            "12.5",
            "IV",
            "1-",
            "-5",
            "1 3",
            "3 (2)",
            "1-B",
        ] {
            assert!(!is_numeric(text), "{text}");
        }
    }

    #[test]
    fn counts_numbers() {
        for text in ["1-3", "1, 3", "1 & 3", "1–3", "XII-XV", "1--3", "1a-3b"] {
            assert!(is_plural(text), "{text}");
        }
        for text in ["", "1", "3\\-5", "Michaelson-Morely", "2, some more"] {
            assert!(!is_plural(text), "{text}");
        }
    }

    fn ranges(text: &str, format: Option<PageRangeFormat>) -> String {
        let mut out = String::new();
        write_ranges(text, format, "–", &mut out);
        out
    }

    #[test]
    fn sets_dashes_in_ranges_only() {
        for (text, expected) in [
            ("42 - 45", "42–45"),
            ("1,3-5&7", "1, 3–5 & 7"),
            ("i-ix", "i–ix"),
            ("a1-a5", "a1–a5"),
            ("N110-5", "N110-5"),
            ("1-2-3", "1-2-3"),
            ("3\\-B", "3-B"),
            ("3-5 , passim", "3–5 , passim"),
            ("Michaelson-Morely", "Michaelson-Morely"),
            ("1,234 pages", "1,234 pages"),
            ("", ""),
        ] {
            assert_eq!(ranges(text, None), expected, "{text}");
        }
    }

    #[test]
    fn formats_page_ranges() {
        use PageRangeFormat::{Chicago15, Chicago16, Expanded, Minimal, MinimalTwo};
        let formats = [Expanded, Minimal, MinimalTwo, Chicago15, Chicago16];
        for (text, expected) in [
            (
                "321-328",
                ["321–328", "321–8", "321–28", "321–28", "321–28"],
            ),
            ("321-28", ["321–328", "321–8", "321–28", "321–28", "321–28"]),
            ("12-3", ["12–13", "12–3", "12–13", "12–13", "12–13"]),
            (
                "100-104",
                ["100–104", "100–4", "100–04", "100–104", "100–104"],
            ),
            ("107-108", ["107–108", "107–8", "107–08", "107–8", "107–8"]),
            ("a1-a5", ["a1–a5", "a1–5", "a1–5", "a1–5", "a1–5"]),
            ("71-72", ["71–72", "71–2", "71–72", "71–72", "71–72"]),
            ("92-113", ["92–113"; 5]),
            ("415-532", ["415–532"; 5]),
            (
                "1496-1504",
                ["1496–1504", "1496–504", "1496–504", "1496–1504", "1496–504"],
            ),
            ("12a-12c", ["12a–12c"; 5]),
        ] {
            assert_eq!(formats.map(|f| ranges(text, Some(f))), expected);
        }
        assert_eq!(ranges("13792-13803", Some(Chicago16)), "13792–803");
        assert_eq!(ranges("1002-1006", Some(Chicago15)), "1002–6");
    }

    #[test]
    fn writes_roman_numerals() {
        let roman = |number| {
            let mut out = String::new();
            write_roman(number, &mut out).then_some(out)
        };
        assert_eq!(roman(42).as_deref(), Some("xlii"));
        assert_eq!(roman(1994).as_deref(), Some("mcmxciv"));
        assert_eq!((roman(0), roman(4000)), (None, None));
    }
}
