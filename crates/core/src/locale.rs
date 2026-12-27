//! Localized terms, date formats and options.

use crate::date_format::{DateForm, DatePart, add};
use crate::error::{Error, Limits, Result, quote};
use crate::format::{Format, flag, word};
use crate::lang::Lang;
use crate::sorting::sort_by_key;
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

/// A term that only the style knows.
#[derive(Clone, Copy, Debug)]
struct OwnTerm {
    name: Sym,
    form: TermForm,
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
#[derive(Clone, Debug, Default)]
pub struct Locale {
    lang: Option<Lang>,
    strings: Strings,
    /// Sorted by term and form, without duplicates.
    terms: Vec<TermEntry>,
    /// Where the entries of each term begin, and the end of the last ones.
    /// Terms are looked up far more often than anything else.
    term_starts: Box<[u16]>,
    /// Sorted by the text of the name and by form, without duplicates.
    own_terms: Vec<OwnTerm>,
    ordinals: Vec<Ordinal>,
    /// Ordinals written as words, for the numbers 1 to 10.
    long_ordinals: Vec<Ordinal>,
    /// Indexed by `DateForm`.
    dates: [Option<DateFormat>; 3],
    options: LocaleOptions,
    court_classes: Vec<CourtClass>,
}

/// The gender of a noun and those that can stand in for it. Some locales have
/// no neuter ordinals, but nouns without a gender.
fn genders(first: Option<Gender>) -> impl Iterator<Item = Option<Gender>> {
    [first, Some(Gender::Feminine), Some(Gender::Masculine)].into_iter()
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

    /// The word for "and", which can stand between numbers.
    pub(crate) fn and(&self) -> &str {
        self.term(Term::And, TermForm::Long, false)
    }

    /// CSL-M: the variants of modules that a style prefers.
    pub(crate) fn jurisdiction_preference(&self) -> &str {
        let list = self.options.jurisdiction_preference;
        self.strings.get(list.unwrap_or_default())
    }

    /// CSL-M: words that can move to the end of a title, separated by commas.
    pub(crate) fn leading_noise_words(&self) -> &str {
        let words = self.options.leading_noise_words;
        self.strings.get(words.unwrap_or_default())
    }

    /// CSL-M: the languages in which the family name stands first, and those
    /// whose names have no short form.
    pub(crate) fn languages_of_names(&self) -> [&str; 2] {
        let options = &self.options;
        [options.name_as_sort_order, options.name_never_short]
            .map(|list| self.strings.get(list.unwrap_or_default()))
    }

    /// Whether a line must not break between a particle and the family name.
    pub(crate) fn binds_particles(&self) -> bool {
        let language = self.lang.as_ref().map(Lang::language);
        matches!(language, Some("cs" | "fr" | "ru"))
    }

    /// Combines the locales inside a style with locale files for one language,
    /// following the fallback order of the specification. Every term, date
    /// format and option comes from the first source that has it.
    pub(crate) fn merge(lang: &Lang, in_style: &[Locale], files: &[&Locale]) -> Self {
        let chain = lang.fallback();
        let dialect = chain.first();
        let is = |locale: &Locale, wanted: Option<&Lang>| locale.lang.as_ref() == wanted;
        // Within a style, the last of several equal definitions counts.
        let in_style = |wanted: Option<&Lang>| {
            let matching: Vec<&Locale> = in_style.iter().rev().filter(|l| is(l, wanted)).collect();
            matching
        };
        let mut sources = in_style(dialect);
        sources.extend(in_style(Lang::parse(lang.language()).as_ref()));
        sources.extend(in_style(None));
        sources.extend(
            chain
                .iter()
                .filter_map(|l| files.iter().copied().find(|f| is(f, Some(l)))),
        );

        let mut strings = Interner::default();
        let mut merged = Locale {
            lang: dialect.cloned(),
            ..Locale::default()
        };
        for source in sources {
            merged.add_missing(source, &mut strings);
        }
        merged.sort_terms();
        merged.strings = strings.finish();
        merged.sort_own_terms();
        merged
    }

    /// Adds what a source of lower priority has and `self` lacks. Terms are
    /// only appended, so that a stable sort leaves the first one in front.
    fn add_missing<'a>(&mut self, source: &'a Locale, strings: &mut Interner<'a>) {
        let mut copy = |sym: Sym| strings.add(source.strings.get(sym));
        self.terms.extend(source.terms.iter().map(|t| TermEntry {
            single: copy(t.single),
            multiple: copy(t.multiple),
            ..*t
        }));
        self.own_terms
            .extend(source.own_terms.iter().map(|t| OwnTerm {
                name: copy(t.name),
                single: copy(t.single),
                multiple: copy(t.multiple),
                ..*t
            }));
        // Ordinal suffixes only make sense together, so they are not mixed.
        if self.ordinals.is_empty() {
            let suffixes = source.ordinals.iter();
            self.ordinals = suffixes
                .map(|o| Ordinal {
                    text: copy(o.text),
                    ..*o
                })
                .collect();
        }
        // Words of another language do not fill in for a gender.
        let language = |locale: &Locale| locale.lang.as_ref().map(|l| l.language().to_owned());
        let is_foreign = source.lang.is_some() && language(source) != language(self);
        for o in &source.long_ordinals {
            let same = |known: &Ordinal| {
                known.number == o.number && (is_foreign || known.gender == o.gender)
            };
            if !self.long_ordinals.iter().any(same) {
                self.long_ordinals.push(Ordinal {
                    text: copy(o.text),
                    ..*o
                });
            }
        }
        for (slot, date) in self.dates.iter_mut().zip(&source.dates) {
            if let (None, Some(date)) = (&slot, date) {
                let part = |p: &DatePart| DatePart {
                    prefix: copy(p.prefix),
                    suffix: copy(p.suffix),
                    range_delimiter: p.range_delimiter.map(&mut copy),
                    ..*p
                };
                let parts = date.parts.iter().map(part).collect();
                *slot = Some(DateFormat {
                    parts,
                    delimiter: copy(date.delimiter),
                    ..*date
                });
            }
        }
        let (own, other) = (&mut self.options, &source.options);
        own.limit_day_ordinals_to_day_1 = own
            .limit_day_ordinals_to_day_1
            .or(other.limit_day_ordinals_to_day_1);
        own.punctuation_in_quote = own.punctuation_in_quote.or(other.punctuation_in_quote);
        for (own, other) in [
            (&mut own.skip_words, other.skip_words),
            (&mut own.leading_noise_words, other.leading_noise_words),
            (&mut own.name_as_sort_order, other.name_as_sort_order),
            (&mut own.name_never_short, other.name_never_short),
            (
                &mut own.jurisdiction_preference,
                other.jurisdiction_preference,
            ),
        ] {
            *own = own.or_else(|| other.map(&mut copy));
        }
        self.court_classes
            .extend(source.court_classes.iter().map(|c| CourtClass {
                name: copy(c.name),
                country: copy(c.country),
                courts: copy(c.courts),
            }));
    }

    /// Finds a term. A form that is not defined falls back to another one,
    /// and an unknown term is empty.
    pub(crate) fn term(&self, term: Term, form: TermForm, plural: bool) -> &str {
        let entries = self.entries(term);
        let mut form = Some(form);
        while let Some(wanted) = form {
            if let Some(entry) = entries.iter().find(|t| t.form == wanted) {
                let sym = if plural { entry.multiple } else { entry.single };
                return self.strings.get(sym);
            }
            form = wanted.fallback();
        }
        ""
    }

    /// Finds a term that has no entry in [`Term`], in the same way.
    pub(crate) fn own_term(&self, name: &str, form: TermForm, plural: bool) -> &str {
        let mut form = Some(form);
        while let Some(wanted) = form {
            let key = |t: &OwnTerm| self.strings.get(t.name).cmp(name).then(t.form.cmp(&wanted));
            if let Ok(i) = self.own_terms.binary_search_by(key) {
                let entry = self.own_terms.get(i);
                let sym = entry.map(|t| if plural { t.multiple } else { t.single });
                return self.strings.get(sym.unwrap_or_default());
            }
            form = wanted.fallback();
        }
        ""
    }

    /// CSL-M: the words that stay in lower case in titles, as a list.
    pub(crate) fn skip_words(&self) -> Option<&str> {
        self.options.skip_words.map(|list| self.strings.get(list))
    }

    pub(crate) fn has_own_term(&self, name: &str) -> bool {
        let name_of = |t: &OwnTerm| self.strings.get(t.name).cmp(name);
        self.own_terms.binary_search_by(name_of).is_ok()
    }

    /// A localized date format, with the strings that belong to it.
    pub(crate) fn date(&self, form: DateForm) -> Option<(&DateFormat, &Strings)> {
        let date = self.dates.get(form as usize)?.as_ref()?;
        Some((date, &self.strings))
    }

    /// Whether only the first day of a month is an ordinal, as in French.
    /// CSL-M: the class of a court in a country, or an empty text.
    pub(crate) fn court_class(&self, country: &str, court: &str) -> &str {
        let mut classes = self.court_classes.iter();
        let class = classes.find(|class| {
            let mut courts = self.strings.get(class.courts).split_ascii_whitespace();
            self.strings.get(class.country) == country && courts.any(|one| one == court)
        });
        class.map_or("", |class| self.strings.get(class.name))
    }

    pub(crate) fn limits_day_ordinals(&self) -> bool {
        self.options.limit_day_ordinals_to_day_1.unwrap_or(false)
    }

    /// Whether periods and commas move into quotation marks.
    pub(crate) fn punctuation_in_quote(&self) -> bool {
        self.options.punctuation_in_quote.unwrap_or(false)
    }

    /// The gender of the noun that a term stands for.
    pub(crate) fn gender(&self, term: Term) -> Option<Gender> {
        let mut entries = self.entries(term).iter();
        entries.find(|t| t.form == TermForm::Long)?.gender
    }

    /// The suffix that makes a number an ordinal.
    pub(crate) fn ordinal(&self, number: u32, gender: Option<Gender>) -> &str {
        let found = genders(gender).find_map(|gender| self.ordinal_of(number, gender));
        self.strings.get(found.map(|o| o.text).unwrap_or_default())
    }

    /// The suffix for a gender, or else the neuter one.
    fn ordinal_of(&self, number: u32, gender: Option<Gender>) -> Option<&Ordinal> {
        let find = |wanted: &dyn Fn(&Ordinal) -> bool| {
            let of = |gender| {
                let mut all = self.ordinals.iter().rev();
                all.find(|o| o.gender == gender && wanted(o))
            };
            of(gender).or_else(|| of(None))
        };
        let matches = |o: &Ordinal| {
            o.number.is_some_and(|n| match o.matches {
                OrdinalMatch::LastDigit => number % 10 == u32::from(n),
                OrdinalMatch::LastTwoDigits => number % 100 == u32::from(n),
                OrdinalMatch::WholeNumber => number == u32::from(n),
            })
        };
        if find(&|o| o.number.is_none()).is_some() {
            find(&|o| o.number >= Some(10) && matches(o))
                .or_else(|| find(&matches))
                .or_else(|| find(&|o| o.number.is_none()))
        } else {
            // The scheme of CSL 1.0, which has no general suffix.
            let last = match (number % 100, number % 10) {
                (11..=13, _) => 4,
                (_, last @ 1..=3) => last as u8,
                _ => 4,
            };
            find(&|o| o.number == Some(last))
        }
    }

    /// The word for an ordinal, or an empty text if there is none.
    pub(crate) fn long_ordinal(&self, number: u32, gender: Option<Gender>) -> &str {
        let of = |gender| {
            let is = |o: &&Ordinal| o.gender == gender && o.number.map(u32::from) == Some(number);
            self.long_ordinals.iter().rev().find(is)
        };
        let found = of(gender).or_else(|| of(None));
        let found = found.or_else(|| genders(None).find_map(of));
        self.strings.get(found.map(|o| o.text).unwrap_or_default())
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
        locale.terms.reverse();
        locale.sort_terms();
        locale.strings = strings.finish();
        locale.own_terms.reverse();
        locale.sort_own_terms();
        Ok(locale)
    }

    /// The first of several equal definitions counts.
    fn sort_terms(&mut self) {
        sort_by_key(&mut self.terms, |t| (t.term, t.form));
        self.terms.dedup_by_key(|t| (t.term, t.form));
        self.terms.shrink_to_fit();
        // Each term has a handful of forms at most, so the numbers are small.
        let start = |term: usize| self.terms.partition_point(|t| (t.term as usize) < term) as u16;
        self.term_starts = (0..=Term::ALL.len()).map(start).collect();
    }

    /// All forms of a term.
    fn entries(&self, term: Term) -> &[TermEntry] {
        let term = term as usize;
        let start = |term: usize| self.term_starts.get(term).map(|&start| usize::from(start));
        let range = start(term).zip(start(term + 1));
        let entries = range.and_then(|(start, end)| self.terms.get(start..end));
        entries.unwrap_or_default()
    }

    /// The first of several equal definitions counts.
    fn sort_own_terms(&mut self) {
        let strings = &self.strings;
        let name = |t: &OwnTerm| strings.get(t.name);
        sort_by_key(&mut self.own_terms, |t| (name(t), t.form));
        self.own_terms.dedup_by_key(|t| (t.name, t.form));
        self.own_terms.shrink_to_fit();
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
        } else {
            self.own_terms.push(OwnTerm {
                name: strings.add(name),
                form,
                single,
                multiple,
            });
        }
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
            // Line breaks between the tags of an empty term are not its text.
            if plain.contains('\n') && plain.trim().is_empty() {
                plain.clear();
            }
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
          <term name="note">
          </term>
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
    fn finds_ordinals() {
        let french = parse(FRENCH).unwrap();
        let feminine = french.gender(Term::Edition);
        let suffix = |n, gender| french.ordinal(n, gender);
        assert_eq!(
            [1, 2, 21, 112].map(|n| suffix(n, feminine)),
            ["re", "e", "e", "x"]
        );
        assert_eq!(suffix(1, None), "e");
        assert_eq!(french.long_ordinal(1, feminine), "premier");
        assert_eq!(french.long_ordinal(2, None), "");
        let old: String = (1..=4)
            .map(|n| format!("<term name='ordinal-0{n}'>{n}</term>"))
            .collect();
        let old = format!(
            "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en'><terms>{old}</terms></locale>"
        );
        let old = parse(&old).unwrap();
        let suffixes = [1, 12, 22, 13, 7].map(|n| old.ordinal(n, None).to_owned());
        assert_eq!(suffixes, ["1", "4", "2", "4", "4"]);
    }

    #[test]
    fn has_no_ordinals_of_other_languages() {
        let word = |attributes: &str, text: &str| {
            format!("<terms><term name='long-ordinal-01'{attributes}>{text}</term></terms>")
        };
        let feminine = word(" gender-form='feminine'", "primeira");
        let portuguese = tagged("pt-PT", &feminine);
        let english = tagged("en-US", &word("", "first"));
        let files = [&portuguese, &english];
        let lang = Lang::parse("pt-PT").unwrap();
        let merged = Locale::merge(&lang, &[], &files);
        for gender in [None, Some(Gender::Masculine), Some(Gender::Feminine)] {
            assert_eq!(merged.long_ordinal(1, gender), "primeira");
        }
        // The style can still add one for its language.
        let own = tagged("pt", &word("", "1."));
        let merged = Locale::merge(&lang, &[own], &files);
        assert_eq!(merged.long_ordinal(1, None), "1.");
        assert_eq!(merged.long_ordinal(1, Some(Gender::Feminine)), "primeira");
    }

    #[test]
    fn keeps_terms_of_the_style() {
        let own = tagged(
            "",
            "<terms><term name='own'>1</term><term name='own' form='short'>2</term>\
             <term name='other'><single>3</single><multiple>4</multiple></term>\
             <term name='own'>5</term></terms>",
        );
        let more = tagged("en", &term("own", "6"));
        let merged = Locale::merge(&Lang::default(), &[own, more], &[]);
        for (name, form, plural, text) in [
            ("own", TermForm::Long, false, "6"),
            ("own", TermForm::Symbol, false, "2"),
            ("other", TermForm::Short, true, "4"),
            ("none", TermForm::Long, false, ""),
        ] {
            assert_eq!(merged.own_term(name, form, plural), text, "{name}");
        }
        let own = tagged("", &(term("own", "1") + &term("own", "2")));
        assert_eq!(own.own_term("own", TermForm::Long, false), "2");
        assert!(own.has_own_term("own") && !own.has_own_term("ow"));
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
        assert_eq!(locale.terms.len(), 6);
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

    /// A locale with one term that names its source, an option and ordinals.
    fn tagged(lang: &str, body: &str) -> Locale {
        let lang = if lang.is_empty() {
            String::new()
        } else {
            format!("xml:lang='{lang}'")
        };
        let xml = format!("<locale xmlns='http://purl.org/net/xbiblio/csl' {lang}>{body}</locale>");
        let mut reader = Reader::new(xml.as_bytes(), &Limits::default()).unwrap();
        reader.next().unwrap();
        Locale::read(&mut reader).unwrap()
    }

    fn term(name: &str, text: &str) -> String {
        format!("<terms><term name='{name}'>{text}</term></terms>")
    }

    #[test]
    fn follows_the_fallback_order() {
        let lang = Lang::parse("de-AT").unwrap();
        let in_style = ["", "de", "de-AT", "de-CH", "de"]
            .map(|l| tagged(l, &term("and", &format!("style {l}"))));
        let files = ["en-US", "de-DE", "de-AT", "fr-FR"]
            .map(|l| tagged(l, &term("and", &format!("file {l}"))));
        let files: Vec<&Locale> = files.iter().collect();
        let found = |in_style: &[Locale], files: &[&Locale]| {
            Locale::merge(&lang, in_style, files)
                .term(Term::And, TermForm::Long, false)
                .to_owned()
        };
        assert_eq!(found(&in_style, &files), "style de-AT");
        assert_eq!(found(&in_style[..2], &files), "style de");
        assert_eq!(found(&in_style[..1], &files), "style ");
        assert_eq!(found(&in_style[3..4], &files), "file de-AT");
        assert_eq!(found(&[], &files[..2]), "file de-DE");
        assert_eq!(found(&[], &files[..1]), "file en-US");
        assert_eq!(found(&[], &files[3..]), "");
    }

    /// "Locale fallback takes precedence over fallback of term forms."
    #[test]
    fn looks_in_all_locales_before_it_tries_another_form() {
        let lang = Lang::parse("de").unwrap();
        let german = tagged("de-DE", &term("page", "Seite"));
        let short = "<terms><term name='page' form='short'>p.</term></terms>";
        let english = tagged("en-US", short);
        let merged = Locale::merge(&lang, &[], &[&german, &english]);
        assert_eq!(merged.term(Term::Page, TermForm::Symbol, false), "p.");
        assert_eq!(merged.term(Term::Page, TermForm::Long, false), "Seite");
    }

    #[test]
    fn empty_terms_stop_the_fallback() {
        let lang = Lang::parse("en-US").unwrap();
        let file = tagged("en-US", &term("and", "and"));
        let merged = Locale::merge(&lang, &[tagged("en", &term("and", ""))], &[&file]);
        assert_eq!(merged.term(Term::And, TermForm::Short, false), "");
    }

    #[test]
    fn falls_back_to_other_forms() {
        let locale = parse(FRENCH).unwrap();
        let edition = |form, plural| locale.term(Term::Edition, form, plural);
        assert_eq!(edition(TermForm::Symbol, true), "éd.");
        assert_eq!(edition(TermForm::VerbShort, true), "éditions");
        assert_eq!(locale.term(Term::Page, TermForm::Long, false), "");
    }

    #[test]
    fn replaces_ordinals_as_a_whole_but_options_one_by_one() {
        let lang = Lang::parse("en-US").unwrap();
        let style = "<style-options punctuation-in-quote='true'/><terms><term name='ordinal'>.</term><term name='long-ordinal-02'>zwote</term></terms>";
        let file = "<style-options punctuation-in-quote='false' limit-day-ordinals-to-day-1='true'/><terms><term name='ordinal-01'>st</term><term name='long-ordinal-01'>first</term><term name='long-ordinal-02'>second</term></terms>";
        let merged = Locale::merge(&lang, &[tagged("", style)], &[&tagged("en-US", file)]);
        let texts = |list: &[Ordinal]| {
            list.iter()
                .map(|o| merged.strings.get(o.text).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(&merged.ordinals), ["."]);
        assert_eq!(texts(&merged.long_ordinals), ["zwote", "first"]);
        assert_eq!(merged.options.punctuation_in_quote, Some(true));
        assert_eq!(merged.options.limit_day_ordinals_to_day_1, Some(true));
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
