//! Sort keys.
//!
//! A key is rendered like the text of a cite, but in a form that sorts well:
//! family names first, no labels, and dates as numbers.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt::Write;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale_core::Locale as Tag;

use super::{BYTES_PER_STEP, FrameKind, Item, Memory, Setup, Walker};
use crate::date::{Date, DatePoint, RangeEnd};
use crate::date_format::DatePartName;
use crate::document::Authors;
use crate::error::Result;
use crate::names::{NameForm, NameOptions, Names};
use crate::options::{SortBy, SortKey};
use crate::output::{Buffer, Place};
use crate::reference::Field;
use crate::style::{Kind, Section};
use crate::vocab::{Variable, VariableKind};

/// The texts that a reference is sorted by, one for each `cs:key`. Those that
/// nothing has asked for yet are missing at the end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys {
    text: Box<str>,
    ends: Box<[u32]>,
}

impl Keys {
    /// The size of the texts in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// How many keys are known.
    pub fn count(&self) -> usize {
        self.ends.len()
    }

    /// Renders the missing ones of the first `count` keys of a section and
    /// returns the number of steps.
    pub fn add(
        &mut self,
        count: usize,
        setup: &Setup,
        section: &Section,
        item: &Item,
        memory: &mut Memory,
        out: &mut Buffer,
    ) -> Result<usize> {
        let mut work = 0_usize;
        let mut text = String::from(std::mem::take(&mut self.text));
        let mut ends = Vec::from(std::mem::take(&mut self.ends));
        for key in section.sort.iter().take(count).skip(ends.len()) {
            out.clear();
            let item = Item {
                sort: Some(key),
                authors: match key.by {
                    SortBy::Names => Authors::Only,
                    _ => Authors::Shown,
                },
                ..*item
            };
            let mut walker = Walker::new(setup, &item, memory, out);
            match key.by {
                SortBy::Variable(variable) => walker.key(variable, &section.name_options)?,
                SortBy::Macro(index) => {
                    if let Some(nodes) = setup.style.macro_nodes(index, walker.module) {
                        walker.run(nodes)?;
                    }
                }
                SortBy::Names => {
                    if let Some((layout, _)) = setup.layout(section, item.reference) {
                        walker.run(layout.nodes.clone())?;
                    }
                }
                SortBy::Unknown => {}
            }
            work = work.saturating_add(1 + walker.work.get());
            if key.by == SortBy::Names {
                out.keep(Place::default(), memory.names());
            }
            if out.text.is_empty() && memory.counts_names {
                // No names at all are fewer than one, and not a missing key.
                out.text.push('0');
            }
            strip_punctuation(&out.text, &mut text);
            // The limit on the size of the output is far below 4 GiB.
            ends.push(text.len() as u32);
        }
        *self = Keys {
            text: text.into(),
            ends: ends.into(),
        };
        Ok(work)
    }

    fn get(&self, index: usize) -> &str {
        let end = |i: usize| self.ends.get(i).map_or(0, |&end| end as usize);
        let start = index.checked_sub(1).map_or(0, end);
        self.text.get(start..end(index)).unwrap_or_default()
    }
}

/// These stand around a term, an affix or another text of the style in a key
/// that is not finished yet.
const FIXED: [char; 2] = ['\u{1}', '\u{2}'];
/// Takes the place of the first one if the text does not count.
const IGNORED: char = '\u{3}';
/// Stands in front of a date, which is a word of its own.
const DATE: char = '\u{4}';

/// Makes the texts of the style at the end not count.
fn ignore_fixed(text: &mut String, from: usize) {
    let mut end = from;
    let mut is_fixed = false;
    for (at, c) in text.get(from..).unwrap_or_default().char_indices() {
        if FIXED.contains(&c) {
            is_fixed = c == FIXED[0];
        } else if !is_fixed && !c.is_whitespace() && !is_punctuation(c) {
            end = from + at + c.len_utf8();
        }
    }
    if let Some(fixed) = text.get(end..).filter(|t| t.contains(FIXED[0])) {
        let ignored = fixed.replace(FIXED[0], IGNORED.encode_utf8(&mut [0; 4]));
        text.truncate(end);
        text.push_str(&ignored);
    }
}

/// Copies text without punctuation, which does not count for the order. Text
/// that has nothing else is kept as it is.
fn strip_punctuation(text: &str, out: &mut String) {
    let start = out.len();
    out.reserve(text.len());
    let mut last_is_digit = false;
    let mut chars = text.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if FIXED.contains(&c) {
            continue;
        } else if c == IGNORED {
            chars.by_ref().find(|&c| c == FIXED[1]);
            continue;
        } else if c == DATE {
            let is_joined = out.len() > start && !out.ends_with(char::is_whitespace);
            out.extend(is_joined.then_some(' '));
        } else if c.is_whitespace() {
            // There is one behind an opening « as well.
            if out.len() > start {
                out.push(c);
            }
        } else if !is_punctuation(c) {
            out.push(c);
        } else if last_is_digit && chars.peek().is_some_and(char::is_ascii_digit) {
            // The two ends of a range must not become one number.
            out.push(' ');
        }
        last_is_digit = c.is_ascii_digit();
    }
    if out.len() == start {
        let is_text = |c: &char| !FIXED.contains(c) && ![IGNORED, DATE].contains(c);
        out.extend(text.chars().filter(is_text));
    }
}

fn is_punctuation(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_punctuation() && !"$+<=>^`|~".contains(c);
    }
    matches!(c,
        '¡' | '§' | '«' | '¶' | '·' | '»' | '¿'
        | '\u{2010}'..='\u{2027}'
        | '\u{2030}'..='\u{205e}'
        | '\u{2e00}'..='\u{2e7f}'
        | '\u{3001}'..='\u{3003}'
        | '\u{3008}'..='\u{3011}'
        | '\u{3014}'..='\u{301f}'
        | '\u{30fb}'
        | '\u{ff5b}'..='\u{ff65}')
}

/// Compares keys by the rules of a language. Case and accents do not count, as
/// in citeproc-js, and digits are compared as numbers.
pub struct Sorter {
    collator: Option<CollatorBorrowed<'static>>,
    is_plain: bool,
}

/// Languages that sort the letters from A to Z like English and have none that
/// consist of two, such as the Czech "ch". A test checks them.
const PLAIN: [&str; 38] = [
    "af", "ar", "bg", "ca", "de", "el", "en", "es", "eu", "fa", "fi", "fr", "gl", "he", "hi", "hy",
    "id", "is", "it", "ja", "km", "ko", "la", "mn", "ms", "nl", "pl", "pt", "ro", "ru", "sl", "sv",
    "tl", "tr", "uk", "und", "vi", "zh",
];

/// Compares two texts by the first characters that differ in more than their
/// case, if these are letters from A to Z or spaces. Most names and titles do so
/// early, and the full comparison is many times slower.
fn compare_plain(a: &str, b: &str) -> Option<Ordering> {
    let (mut a, mut b) = (a.bytes(), b.bytes());
    // The end comes before a space, and a space before all letters.
    let rank = |byte: Option<u8>| byte.map_or(0, |b| b.to_ascii_lowercase());
    loop {
        let (x, y) = (rank(a.next()), rank(b.next()));
        if x != y {
            let is_plain = |byte| matches!(byte, 0 | b' ' | b'a'..=b'z');
            // With an accent behind it, a letter can be another one.
            let is_alone = |mut rest: std::str::Bytes| rest.next().is_none_or(|b| b.is_ascii());
            let is_certain = is_plain(x) && is_plain(y) && is_alone(a) && is_alone(b);
            return is_certain.then(|| x.cmp(&y));
        } else if x == 0 {
            return Some(Ordering::Equal);
        }
    }
}

impl std::fmt::Debug for Sorter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sorter")
    }
}

impl Sorter {
    pub fn new(lang: &str) -> Self {
        let tag = Tag::try_from_str(lang).unwrap_or(Tag::UNKNOWN);
        let mut preferences = CollatorPreferences::from(&tag);
        preferences.numeric_ordering = Some(CollationNumericOrdering::True);
        let mut options = CollatorOptions::default();
        options.strength = Some(Strength::Primary);
        Sorter {
            // The data is part of the program, so this does not fail.
            collator: Collator::try_new(preferences, options).ok(),
            is_plain: tag.extensions.is_empty()
                && tag.id.variants.is_empty()
                && PLAIN.contains(&tag.id.language.as_str()),
        }
    }

    /// Compares two texts.
    fn compare_texts(&self, a: &str, b: &str) -> Ordering {
        let plain = self.is_plain.then(|| compare_plain(a, b)).flatten();
        plain.unwrap_or_else(|| match &self.collator {
            Some(collator) => collator.compare(a, b),
            None => a.cmp(b),
        })
    }

    /// Compares two references by all keys.
    pub fn compare(&self, by: &[SortKey], a: (&Keys, u32), b: (&Keys, u32)) -> Ordering {
        let mut orders = (0..by.len()).map(|index| self.compare_by(by, index, a, b));
        orders
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
    }

    /// Compares two references by the key with this index, which must be known.
    /// Each comes with its number, which is the key for `citation-number`.
    /// References without a key come last.
    pub fn compare_by(
        &self,
        by: &[SortKey],
        index: usize,
        a: (&Keys, u32),
        b: (&Keys, u32),
    ) -> Ordering {
        let Some(key) = by.get(index) else {
            return Ordering::Equal;
        };
        let order = if key.by == SortBy::Variable(Variable::CitationNumber) {
            a.1.cmp(&b.1)
        } else {
            match (a.0.get(index), b.0.get(index)) {
                (a, b) if a == b => return Ordering::Equal,
                ("", _) => return Ordering::Greater,
                (_, "") => return Ordering::Less,
                (a, b) => self.compare_texts(a, b),
            }
        };
        if key.descending {
            order.reverse()
        } else {
            order
        }
    }
}

impl Walker<'_> {
    /// A text of the style, which is marked if it is a part of a key.
    #[inline]
    pub(super) fn fixed<'t>(&self, text: &'t str) -> Cow<'t, str> {
        if self.item.sort.is_none() || text.is_empty() {
            return text.into();
        }
        format!("{}{text}{}", FIXED[0], FIXED[1]).into()
    }

    /// Writes the key for a variable.
    fn key(&mut self, variable: Variable, options: &NameOptions) -> Result<()> {
        match self.item.reference.field(variable) {
            Some(Field::Names { .. } | Field::Text(_))
                if variable.kind() == VariableKind::Names
                    || (variable == Variable::Authority && self.setup.style.csl_m) =>
            {
                let mut names = Names::new(0, 0);
                names.options = [*options; 2];
                let mut options = self.name_options(&names.options);
                options.form = Some(NameForm::Long);
                self.name_variables(&names, &options, &[variable])
            }
            Some(Field::Date(_)) => {
                let date = self.item.date(variable).map(|(date, _)| date);
                if let Some(date) = date.filter(|date| !date.start.is_empty()) {
                    self.date_key(&date, |_| true);
                }
                Ok(())
            }
            _ if variable.kind() == VariableKind::Names => Ok(()),
            _ if variable == Variable::CitationLabel => {
                let mut label = String::new();
                self.write_label(&mut label);
                self.text(&label)
            }
            _ if variable == Variable::CourtClass => self.text(self.court_class()),
            _ => self.text(self.sorted_text(variable)),
        }
    }

    /// Writes a date as a number whose last digits are month and day. Unknown
    /// parts and those that are not shown become zeros. A range is longer than
    /// a single date, so it comes behind it.
    pub(super) fn date_key(&mut self, date: &Date, shows: impl Fn(DatePartName) -> bool) {
        let parts = [DatePartName::Year, DatePartName::Month, DatePartName::Day];
        if !parts.into_iter().any(&shows) {
            return;
        }
        // In "c. 1999", only the year counts. This holds for all texts in front
        // of it in the same macro, but not for those in macros around it.
        let is_macro = |node: u32| {
            let node = self.setup.style.nodes.get(node as usize);
            node.is_some_and(|node| matches!(node.kind, Kind::Macro(_)))
        };
        let mut frames = self.memory.frames.iter().rev();
        let within = frames.find(|f| f.kind == FrameKind::Group && is_macro(f.node));
        let from = within.map_or(0, |frame| frame.piece.start.text);
        self.count(self.out.text.len().saturating_sub(from) / BYTES_PER_STEP);
        ignore_fixed(&mut self.out.text, from);
        self.out.text.push(DATE);
        // Makes every year positive.
        const OFFSET: i64 = 5_000_000_000;
        let mut write = |date: &DatePoint| {
            let part = |name, value: i64| if shows(name) { value } else { 0 };
            let year = part(DatePartName::Year, OFFSET + i64::from(date.year));
            let month = part(DatePartName::Month, date.month.into());
            let day = part(DatePartName::Day, date.day.into());
            // Writing to a string cannot fail.
            _ = write!(self.out.text, "{year}{month:02}{day:02} ");
        };
        write(&date.start);
        match &date.end {
            RangeEnd::None => {}
            RangeEnd::Open => write(&DatePoint {
                year: i32::MAX,
                ..DatePoint::default()
            }),
            RangeEnd::Date(end) => write(end),
        }
    }
}

#[cfg(test)]
mod tests;
