//! Localized terms, date formats and options.

use crate::date_format::{DateForm, DatePart, add};
use crate::error::{Error, Limits, Result, quote};
use crate::format::{Format, flag, word};
use crate::lang::Lang;
use crate::strings::{Interner, Strings, Sym};
use crate::vocab::{Term, TermForm, words};
use crate::xml::{Event, Reader};

words! {
Gender {
    Masculine = "masculine",
    Feminine = "feminine",
}
}

words! {
/// Which numbers an ordinal suffix belongs to.
OrdinalMatch {
    LastDigit = "last-digit",
    LastTwoDigits = "last-two-digits",
    WholeNumber = "whole-number",
}
}

#[derive(Clone, Copy, Debug)]
struct TermEntry {
    term: Term,
    form: TermForm,
    gender: Option<Gender>,
    single: Sym,
    multiple: Sym,
}

#[derive(Clone, Copy, Debug)]
pub struct Ordinal {
    /// 0 to 99, or `None` for the suffix of all other numbers.
    pub number: Option<u8>,
    pub gender: Option<Gender>,
    pub matches: OrdinalMatch,
    pub text: Sym,
}

#[derive(Clone, Debug)]
pub struct DateFormat {
    pub parts: Vec<DatePart>,
    pub delimiter: Sym,
    pub format: Format,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LocaleOptions {
    pub limit_day_ordinals_to_day_1: Option<bool>,
    pub punctuation_in_quote: Option<bool>,
    // CSL-M, all of them lists.
    pub skip_words: Option<Sym>,
    pub leading_noise_words: Option<Sym>,
    pub name_as_sort_order: Option<Sym>,
    pub name_never_short: Option<Sym>,
    pub jurisdiction_preference: Option<Sym>,
}

/// CSL-M: gives the courts of a country a class that styles can test.
#[derive(Clone, Copy, Debug)]
pub struct CourtClass {
    pub name: Sym,
    pub country: Sym,
    /// Separated by spaces.
    pub courts: Sym,
}

/// Localization data from a locale file.
#[derive(Debug, Default)]
pub struct Locale {
    lang: Option<Lang>,
    strings: Strings,
    /// Sorted by term and form, without duplicates.
    terms: Vec<TermEntry>,
    ordinals: Vec<Ordinal>,
    /// Ordinals written as words, for the numbers 1 to 10.
    long_ordinals: Vec<Ordinal>,
    /// Indexed by `DateForm`.
    dates: [Option<DateFormat>; 3],
    options: LocaleOptions,
    court_classes: Vec<CourtClass>,
}

impl Locale {
    /// Reads a locale file.
    pub fn parse(xml: &[u8], limits: &Limits) -> Result<Self> {
        let mut reader = Reader::new(xml, limits)?;
        match reader.next()? {
            Event::Start("locale") => {}
            _ => return Err(Error::invalid(reader.offset(), "the file is not a locale")),
        }
        let locale = Self::read(&mut reader)?;
        if locale.lang.is_none() {
            return Err(Error::invalid(0, "the locale has no language"));
        }
        reader.next()?;
        Ok(locale)
    }

    /// The language, for example `de-AT`. A `cs:locale` inside a style may
    /// apply to all languages and then has none.
    pub fn lang(&self) -> Option<&str> {
        self.lang.as_ref().map(Lang::as_str)
    }

    /// Reads a `cs:locale` whose start tag was just returned.
    pub(crate) fn read(reader: &mut Reader) -> Result<Self> {
        let mut locale = Locale::default();
        let mut strings = Interner::default();
        for a in reader.attributes() {
            if a.name == "xml:lang" && !a.value.trim().is_empty() {
                locale.lang = Some(word(a, Lang::parse)?);
            }
        }
        loop {
            match reader.next()? {
                Event::Start("terms") => locale.read_terms(reader, &mut strings)?,
                Event::Start("date") => locale.read_date(reader, &mut strings)?,
                Event::Start("style-options") => locale.read_options(reader, &mut strings)?,
                Event::Start("court-class") => locale.read_court_class(reader, &mut strings)?,
                Event::Start("info") => reader.skip()?,
                Event::Start(name) => return Err(reader.unexpected(name)),
                Event::Text(_) => {}
                Event::End | Event::Eof => break,
            }
        }
        locale.sort_terms();
        locale.strings = strings.finish();
        Ok(locale)
    }

    /// Sorts for binary search. The last of several equal definitions counts.
    fn sort_terms(&mut self) {
        self.terms.reverse();
        self.terms.sort_by_key(|t| (t.term, t.form));
        self.terms.dedup_by_key(|t| (t.term, t.form));
        self.terms.shrink_to_fit();
    }

    fn read_terms<'a>(
        &mut self,
        reader: &mut Reader<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<()> {
        loop {
            match reader.next()? {
                Event::Start("term") => self.read_term(reader, strings)?,
                Event::Start(name) => return Err(reader.unexpected(name)),
                Event::Text(_) => {}
                Event::End | Event::Eof => return Ok(()),
            }
        }
    }

    fn read_term<'a>(&mut self, reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<()> {
        let offset = reader.offset();
        let (mut form, mut gender, mut gender_form, mut matches) =
            (TermForm::Long, None, None, None);
        let mut attributes = reader.take_attributes();
        let mut name = None;
        for a in &mut attributes {
            match a.name {
                "name" => name = Some(std::mem::take(&mut a.value)),
                "form" => form = word(a, TermForm::parse)?,
                "gender" => gender = Some(word(a, Gender::parse)?),
                "gender-form" => gender_form = Some(word(a, Gender::parse)?),
                "match" => matches = Some(word(a, OrdinalMatch::parse)?),
                _ => {}
            }
        }
        reader.recycle(attributes);
        let name = name.ok_or_else(|| Error::invalid(offset, "a term has no name"))?;
        let (single, multiple) = read_term_text(reader, strings)?;
        let ordinal = |number: Option<u8>| Ordinal {
            number,
            gender: gender_form,
            matches: matches.unwrap_or(match number {
                Some(10..) => OrdinalMatch::LastTwoDigits,
                _ => OrdinalMatch::LastDigit,
            }),
            text: single,
        };
        let number = |digits: &str| {
            let valid = digits.len() == 2 && digits.bytes().all(|b| b.is_ascii_digit());
            let number = valid.then(|| digits.parse().ok()).flatten();
            number.ok_or_else(|| Error::invalid(offset, format!("unknown term {}", quote(&name))))
        };
        if name == "ordinal" {
            self.ordinals.push(ordinal(None));
        } else if let Some(digits) = name.strip_prefix("ordinal-") {
            self.ordinals.push(ordinal(Some(number(digits)?)));
        } else if let Some(digits) = name.strip_prefix("long-ordinal-") {
            self.long_ordinals.push(ordinal(Some(number(digits)?)));
        } else if let Some(term) = Term::parse(&name).or_else(|| Term::locator(&name)) {
            self.terms.push(TermEntry {
                term,
                form,
                gender,
                single,
                multiple,
            });
        }
        // Other terms are left out. No style element can ask for them.
        Ok(())
    }

    fn read_date<'a>(&mut self, reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<()> {
        let offset = reader.offset();
        let mut form = None;
        let mut date = DateFormat {
            parts: Vec::new(),
            delimiter: Sym::default(),
            format: Format::default(),
        };
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "form" => form = Some(word(a, DateForm::parse)?),
                "delimiter" => date.delimiter = add(a, strings),
                _ => _ = date.format.read(a)?,
            }
        }
        reader.recycle(attributes);
        loop {
            match reader.next()? {
                Event::Start("date-part") => date.parts.push(DatePart::read(reader, strings)?),
                Event::Start(name) => return Err(reader.unexpected(name)),
                Event::Text(_) => {}
                Event::End | Event::Eof => break,
            }
        }
        let form = form.ok_or_else(|| Error::invalid(offset, "a localized date has no form"))?;
        if let Some(slot) = self.dates.get_mut(form as usize) {
            *slot = Some(date);
        }
        Ok(())
    }

    fn read_options<'a>(
        &mut self,
        reader: &mut Reader<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<()> {
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            let options = &mut self.options;
            match a.name {
                "limit-day-ordinals-to-day-1" => {
                    options.limit_day_ordinals_to_day_1 = Some(flag(a)?)
                }
                "punctuation-in-quote" => options.punctuation_in_quote = Some(flag(a)?),
                "skip-words" => options.skip_words = Some(add(a, strings)),
                "leading-noise-words" => options.leading_noise_words = Some(add(a, strings)),
                "name-as-sort-order" => options.name_as_sort_order = Some(add(a, strings)),
                "name-never-short" => options.name_never_short = Some(add(a, strings)),
                "jurisdiction-preference" => {
                    options.jurisdiction_preference = Some(add(a, strings))
                }
                _ => {}
            }
        }
        reader.recycle(attributes);
        reader.skip()
    }

    fn read_court_class<'a>(
        &mut self,
        reader: &mut Reader<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<()> {
        let mut class = CourtClass {
            name: Sym::default(),
            country: Sym::default(),
            courts: Sym::default(),
        };
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "name" => class.name = add(a, strings),
                "country" => class.country = add(a, strings),
                "courts" => class.courts = add(a, strings),
                _ => {}
            }
        }
        reader.recycle(attributes);
        self.court_classes.push(class);
        reader.skip()
    }
}

/// Reads the content of `cs:term`: either plain text, which then serves as
/// singular and plural, or `cs:single` and `cs:multiple`.
fn read_term_text<'a>(reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<(Sym, Sym)> {
    let (mut single, mut multiple) = (None, None);
    let mut plain = String::new();
    reader.keep_space(true);
    loop {
        match reader.next()? {
            Event::Start("single") => single = Some(strings.add(reader.text()?)),
            Event::Start("multiple") => multiple = Some(strings.add(reader.text()?)),
            Event::Start(name) => return Err(reader.unexpected(name)),
            Event::Text(text) => plain.push_str(&text),
            Event::End | Event::Eof => break,
        }
    }
    reader.keep_space(false);
    Ok(match (single, multiple) {
        (None, None) => {
            let text = strings.add(plain);
            (text, text)
        }
        (Some(one), None) | (None, Some(one)) => (one, one),
        (Some(single), Some(multiple)) => (single, multiple),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRENCH: &str = r#"<locale xmlns="http://purl.org/net/xbiblio/csl" version="1.0" xml:lang="fr-FR">
        <info><translator><name>N</name></translator></info>
        <style-options punctuation-in-quote="false" limit-day-ordinals-to-day-1="true"/>
        <date form="text" delimiter=" "><date-part name="day" form="ordinal"/><date-part name="year" prefix="("/></date>
        <terms>
          <term name="edition" gender="feminine"><single>édition</single><multiple>éditions</multiple></term>
          <term name="edition" form="short">éd.</term>
          <term name="and"/>
          <term name="page-range-delimiter"> </term>
          <term name="sub verbo">s.v.</term>
          <term name="made-up">x</term>
          <term name="ordinal">e</term>
          <term name="ordinal-01" gender-form="feminine" match="whole-number">re</term>
          <term name="ordinal-12">x</term>
          <term name="long-ordinal-01">premier</term>
        </terms></locale>"#;

    fn parse(xml: &str) -> Result<Locale> {
        Locale::parse(xml.as_bytes(), &Limits::default())
    }

    #[test]
    fn reads_a_locale_file() {
        let locale = parse(FRENCH).unwrap();
        assert_eq!(locale.lang(), Some("fr-FR"));
        assert_eq!(locale.options.punctuation_in_quote, Some(false));
        assert_eq!(locale.options.limit_day_ordinals_to_day_1, Some(true));
        let date = locale.dates[DateForm::Text as usize].as_ref().unwrap();
        assert_eq!(date.parts.len(), 2);
        assert_eq!(locale.strings.get(date.parts[1].prefix), "(");
        assert!(locale.dates[DateForm::Numeric as usize].is_none());
        assert_eq!(locale.terms.len(), 5);
        let text = |i: usize| locale.strings.get(locale.ordinals[i].text);
        assert_eq!([text(0), text(1)], ["e", "re"]);
        use OrdinalMatch::{LastDigit, LastTwoDigits, WholeNumber};
        assert_eq!(
            locale
                .ordinals
                .iter()
                .map(|o| o.matches)
                .collect::<Vec<_>>(),
            [LastDigit, WholeNumber, LastTwoDigits]
        );
        assert_eq!(locale.long_ordinals.len(), 1);
    }

    #[test]
    fn refuses_other_files_and_broken_terms() {
        for (from, to) in [
            ("xml:lang=\"fr-FR\"", ""),
            ("fr-FR", "../etc"),
            ("ordinal-12", "ordinal-+1"),
            ("term name=\"and\"", "term"),
            ("form=\"text\"", ""),
            ("<single>", "<single><b/>"),
            ("whole-number", "number"),
        ] {
            let xml = FRENCH.replacen(from, to, 1);
            assert_ne!(xml, FRENCH);
            assert!(parse(&xml).is_err(), "{to}");
        }
        assert!(parse("<style xmlns='http://purl.org/net/xbiblio/csl'/>").is_err());
    }
}
