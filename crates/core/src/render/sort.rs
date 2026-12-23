//! Sort keys.
//!
//! A key is rendered like the text of a cite, but in a form that sorts well:
//! family names first, no labels, and dates as numbers.

use std::cmp::Ordering;
use std::fmt::Write;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale_core::Locale as Tag;

use super::{Item, Memory, Setup, Walker};
use crate::date::{Date, DatePoint, RangeEnd};
use crate::date_format::DatePartName;
use crate::error::Result;
use crate::names::{NameForm, NameOptions, Names};
use crate::options::{SortBy, SortKey};
use crate::output::Buffer;
use crate::reference::Field;
use crate::style::Section;
use crate::vocab::{Variable, VariableKind};

/// The texts that a reference is sorted by, one for each `cs:key`.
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

    /// Renders all keys of a section.
    pub fn new(
        setup: &Setup,
        section: &Section,
        item: &Item,
        memory: &mut Memory,
        out: &mut Buffer,
    ) -> Result<Self> {
        let mut text = String::new();
        let mut ends = Vec::with_capacity(section.sort.len());
        for key in &section.sort {
            out.clear();
            let item = Item {
                sort: Some(key),
                ..*item
            };
            let mut walker = Walker::new(setup, &item, memory, out);
            match key.by {
                SortBy::Variable(variable) => walker.key(variable, &section.name_options)?,
                SortBy::Macro(index) => {
                    let called = setup.style.macros.get(index as usize);
                    if let Some(nodes) = called.and_then(|m| m.nodes.clone()) {
                        walker.run(nodes)?;
                    }
                }
                SortBy::Unknown => {}
            }
            if out.text.is_empty() && memory.counts_names {
                // No names at all are fewer than one, and not a missing key.
                out.text.push('0');
            }
            strip_punctuation(&out.text, &mut text);
            // The limit on the size of the output is far below 4 GiB.
            ends.push(text.len() as u32);
        }
        Ok(Keys {
            text: text.into(),
            ends: ends.into(),
        })
    }

    fn get(&self, index: usize) -> &str {
        let end = |i: usize| self.ends.get(i).map_or(0, |&end| end as usize);
        let start = index.checked_sub(1).map_or(0, end);
        self.text.get(start..end(index)).unwrap_or_default()
    }
}

/// Copies text without punctuation, which does not count for the order. Text
/// that has nothing else is kept as it is.
fn strip_punctuation(text: &str, out: &mut String) {
    let start = out.len();
    let mut last_is_digit = false;
    let mut chars = text.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if !is_punctuation(c) {
            out.push(c);
        } else if last_is_digit && chars.peek().is_some_and(char::is_ascii_digit) {
            // The two ends of a range must not become one number.
            out.push(' ');
        }
        last_is_digit = c.is_ascii_digit();
    }
    if out.len() == start {
        out.push_str(text);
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
pub struct Sorter(Option<CollatorBorrowed<'static>>);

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
        // The data is part of the program, so this does not fail.
        Sorter(Collator::try_new(preferences, options).ok())
    }

    /// Compares two references. Each comes with its number, which is the key
    /// for `citation-number`. References without a key come last.
    pub fn compare(&self, by: &[SortKey], a: (&Keys, u32), b: (&Keys, u32)) -> Ordering {
        for (i, key) in by.iter().enumerate() {
            let order = if key.by == SortBy::Variable(Variable::CitationNumber) {
                a.1.cmp(&b.1)
            } else {
                match (a.0.get(i), b.0.get(i)) {
                    (a, b) if a == b => continue,
                    ("", _) => return Ordering::Greater,
                    (_, "") => return Ordering::Less,
                    (a, b) => self.0.as_ref().map_or(a.cmp(b), |c| c.compare(a, b)),
                }
            };
            if order.is_ne() {
                return if key.descending {
                    order.reverse()
                } else {
                    order
                };
            }
        }
        Ordering::Equal
    }
}

impl Walker<'_> {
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
            Some(Field::Date(_)) => match self.item.reference.date(variable) {
                Some(field) if field.date.start.is_empty() => {
                    self.text(self.item.reference.get(field.literal))
                }
                Some(field) => {
                    self.date_key(&field.date, |_| true);
                    Ok(())
                }
                None => Ok(()),
            },
            _ if variable.kind() == VariableKind::Names => Ok(()),
            _ if variable == Variable::CitationLabel => {
                let mut label = String::new();
                self.write_label(&mut label);
                self.text(&label)
            }
            _ if variable == Variable::CourtClass => self.text(self.court_class()),
            _ => self.text(self.item.text(variable)),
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
