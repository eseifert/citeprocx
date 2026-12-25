//! `cs:date`.

use std::fmt::Write;
use std::ops::Range;

use super::{Walker, typeset};
use crate::date::{Date as Value, DatePoint, RangeEnd};
use crate::date_format::{Date, DateForm, DatePart, DatePartForm, DatePartName, DateParts};
use crate::error::Result;
use crate::format::{Format, TextCase};
use crate::locale::{DateFormat, Locale};
use crate::number::write_end;
use crate::options::PageRangeFormat;
use crate::strings::{Strings, Sym};
use crate::style::{Node, Style};
use crate::vocab::{Term, TermForm, Variable};

const MONTHS: [Term; 12] = [
    Term::Month01,
    Term::Month02,
    Term::Month03,
    Term::Month04,
    Term::Month05,
    Term::Month06,
    Term::Month07,
    Term::Month08,
    Term::Month09,
    Term::Month10,
    Term::Month11,
    Term::Month12,
];

const SEASONS: [Term; 4] = [
    Term::Season01,
    Term::Season02,
    Term::Season03,
    Term::Season04,
];

/// The eras of Japan and the days on which they began, from new to old.
const ERAS: [((i32, u8, u8), &str); 5] = [
    ((2019, 5, 1), "令和"),
    ((1989, 1, 8), "平成"),
    ((1926, 12, 25), "昭和"),
    ((1912, 7, 30), "大正"),
    ((1868, 9, 8), "明治"),
];

/// The format of a date, either from the style alone or from the locale with
/// changes by the style.
#[derive(Clone, Copy)]
struct Pattern<'a> {
    parts: &'a [DatePart],
    /// The strings of the parts and the delimiter.
    strings: &'a Strings,
    delimiter: Sym,
    shown: DateParts,
    /// Changes to the look of the parts, with the strings of the style.
    changes: &'a [DatePart],
    style_strings: &'a Strings,
    /// The form of the year, if the parts do not set one.
    year_form: Option<DatePartForm>,
    /// CSL-M: the date is the end of a range of years, of which the first year
    /// and the format are these.
    ends_years: Option<(i32, PageRangeFormat)>,
    /// A text such as "forthcoming", which stands in the place of the year.
    literal: &'a str,
    /// The name of the season in the start of the date.
    season: &'a str,
    /// Off for the start of a range whose end has the same era.
    has_era: bool,
    /// Off if the affixes come from a locale, as in "2005年", and the date is
    /// a text.
    has_affixes: bool,
}

/// One end of a range, of which an outer affix is left out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The suffix of the last part would stand in front of the delimiter.
    Start,
    /// The prefix of the first part would stand behind the delimiter.
    End,
    Both,
}

impl<'a> Pattern<'a> {
    fn new(style: &'a Style, locale: &'a Locale, date: &Date) -> Option<(Self, Format)> {
        let first = date.first_part as usize;
        let own = style
            .date_parts
            .get(first..first + date.part_count as usize);
        let own = own.unwrap_or_default();
        let mut pattern = Pattern {
            parts: own,
            strings: &style.strings,
            delimiter: date.delimiter,
            shown: DateParts::YearMonthDay,
            changes: &[],
            style_strings: &style.strings,
            year_form: None,
            ends_years: None,
            literal: "",
            season: "",
            has_era: true,
            has_affixes: true,
        };
        let Some(form) = date.form else {
            return Some((pattern, Format::default()));
        };
        let mut localized = locale.date(form);
        if form == DateForm::Imperial {
            pattern.year_form = Some(DatePartForm::Imperial);
            // The official locales do not have this form.
            localized = localized.or_else(|| locale.date(DateForm::Text));
        }
        let (
            DateFormat {
                parts,
                delimiter,
                format,
            },
            strings,
        ) = localized?;
        pattern.parts = parts;
        pattern.strings = strings;
        pattern.delimiter = *delimiter;
        pattern.shown = date.shown;
        pattern.changes = own;
        Some((pattern, *format))
    }

    /// Whether a part is shown for this date.
    fn has(&self, part: &DatePart, date: &DatePoint) -> bool {
        self.shows(part.name)
            && match part.name {
                DatePartName::Year => date.year != 0 || !self.literal.is_empty(),
                DatePartName::Month => date.month != 0 || date.season != 0,
                DatePartName::Day => date.day != 0,
            }
    }

    fn shows_only_years(&self) -> bool {
        let mut shown = self.parts.iter().filter(|part| self.shows(part.name));
        shown.all(|part| part.name == DatePartName::Year)
    }

    fn shows(&self, name: DatePartName) -> bool {
        match self.shown {
            DateParts::YearMonthDay => true,
            DateParts::YearMonth => name != DatePartName::Day,
            DateParts::Year => name == DatePartName::Year,
            DateParts::MonthDay => name != DatePartName::Year,
        }
    }

    /// Whether nothing but the year, which is left out, stands behind a part.
    /// Its suffix would only separate the two.
    fn is_cut_behind(&self, name: DatePartName) -> bool {
        self.shown == DateParts::MonthDay
            && matches!(self.parts, [.., last, year] if last.name == name && year.name == DatePartName::Year)
    }

    /// The largest part that differs between two dates and is shown.
    fn difference(&self, a: &DatePoint, b: &DatePoint) -> Option<DatePartName> {
        let candidates = [
            (DatePartName::Year, a.year != b.year),
            (
                DatePartName::Month,
                (a.month, a.season) != (b.month, b.season),
            ),
            (DatePartName::Day, a.day != b.day),
        ];
        let is_shown = |name| {
            let mut parts = self.parts.iter().filter(|p| p.name == name);
            parts.any(|p| self.has(p, a) || self.has(p, b))
        };
        let mut differing = candidates.into_iter().filter(|(_, differs)| *differs);
        differing
            .find(|(name, _)| is_shown(*name))
            .map(|(name, _)| name)
    }

    fn change(&self, name: DatePartName) -> Option<&'a DatePart> {
        self.changes.iter().find(|change| change.name == name)
    }

    /// The delimiter of a range whose largest different part is this one.
    fn range_delimiter(&self, name: DatePartName) -> &'a str {
        let changed = self.change(name).and_then(|c| c.range_delimiter);
        let own = self.parts.iter().find(|part| part.name == name);
        let own = own.and_then(|part| part.range_delimiter);
        match (changed, own) {
            (Some(sym), _) => self.style_strings.get(sym),
            (None, Some(sym)) => self.strings.get(sym),
            (None, None) => "–",
        }
    }
}

/// Larger parts come first.
fn rank(name: DatePartName) -> u8 {
    match name {
        DatePartName::Year => 0,
        DatePartName::Month => 1,
        DatePartName::Day => 2,
    }
}

impl Walker<'_> {
    pub(super) fn date(&mut self, node: &Node, variable: Variable, date: u32) -> Result<()> {
        let is_visit = variable == Variable::Accessed;
        if is_visit && self.item.is_compared {
            return Ok(());
        }
        let Some((value, literal)) = self.item.date(variable) else {
            self.call(variable, false);
            return Ok(());
        };
        let is_literal = value.start.is_empty();
        if is_literal && (literal.is_empty() || self.item.sort.is_some()) {
            return if self.call(variable, !literal.is_empty()) {
                self.leaf(node, literal)
            } else {
                Ok(())
            };
        }
        let setup = self.setup;
        let date = setup.style.dates.get(date as usize);
        let pattern = date.and_then(|date| Pattern::new(setup.style, self.locale, date));
        let Some((mut pattern, format)) = pattern.filter(|_| !self.memory.used.contains(&variable))
        else {
            self.call(variable, false);
            return Ok(());
        };
        if is_literal {
            pattern.literal = literal;
            pattern.has_affixes = date.is_some_and(|date| date.form.is_none());
        } else {
            pattern.season = literal;
        }
        if variable == Variable::Issued
            && self.year_of_volume == Some(value.start.year)
            && matches!(value.end, RangeEnd::None)
            && self.item.sort.is_none()
            && pattern.shows_only_years()
        {
            // The number of the volume has already told the year.
            return Ok(());
        }
        let node = Node {
            format: node.format.or(&format),
            ..*node
        };
        // The suffix belongs to the date of the work itself.
        let wants_suffix = self.wants_suffix;
        self.wants_suffix &= !is_visit;
        let write = |walker: &mut Self| {
            let piece = walker.begin(&node);
            if walker.item.sort.is_some() {
                let has =
                    |name| pattern.parts.iter().any(|p| p.name == name) && pattern.shows(name);
                walker.date_key(&value, has);
            } else if is_literal {
                walker.date_parts(&pattern, &value.start, 0..pattern.parts.len(), Side::Both)?;
            } else {
                walker.date_or_range(&pattern, &value)?;
            }
            Ok((piece, walker.end(&node, piece)))
        };
        // A date without any of the parts that the style shows is empty.
        let (piece, has_value) = match is_literal {
            true => write(self),
            false => self.in_own_case(write),
        }?;
        self.wants_suffix |= is_visit && wants_suffix;
        if node.format.text_case == Some(TextCase::Uppercase) {
            // Cites and entries must show the same letter for a work.
            let suffix = &self.memory.year_suffix;
            let suffix = suffix.start.text.max(piece.start.text)..suffix.end.text;
            if let Some(suffix) = self.out.text.get_mut(suffix) {
                suffix.make_ascii_lowercase();
            }
        }
        // The name of a season is no value of its own, as in citeproc-js. It can
        // be anything that Zotero has not understood, such as "-June 2004".
        let counts = value.start.season != DatePoint::NAMED_SEASON || {
            let mut parts = pattern.parts.iter();
            parts.any(|part| part.name != DatePartName::Month && pattern.has(part, &value.start))
        };
        self.call(variable, has_value && counts);
        Ok(())
    }

    fn date_or_range(&mut self, pattern: &Pattern, value: &Value) -> Result<()> {
        let start = &value.start;
        let count = pattern.parts.len();
        let end = match &value.end {
            RangeEnd::Date(end) => end,
            RangeEnd::None => return self.date_parts(pattern, start, 0..count, Side::Both),
            RangeEnd::Open => {
                self.date_parts(pattern, start, 0..count, Side::Start)?;
                let delimiter = pattern.range_delimiter(DatePartName::Year);
                self.out.affix(delimiter);
                return Ok(());
            }
        };
        let Some(largest) = pattern.difference(start, end) else {
            return self.date_parts(pattern, start, 0..count, Side::Both);
        };
        // Only the parts between the first and the last different one are
        // written for both dates.
        let differs = |part: &DatePart| rank(part.name) >= rank(largest);
        let first = pattern.parts.iter().position(differs).unwrap_or(0);
        let last = pattern.parts.iter().rposition(differs).unwrap_or(0);
        let varying = pattern.parts.get(first..=last).unwrap_or_default();
        if !varying.iter().any(|part| pattern.has(part, end)) {
            // As in "May 2019 to 2020" where only the month is shown.
            return self.date_parts(pattern, start, 0..count, Side::Both);
        }
        self.date_parts(pattern, start, 0..first, Side::Both)?;
        let before = self.out.place();
        self.delimit(pattern, first > 0)?;
        let content = self.out.place();
        // As in "1000–900 BC".
        let shares_era = largest == DatePartName::Year && start.year.signum() == end.year.signum();
        let of_start = Pattern {
            has_era: !shares_era,
            ..*pattern
        };
        self.date_parts(&of_start, start, first..last + 1, Side::Start)?;
        if self.out.has_text_since(content) {
            self.out.affix(pattern.range_delimiter(largest));
        } else {
            self.out.cut(before);
        }
        let is_other = |part: &&DatePart| part.name != DatePartName::Year && pattern.has(part, end);
        let format = self.setup.style.csl_m_options.year_range_format;
        // Years with an era do not become shorter.
        let is_plain = start.year >= 1000 && !varying.iter().any(|part| is_other(&part));
        let of_end = Pattern {
            ends_years: format.filter(|_| is_plain).map(|f| (start.year, f)),
            ..*pattern
        };
        self.date_parts(&of_end, end, first..last + 1, Side::End)?;
        if last + 1 < count {
            let before = self.out.place();
            self.delimit(pattern, true)?;
            let content = self.out.place();
            self.date_parts(pattern, start, last + 1..count, Side::Both)?;
            if !self.out.has_text_since(content) {
                self.out.cut(before);
            }
        }
        Ok(())
    }

    fn delimit(&mut self, pattern: &Pattern, wanted: bool) -> Result<()> {
        if wanted {
            self.out.affix(pattern.strings.get(pattern.delimiter));
        }
        self.charge(1)
    }

    /// Writes some parts of a date.
    fn date_parts(
        &mut self,
        pattern: &Pattern,
        date: &DatePoint,
        range: Range<usize>,
        side: Side,
    ) -> Result<()> {
        let parts = pattern.parts.get(range).unwrap_or_default();
        let last = parts.iter().rposition(|part| pattern.has(part, date));
        let mut is_first = true;
        for (i, part) in parts.iter().enumerate() {
            self.charge(1)?;
            if !pattern.has(part, date) {
                continue;
            }
            self.delimit(pattern, !is_first)?;
            let affix = |sym, wanted: bool| {
                if wanted && pattern.has_affixes {
                    pattern.strings.get(sym)
                } else {
                    ""
                }
            };
            let prefix = affix(part.prefix, side != Side::End || !is_first);
            let wants_suffix = side != Side::Start || Some(i) != last;
            let suffix = affix(
                part.suffix,
                wants_suffix && !pattern.is_cut_behind(part.name),
            );
            is_first = false;
            let change = pattern.change(part.name);
            let form = change.and_then(|c| c.form).or(part.form);
            let form = form.or(pattern
                .year_form
                .filter(|_| part.name == DatePartName::Year));
            let format = change.map_or(part.format, |c| c.format.or(&part.format));
            self.out.open(&format, prefix);
            let content = self.out.place();
            let is_long = !matches!(form, Some(DatePartForm::Short | DatePartForm::Imperial));
            match pattern.ends_years {
                _ if !pattern.literal.is_empty() => self.text(pattern.literal)?,
                _ if part.name == DatePartName::Month && date.season == DatePoint::NAMED_SEASON => {
                    self.text(pattern.season)?;
                }
                Some((first, format)) if part.name == DatePartName::Year && is_long => {
                    let mut text = String::new();
                    let last = date.year.to_string();
                    write_end(&first.to_string(), &last, format, &mut text);
                    self.out.content(&text);
                }
                _ => self.date_part(part.name, form, date, pattern.has_era),
            }
            self.change(&format, content);
            self.out.close(&format, suffix);
        }
        Ok(())
    }

    fn date_part(
        &mut self,
        name: DatePartName,
        form: Option<DatePartForm>,
        date: &DatePoint,
        has_era: bool,
    ) {
        let mut text = std::mem::take(&mut self.memory.text);
        text.clear();
        let locale = self.locale;
        match name {
            DatePartName::Year => {
                write_year(&mut text, date, form);
                if let Some(era) = era(date).filter(|_| has_era) {
                    text.push_str(&typeset(locale.term(era, TermForm::Long, false)));
                }
            }
            DatePartName::Month => write_month(&mut text, date, form, locale),
            DatePartName::Day => write_day(&mut text, date, form, locale),
        }
        self.out.content(&text);
        self.memory.text = text;
        if name == DatePartName::Year && std::mem::take(&mut self.wants_suffix) {
            let start = self.out.place();
            self.out.content(self.item.year_suffix());
            self.memory.year_suffix = start..self.out.place();
        }
    }
}

/// The term for a month or season.
fn month(date: &DatePoint) -> Option<Term> {
    let of = |terms: &[Term], number: u8| {
        let index = usize::from(number).checked_sub(1)?;
        terms.get(index).copied()
    };
    of(&MONTHS, date.month).or_else(|| of(&SEASONS, date.season))
}

// Writing to a string cannot fail, so the results below are ignored.

/// The term behind a year before 1000. The eras of Japan start later.
fn era(date: &DatePoint) -> Option<Term> {
    match date.year {
        ..0 => Some(Term::Bc),
        0..1000 => Some(Term::Ad),
        _ => None,
    }
}

fn write_year(out: &mut String, date: &DatePoint, form: Option<DatePartForm>) {
    let year = date.year;
    if form == Some(DatePartForm::Imperial) {
        let date = (year, date.month, date.day);
        if let Some(((first, ..), era)) = ERAS.iter().find(|(start, _)| *start <= date) {
            _ = write!(
                out,
                "{era}{}",
                year.saturating_sub(*first).saturating_add(1)
            );
            return;
        }
    }
    if form == Some(DatePartForm::Short) && year >= 1000 {
        _ = write!(out, "{:02}", year % 100);
        return;
    }
    _ = write!(out, "{}", year.unsigned_abs());
}

fn write_month(out: &mut String, date: &DatePoint, form: Option<DatePartForm>, locale: &Locale) {
    match form {
        // Readers would not understand the number of a season.
        Some(DatePartForm::Numeric) if date.month != 0 => _ = write!(out, "{}", date.month),
        Some(DatePartForm::NumericLeadingZeros) if date.month != 0 => {
            _ = write!(out, "{:02}", date.month);
        }
        _ => {
            let form = match form {
                Some(DatePartForm::Short) => TermForm::Short,
                _ => TermForm::Long,
            };
            let name = month(date).map_or("", |month| locale.term(month, form, false));
            out.push_str(&typeset(name));
        }
    }
}

fn write_day(out: &mut String, date: &DatePoint, form: Option<DatePartForm>, locale: &Locale) {
    match form {
        Some(DatePartForm::NumericLeadingZeros) => _ = write!(out, "{:02}", date.day),
        Some(DatePartForm::Ordinal) if date.day == 1 || !locale.limits_day_ordinals() => {
            let gender = month(date).and_then(|month| locale.gender(month));
            _ = write!(
                out,
                "{}{}",
                date.day,
                typeset(locale.ordinal(date.day.into(), gender))
            );
        }
        _ => _ = write!(out, "{}", date.day),
    }
}
