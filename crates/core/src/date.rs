//! The dates of references.

mod words;

use crate::error::Result;
use crate::json::{Reader, Value};

/// A date as exactly as it is known. Zero stands for unknown parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct DatePoint {
    /// Negative years are BC.
    pub year: i32,
    /// 1 to 12.
    pub month: u8,
    /// 1 for spring to 4 for winter, or [`DatePoint::NAMED_SEASON`]. Never set
    /// together with a month.
    pub season: u8,
    /// 1 to 31.
    pub day: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum RangeEnd {
    #[default]
    None,
    /// The range has not ended yet, as in "1987–".
    Open,
    Date(DatePoint),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// All parts are unknown if the date is only a text.
    pub start: DatePoint,
    pub end: RangeEnd,
    pub uncertain: bool,
}

impl DatePoint {
    /// A season that the data names with a text of its own.
    pub const NAMED_SEASON: u8 = 5;

    /// Combines numbers from the input. Months above 12 are seasons, as in
    /// citeproc-js and in the Extended Date/Time Format. Impossible numbers
    /// count as unknown.
    fn new(year: i32, month: i32, day: i32) -> Self {
        let small = |n: i32, max: i32| if (1..=max).contains(&n) { n as u8 } else { 0 };
        DatePoint {
            year,
            month: small(month, 12),
            season: if (13..=24).contains(&month) {
                ((month - 13) % 4 + 1) as u8
            } else {
                0
            },
            day: small(day, 31),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Reads `[2005, 12, 15]`, whose start was just read. Numbers may be
    /// written as strings.
    fn read(reader: &mut Reader) -> Result<Self> {
        let mut parts = [0; 3];
        let mut index = 0;
        while reader.item()? {
            let value = reader.value()?;
            if let Some(part) = parts.get_mut(index) {
                *part = integer(&value).unwrap_or(0);
            }
            reader.skip(&value)?;
            index += 1;
        }
        let [year, month, day] = parts;
        Ok(Self::new(year, month, day))
    }

    /// Reads `2005-12-15`, `2005/12`, `12/15/2005`, `15/12/2005` and the like.
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (sign, digits) = match text.strip_prefix('-') {
            Some(rest) => (-1, rest),
            None => (1, text),
        };
        let mut parts = [(0, 0); 3];
        let mut count = 0;
        for part in digits.split(['-', '/']) {
            *parts.get_mut(count)? = (part.len(), number(part)?);
            count += 1;
        }
        let [(first, a), (second, b), (third, c)] = parts;
        let is_year = |length: usize| (3..=6).contains(&length);
        // Only date parts use 13 to 20 for seasons. Here it is a day.
        let american_month = |month: i32| month <= 12;
        let date = match count {
            1 if first <= 6 => Self::new(a, 0, 0),
            2 if is_year(first) && second <= 2 => Self::new(a, b, 0),
            2 if first <= 2 && second == 4 && american_month(a) => Self::new(b, a, 0),
            3 if is_year(first) && second <= 2 && third <= 2 => Self::new(a, b, c),
            // citeproc-js reads such dates in American order.
            3 if first <= 2 && second <= 2 && third == 4 && american_month(a) => Self::new(c, a, b),
            // The other order if the first number cannot be a month.
            3 if first <= 2 && second <= 2 && third == 4 && american_month(b) => Self::new(c, b, a),
            _ => return None,
        };
        // Do not drop a part without a notice, as in month 45.
        let known = usize::from(date.month + date.season > 0) + usize::from(date.day > 0) + 1;
        (known == count && date.year != 0).then_some(DatePoint {
            year: sign * date.year,
            ..date
        })
    }
}

impl Date {
    /// Reads the value of `date-parts`, whose start was just read.
    pub fn read_parts(&mut self, reader: &mut Reader) -> Result<()> {
        let mut index = 0;
        while reader.item()? {
            let value = reader.value()?;
            if value == Value::Array && index < 2 {
                let point = DatePoint::read(reader)?;
                if index == 0 {
                    self.start = point;
                } else {
                    self.end = if point.is_empty() {
                        RangeEnd::Open
                    } else {
                        RangeEnd::Date(point)
                    };
                }
            } else {
                reader.skip(&value)?;
            }
            index += 1;
        }
        Ok(())
    }

    /// Reads a date from text: a day, month or year, or a range of them such
    /// as `2004/2006`. A `~` or `?` marks an uncertain date. Returns nothing
    /// if the text is something else.
    pub fn parse(text: &str) -> Option<Self> {
        let marks = ['~', '?'];
        let uncertain = text.contains(marks);
        let text = text.trim_matches(|c: char| marks.contains(&c) || c.is_whitespace());
        // Programs append the time to a complete date.
        let day = match text.split_once(['T', ' ']) {
            Some((day, time))
                if day.len() == 10 && time.starts_with(|c: char| c.is_ascii_digit()) =>
            {
                day
            }
            _ => text,
        };
        if let Some(start) = DatePoint::parse(day) {
            return Some(Date {
                start,
                end: RangeEnd::None,
                uncertain,
            });
        }
        let (start, end) = text.split_once('/')?;
        // Fewer digits are the start of a date such as 15/13/2005.
        let trim = |part: &str| {
            let part = part.trim_matches(marks);
            (part.len() >= 3).then(|| DatePoint::parse(part)).flatten()
        };
        let (start, end) = (trim(start)?, trim(end)?);
        Some(Date {
            start,
            end: RangeEnd::Date(end),
            uncertain,
        })
    }

    /// The first year in a text that is no date, such as `early 1996`. It is
    /// empty if there is none.
    pub fn with_year_in(text: &str) -> Self {
        let mut numbers = text.split(|c: char| !c.is_ascii_digit());
        let year = numbers.find(|digits| digits.len() == 4);
        let mut date = Self::default();
        date.start.year = year.and_then(|year| year.parse().ok()).unwrap_or(0);
        date
    }

    /// Reads a date like `parse`, or one in English words. A text that is
    /// something else is shown as it is.
    pub fn from_text(text: &str) -> Option<Self> {
        Self::parse(text).or_else(|| {
            let marks = ['~', '?'];
            let date = words::parse(text.trim_matches(|c: char| marks.contains(&c)).trim())?;
            Some(Date {
                uncertain: date.uncertain || text.contains(marks),
                ..date
            })
        })
    }
}

/// Reads a whole number, also from a string or from `2005.0`.
pub fn integer(value: &Value) -> Option<i32> {
    let text = match value {
        Value::Number(text) => text,
        Value::String(text) => text.trim(),
        _ => return None,
    };
    let text = text.strip_suffix(".0").unwrap_or(text);
    match text.strip_prefix('-') {
        Some(digits) => number(digits).map(|n| -n),
        None => number(text),
    }
}

fn number(digits: &str) -> Option<i32> {
    let valid = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    valid.then(|| digits.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Limits;

    fn point(year: i32, month: u8, day: u8) -> DatePoint {
        DatePoint {
            year,
            month,
            season: 0,
            day,
        }
    }

    fn parts(json: &str) -> Date {
        let mut reader = Reader::new(json.as_bytes(), &Limits::default()).unwrap();
        assert_eq!(reader.value().unwrap(), Value::Array);
        let mut date = Date::default();
        date.read_parts(&mut reader).unwrap();
        reader.finish().unwrap();
        date
    }

    #[test]
    fn reads_date_parts() {
        assert_eq!(parts("[[2005,12,15]]").start, point(2005, 12, 15));
        assert_eq!(parts(r#"[["2005","",""]]"#).start, point(2005, 0, 0));
        assert_eq!(parts(r#"[["-250"]]"#).start, point(-250, 0, 0));
        assert_eq!(parts("[[2005.0, 5]]").start, point(2005, 5, 0));
        assert_eq!(
            parts("[[1999],[2001,2]]").end,
            RangeEnd::Date(point(2001, 2, 0))
        );
        assert_eq!(parts("[[1987],[0]]").end, RangeEnd::Open);
        for unusable in [
            "[]",
            "[[]]",
            "[[null]]",
            "[2005]",
            r#"[["x"]]"#,
            "[[99999999999]]",
            "[{}]",
        ] {
            assert_eq!(parts(unusable), Date::default(), "{unusable}");
        }
    }

    #[test]
    fn reads_seasons_from_months() {
        let seasons = [13, 16, 17, 21, 24].map(|m| parts(&format!("[[1965,{m}]]")).start.season);
        assert_eq!(seasons, [1, 4, 1, 1, 4]);
        for month in [-1, 0, 25, 60, 268] {
            assert_eq!(
                parts(&format!("[[1965,{month},1]]")).start,
                point(1965, 0, 1)
            );
        }
    }

    #[test]
    fn parses_text() {
        let start = |text| Date::parse(text).map(|d| d.start);
        for text in [
            "2005-12-15",
            "2005/12/15",
            "12/15/2005",
            "15/12/2005",
            "2005-12-15T10:00:00Z",
            " 2005-12-15 10:10:56",
        ] {
            assert_eq!(start(text), Some(point(2005, 12, 15)), "{text}");
        }
        assert_eq!(start("2005-12"), Some(point(2005, 12, 0)));
        assert_eq!(start("12/2005"), Some(point(2005, 12, 0)));
        assert_eq!(start("-0044"), Some(point(-44, 0, 0)));
        assert_eq!(start("20"), Some(point(20, 0, 0)));
        assert!(
            ["~2005", "2005?", "2005~"]
                .iter()
                .all(|t| Date::parse(t).is_some_and(|d| d.uncertain))
        );
        for other in [
            "",
            "-",
            "~",
            "in press",
            "2005-13-40",
            "15/13/2005",
            "1999-",
            "1-2-3-4",
            "é",
            "2005-é",
            "0",
            "99999999999",
        ] {
            assert_eq!(start(other), None, "{other}");
        }
    }

    #[test]
    fn parses_ranges() {
        let range = |text| Date::parse(text).map(|d| (d.start, d.end));
        assert_eq!(
            range("2004/2006"),
            Some((point(2004, 0, 0), RangeEnd::Date(point(2006, 0, 0))))
        );
        let days = (point(2005, 3, 1), RangeEnd::Date(point(2005, 4, 2)));
        assert_eq!(range("2005-03-01/2005-04-02"), Some(days));
        assert_eq!(range("2005/x"), None);
    }
}
