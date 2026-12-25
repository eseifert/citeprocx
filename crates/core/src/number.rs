//! Numbers in the text of variables, such as "2-4 & 6" or "L2d".

pub mod labels;

use crate::options::PageRangeFormat;

/// What stands between two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separator<'a> {
    Comma,
    Ampersand,
    /// Any dash, as it stands in the text.
    Dash(&'a str),
    /// The word with the space around it.
    And(&'a str),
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
/// `and` is the word for "and" in the language of the document; the English
/// one always counts.
pub fn parts<'a>(text: &'a str, and: &'a str) -> impl Iterator<Item = Part<'a>> + Clone {
    let mut rest = Some(text);
    let mut separator = None;
    std::iter::from_fn(move || {
        let text = rest?;
        let found = find_separator(text, and);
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

fn is_separate(c: char) -> bool {
    is_dash(c) || matches!(c, ',' | '&')
}

/// Finds the first separator with its start and end.
fn find_separator<'a>(text: &'a str, and: &str) -> Option<(usize, usize, Separator<'a>)> {
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        if c.is_ascii_alphanumeric() {
            escaped = false;
            continue;
        }
        let rest = text.get(at..).unwrap_or_default();
        match c {
            ',' if !is_within_number(text, at) => return Some((at, at + 1, Separator::Comma)),
            '&' => return Some((at, at + 1, Separator::Ampersand)),
            // The input can protect a hyphen that is no range with "\-".
            _ if is_dash(c) && !escaped && !is_within_suffix(text, at) => {
                let behind = rest.trim_start_matches(is_dash);
                let end = text.len() - behind.len();
                return Some((at, end, Separator::Dash(text.get(at..end)?)));
            }
            ' ' => {
                let is_and = |word: &&str| {
                    let behind = rest.get(1..).and_then(|rest| rest.strip_prefix(*word));
                    !word.is_empty() && behind.is_some_and(|rest| rest.starts_with(' '))
                };
                if let Some(word) = ["and", and].iter().find(|word| is_and(word)) {
                    let end = at + word.len() + 2;
                    return Some((at, end, Separator::And(text.get(at..end)?)));
                }
            }
            _ => {}
        }
        escaped = c == '\\';
    }
    None
}

/// The start of a range or list of pages. This can be anything that people
/// write as a page, such as "1,012", "12:1" or "xii".
pub fn first_page(pages: &str) -> &str {
    let mut before = ' ';
    let end = pages.char_indices().find_map(|(at, c)| {
        let is_end = match c {
            ',' => !is_within_number(pages, at),
            '-' => before != '\\',
            _ => matches!(c, '–' | '—' | '\u{2011}' | '&' | ';'),
        };
        before = c;
        is_end.then_some(at)
    });
    let first = end.and_then(|end| pages.get(..end));
    first.unwrap_or(pages).trim()
}

/// Whether the comma at this place stands in front of thousands, as in "1,012".
fn is_within_number(text: &str, at: usize) -> bool {
    let (front, behind) = text.as_bytes().split_at_checked(at).unwrap_or_default();
    let digits = |bytes: &mut dyn Iterator<Item = &u8>| -> usize {
        bytes.take(4).take_while(|b| b.is_ascii_digit()).count()
    };
    let group = digits(&mut front.iter().rev());
    let is_first = match front.iter().rev().nth(group) {
        // A comma that is still here belongs to the number.
        Some(b',') => group == 3,
        Some(b) => !b.is_ascii_alphanumeric() && *b != b'.',
        None => true,
    };
    (1..=3).contains(&group) && is_first && digits(&mut behind.iter().skip(1)) == 3
}

/// Whether a number has commas in front of its thousands.
fn is_grouped(text: &str) -> bool {
    let mut groups = text.split(',');
    let is_group = |group: &str| group.bytes().all(|b| b.is_ascii_digit());
    text.contains(',')
        && groups
            .next()
            .is_some_and(|first| (1..=3).contains(&first.len()) && is_group(first))
        && groups.all(|group| group.len() == 3 && is_group(group))
}

/// Whether the dash at this place stands between letters behind digits, as in
/// "12a-c". This is one number, but "5-c" is a range.
fn is_within_suffix(text: &str, at: usize) -> bool {
    let (front, behind) = text.split_at_checked(at).unwrap_or_default();
    let digits = front.trim_end_matches(char::is_alphabetic);
    let mut behind = behind.chars().skip(1);
    digits.len() < front.len()
        && digits.ends_with(|c: char| c.is_ascii_digit())
        && behind.next().is_some_and(char::is_alphabetic)
        && !behind.next().is_some_and(char::is_alphanumeric)
}

/// The digits of a number and the letters around them, as in "L2d".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Affixed<'a> {
    prefix: &'a str,
    digits: &'a str,
    suffix: &'a str,
}

/// Splits a text at its last digits, so that "8n11564" has the prefix "8n".
fn affixed(text: &str) -> Option<Affixed<'_>> {
    let is_digit = |c: char| c.is_ascii_digit();
    let end = text.rfind(is_digit)? + 1;
    let (front, suffix) = text.split_at_checked(end)?;
    let digits = front.trim_end_matches(is_digit).len();
    let (prefix, digits) = front.split_at_checked(digits)?;
    let letters = suffix.strip_prefix(':').filter(|rest| !rest.is_empty());
    let mut letters = letters.unwrap_or(suffix).chars();
    let is_plain = prefix.chars().all(char::is_alphanumeric)
        && letters.all(|c| c.is_alphabetic() || is_dash(c));
    is_plain.then_some(Affixed {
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
        || is_grouped(text)
}

/// Whether a text consists of nothing but numbers and separators.
pub fn is_numeric(text: &str, and: &str) -> bool {
    // Most are a single number.
    let is_plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    is_plain || parts(text, and).all(|part| is_number(part.text))
}

/// Whether a text has more than one number.
pub fn is_plural(text: &str, and: &str) -> bool {
    let counts = |part: &Part| is_number(part.text) || is_roman(part.text);
    parts(text, and).filter(counts).nth(1).is_some()
}

/// Whether a text starts with a number above one, as in "2 vols.".
pub fn is_more_than_one(text: &str) -> bool {
    let digits = text.trim_start().trim_start_matches('0');
    let end = digits.find(|c: char| !c.is_ascii_digit());
    let digits = digits.get(..end.unwrap_or(digits.len()));
    digits.is_some_and(|digits| !matches!(digits, "" | "1"))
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
        (Some(a), None) => is_grouped(last) && a.digits == first,
        (None, Some(b)) => is_grouped(first) && b.digits == last,
        (None, None) => {
            (is_roman(first) && is_roman(last)) || (is_grouped(first) && is_grouped(last))
        }
    }
}

/// How the parts of a text with numbers are put together.
#[derive(Clone, Copy, Debug)]
pub struct Joiner<'a> {
    /// The word for "and" that may stand in the text.
    pub and: &'a str,
    /// Replaces "&".
    pub ampersand: &'a str,
    /// Stands between the ends of a range.
    pub dash: &'a str,
    /// Shortens or completes the ends of ranges.
    pub format: Option<PageRangeFormat>,
    /// Stand around each number if the whole text is numeric.
    pub affixes: (&'a str, &'a str),
    /// Removes the space around single hyphens in other texts.
    pub closes_dashes: bool,
}

impl Joiner<'_> {
    /// Writes a text with proper dashes in its ranges. `number` writes a
    /// single number if the whole text is numeric.
    pub fn write(&self, text: &str, number: impl Fn(&str, &mut String), out: &mut String) {
        let numeric = is_numeric(text, self.and);
        let (prefix, suffix) = if numeric { self.affixes } else { ("", "") };
        let mut parts = parts(text, self.and).peekable();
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
                out.push_str(self.dash);
                out.push_str(prefix);
                match self.format {
                    Some(format) => write_end(first.text, part.text, format, out),
                    None if numeric => number(part.text, out),
                    None => out.push_str(part.text),
                }
                out.push_str(suffix);
                if !numeric {
                    let end = part.raw.trim_end().len();
                    out.push_str(part.raw.get(end..).unwrap_or_default());
                }
            } else {
                let closes = !numeric
                    && self.closes_dashes
                    && matches!(part.separator, Some(Separator::Dash("-")));
                if closes {
                    out.truncate(out.trim_end().len());
                }
                self.write_separator(part.separator, numeric, out);
                if numeric {
                    out.push_str(prefix);
                    number(part.text, out);
                    out.push_str(suffix);
                } else {
                    // The backslash only protects the hyphen.
                    let raw = part.raw;
                    let raw = if closes { raw.trim_start() } else { raw };
                    let mut pieces = raw.split("\\-");
                    out.push_str(pieces.next().unwrap_or_default());
                    for piece in pieces {
                        out.push('-');
                        out.push_str(piece);
                    }
                }
            }
            before = Some(part);
        }
    }

    fn write_separator(&self, separator: Option<Separator>, numeric: bool, out: &mut String) {
        match separator {
            // The specification wants this space around them.
            Some(Separator::Comma) if numeric => out.push_str(", "),
            Some(Separator::Ampersand) if numeric => {
                out.push(' ');
                out.push_str(self.ampersand);
                out.push(' ');
            }
            Some(Separator::Comma) => out.push(','),
            Some(Separator::Ampersand) => out.push('&'),
            Some(Separator::Dash(text) | Separator::And(text)) => out.push_str(text),
            None => {}
        }
    }
}

/// Writes the end of a range that starts with `first`.
pub fn write_end(first: &str, last: &str, format: PageRangeFormat, out: &mut String) {
    let (Some(a), Some(b)) = (affixed(first), affixed(last)) else {
        out.push_str(last);
        return;
    };
    if !a.suffix.is_empty() || !b.suffix.is_empty() {
        out.push_str(last);
        return;
    }
    // Complete the end first: "321-28" means 321 to 328.
    let missing = a.digits.len().saturating_sub(b.digits.len());
    let mut full = a.digits.get(..missing).unwrap_or_default().to_owned();
    full.push_str(b.digits);
    // Without its first digits, the end of "101-101" could not be understood.
    if full.len() == a.digits.len() && full.as_str() <= a.digits {
        out.push_str(last);
        return;
    }
    if format == PageRangeFormat::Expanded {
        out.push_str(b.prefix);
    }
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
    fn finds_the_first_page() {
        for (pages, expected) in [
            ("101-119", "101"),
            (" 101 – 119", "101"),
            ("101—119", "101"),
            ("101, 105", "101"),
            ("101,105", "101,105"),
            ("1,012-1,019", "1,012"),
            ("1.1–1.5", "1.1"),
            ("12:1-12:9", "12:1"),
            ("123.e1-123.e5", "123.e1"),
            ("101a-c", "101a"),
            ("101 ff.", "101 ff."),
            ("Article 5", "Article 5"),
            ("7\\-3 & 8", "7\\-3"),
            ("-5", ""),
            ("", ""),
        ] {
            assert_eq!(first_page(pages), expected, "{pages}");
        }
    }

    #[test]
    fn knows_what_is_numeric() {
        for text in [
            "5", "5a", "L2d", "8n12", "2nd", "iv", "1/2", "1-3", "1 - 3", "2,3", "1–3", "2 & 4",
            "1 and 3", "12a-c", "12:xx", "3a-c, 5",
        ] {
            assert!(is_numeric(text, ""), "{text}");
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
            "12:3",
            "3 (2)",
            "1-B",
        ] {
            assert!(!is_numeric(text, ""), "{text}");
        }
    }

    #[test]
    fn counts_numbers() {
        for text in [
            "1-3", "1, 3", "1 & 3", "1–3", "XII-XV", "1--3", "1a-3b", "1, et 3",
        ] {
            assert!(is_plural(text, "et"), "{text}");
        }
        for text in [
            "",
            "1",
            "12a-c",
            "3\\-5",
            "Michaelson-Morely",
            "2, some more",
        ] {
            assert!(!is_plural(text, "et"), "{text}");
        }
    }

    fn ranges(text: &str, format: Option<PageRangeFormat>) -> String {
        let mut out = String::new();
        let joiner = Joiner {
            and: "et",
            ampersand: "und",
            dash: "–",
            format,
            affixes: ("", ""),
            closes_dashes: false,
        };
        joiner.write(text, |number, out| out.push_str(number), &mut out);
        out
    }

    #[test]
    fn sets_dashes_in_ranges_only() {
        for (text, expected) in [
            ("42 - 45", "42–45"),
            ("1,3-5&7", "1, 3–5 und 7"),
            ("1 et 3 and 5", "1 et 3 and 5"),
            ("i-ix", "i–ix"),
            ("a1-a5", "a1–a5"),
            ("N110-5", "N110-5"),
            ("123N110 - N5", "123N110-N5"),
            ("1-2-3", "1-2-3"),
            ("3\\-B", "3-B"),
            ("3-5 , passim", "3–5 , passim"),
            ("Michaelson-Morely", "Michaelson-Morely"),
            ("1,234 pages", "1,234 pages"),
            ("1,012-1,019", "1,012–1,019"),
            ("981-1,019, 7,8", "981–1,019, 7, 8"),
            ("1,234,567 & 1,23", "1,234,567 und 1, 23"),
            ("12, 145,1234", "12, 145, 1234"),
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
            ("101-101", ["101–101"; 5]),
            ("e19-e12", ["e19–e12"; 5]),
            ("1,012-1,019", ["1,012–1,019"; 5]),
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
