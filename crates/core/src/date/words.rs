//! Reads dates in English words, such as "March 4, 2020" or "44 BC".

use super::{Date, DatePoint, RangeEnd};

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

const SEASONS: [(&str, u8); 5] = [
    ("spring", 1),
    ("summer", 2),
    ("autumn", 3),
    ("fall", 3),
    ("winter", 4),
];

const DAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

const BEFORE_CHRIST: [&str; 4] = ["bc", "b.c", "bce", "b.c.e"];
const AFTER_CHRIST: [&str; 4] = ["ad", "a.d", "ce", "c.e"];
const CIRCA: [&str; 4] = ["circa", "ca", "c", "approximately"];

/// The number of the month or day that a word names or abbreviates.
fn number_of(word: &str, names: &[&str]) -> Option<u8> {
    let is = |name: &&str| {
        let start = name.get(..word.len());
        word.len() >= 3 && start.is_some_and(|start| start.eq_ignore_ascii_case(word))
    };
    Some(names.iter().position(is)? as u8 + 1)
}

fn is_one_of(word: &str, words: &[&str]) -> bool {
    words.iter().any(|w| w.eq_ignore_ascii_case(word))
}

/// The value of a number with up to four digits, and how many it has.
fn digits(word: &str) -> Option<(i32, usize)> {
    let is_number = (1..=4).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit());
    let value = is_number.then(|| word.parse().ok()).flatten()?;
    Some((value, word.len()))
}

/// "4th" without its ending.
fn ordinal(word: &str) -> Option<&str> {
    let (number, end) = word.split_at_checked(word.len().checked_sub(2)?)?;
    is_one_of(end, &["st", "nd", "rd", "th"]).then_some(number)
}

/// Reads a date or a range of dates. Returns nothing if any part of the text
/// has another meaning, so that nothing gets lost.
pub fn parse(text: &str) -> Option<Date> {
    let (text, uncertain) = match text.split_once(|c: char| c.is_whitespace()) {
        Some((first, rest)) if is_one_of(first.trim_end_matches('.'), &CIRCA) => (rest, true),
        _ => (text, false),
    };
    let (start, end) = match range(text) {
        Some((start, end)) => {
            let (mut start, mut end) = (side(start)?, side(end)?);
            // Both ends share what only one of them has, as in "March 4–9, 2020".
            if start.year == 0 {
                start.year = end.year;
            } else if end.year == 0 {
                end.year = start.year;
            }
            if start.day > 0 && start.month == 0 {
                start.month = end.month;
            } else if end.day > 0 && end.month == 0 {
                end.month = start.month;
            }
            (start, RangeEnd::Date(end))
        }
        None => (point(text, true)?, RangeEnd::None),
    };
    let is_complete = |date: &DatePoint| date.year != 0 && (date.day == 0 || date.month > 0);
    let is_whole = match &end {
        RangeEnd::Date(end) => is_complete(end),
        _ => true,
    };
    (is_complete(&start) && is_whole).then_some(Date {
        start,
        end,
        uncertain,
    })
}

/// Splits a range. Two single hyphens, as in "4-Mar-2020", are no range.
fn range(text: &str) -> Option<(&str, &str)> {
    [" - ", "–", "—", "/", "-"].iter().find_map(|dash| {
        let (start, end) = text.split_once(dash)?;
        (!end.contains(dash)).then_some((start, end))
    })
}

fn side(text: &str) -> Option<DatePoint> {
    let is_numeric = text.contains(['-', '/']);
    let numeric = is_numeric.then(|| DatePoint::parse(text)).flatten();
    numeric.or_else(|| point(text, false))
}

/// Reads one date, of which parts may be missing.
fn point(text: &str, has_hyphens: bool) -> Option<DatePoint> {
    let mut date = DatePoint::default();
    let mut sign = None;
    // A day, or a year in front of "BC".
    let mut short = 0;
    let is_gap = |c: char| c.is_whitespace() || c == ',' || (has_hyphens && c == '-');
    let words = text.split(is_gap).map(|word| word.trim_end_matches('.'));
    for (index, word) in words.filter(|word| !word.is_empty()).enumerate() {
        let is_new = date.month == 0 && date.season == 0;
        let season = SEASONS.iter().find(|(s, _)| s.eq_ignore_ascii_case(word));
        if let Some((number, length)) = digits(word) {
            match length {
                1 | 2 if short == 0 && number > 0 => short = number,
                3 | 4 if date.year == 0 => date.year = number,
                _ => return None,
            }
        } else if let Some((number, 1 | 2)) = ordinal(word).and_then(digits)
            && short == 0
        {
            short = number;
        } else if let Some(month) = number_of(word, &MONTHS).filter(|_| is_new) {
            date.month = month;
        } else if let Some((_, season)) = season.filter(|_| is_new) {
            date.season = *season;
        } else if sign.is_none() && is_one_of(word, &BEFORE_CHRIST) {
            sign = Some(-1);
        } else if sign.is_none() && is_one_of(word, &AFTER_CHRIST) {
            sign = Some(1);
        } else if !(index == 0 && number_of(word, &DAYS).is_some())
            && !(short > 0 && is_new && word.eq_ignore_ascii_case("of"))
        {
            return None;
        }
    }
    match sign {
        Some(sign) if date.year == 0 && date.month == 0 => date.year = sign * short,
        _ if short > 31 => return None,
        _ => {
            date.day = short as u8;
            date.year *= sign.unwrap_or(1);
        }
    }
    Some(date)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a date as numbers, with S in front of a season.
    fn show(text: &str) -> Option<String> {
        let point = |p: DatePoint| match (p.season, p.month, p.day) {
            (0, 0, 0) => p.year.to_string(),
            (0, month, 0) => format!("{}-{month}", p.year),
            (0, month, day) => format!("{}-{month}-{day}", p.year),
            (season, ..) => format!("{}-S{season}", p.year),
        };
        let date = parse(text)?;
        let mark = if date.uncertain { "~" } else { "" };
        let end = match date.end {
            RangeEnd::Date(end) => format!("/{}", point(end)),
            _ => String::new(),
        };
        Some(format!("{mark}{}{end}", point(date.start)))
    }

    #[test]
    fn reads_dates() {
        for (texts, expected) in [
            (
                "March 4, 2020|4 March 2020|4 Mar. 2020|March 4th 2020|4th of March, 2020|\
                 2020 March 4|2020 mar 4|Wednesday, March 4, 2020|Wed. 4 MARCH 2020|04-Mar-2020",
                "2020-3-4",
            ),
            ("March 2020|2020, March|Mar. 2020|March, 2020", "2020-3"),
            ("Sept 2020|Sep. 2020|September 2020", "2020-9"),
            ("Fall 2020|2020 autumn", "2020-S3"),
            ("44 BC|44 B.C.|44 BCE|44 b.c.e.", "-44"),
            ("AD 100|100 A.D.|100 CE", "100"),
            ("15 March 44 BC", ""),
            ("c. 1850|ca. 1850|circa 1850", "~1850"),
            ("ca. March 1850", "~1850-3"),
        ] {
            for text in texts.split('|') {
                let expected = (!expected.is_empty()).then(|| expected.to_owned());
                assert_eq!(show(text), expected, "{text}");
            }
        }
    }

    #[test]
    fn reads_ranges() {
        for (texts, expected) in [
            ("2019-2020|2019–2020|2019 - 2020", "2019/2020"),
            (
                "March-April 2020|Mar/Apr 2020|2020 Mar-Apr",
                "2020-3/2020-4",
            ),
            (
                "March 4-9, 2020|4–9 March 2020|2020 Mar 4-9",
                "2020-3-4/2020-3-9",
            ),
            ("March 30-April 2, 2020", "2020-3-30/2020-4-2"),
            (
                "Dec. 28, 2019 - Jan. 2, 2020|2019-12-28 - 2020-01-02",
                "2019-12-28/2020-1-2",
            ),
            ("Winter 2019–2020", "2019-S4/2020"),
            ("Spring 1999 - Summer 2001", "1999-S1/2001-S2"),
        ] {
            for text in texts.split('|') {
                assert_eq!(show(text).as_deref(), Some(expected), "{text}");
            }
        }
    }

    #[test]
    fn leaves_other_texts_alone() {
        for text in [
            "",
            "-",
            "–",
            "c.",
            "March",
            "March 4",
            "March-April",
            "4 2020",
            "31 32 March 2020",
            "March 0, 2020",
            "March 32, 2020",
            "Spring 4, 2020",
            "March April 2020",
            "March 2020 2021",
            "2020 BC AD",
            "2020a",
            "early 2020",
            "published March 2020",
            "Marching 2020",
            "Ma 2020",
            "Mai 2020",
            "1850s",
            "19th century",
            "[1850]",
            "n.d. (2020)",
            "1850-60",
            "2020, 2021",
            "é 2020",
            "4é 2020",
            "March 4, 2020 - passim",
        ] {
            assert_eq!(show(text), None, "{text}");
        }
    }
}
