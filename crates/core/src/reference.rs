//! References as they come in CSL-JSON.

mod tidy;

use crate::date::{Date, DatePoint, integer};
use crate::error::{Error, Limits, Result};
use crate::json::{Reader, Value};
use crate::lang::{Lang, split_language};
use crate::multilingual::{Purpose, Wanted};
use crate::note;
use crate::sorting::sort_by_key;
use crate::vocab::{ItemType, Variable, VariableKind};

/// A piece of the text of a reference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    start: u32,
    length: u32,
}

impl Span {
    pub fn is_empty(self) -> bool {
        self.length == 0
    }

    fn of(self, text: &str) -> &str {
        let start = self.start as usize;
        text.get(start..start + self.length as usize)
            .unwrap_or_default()
    }
}

/// The data of one source. All of its text stands in a single string.
#[derive(Clone, Debug)]
pub struct Reference {
    text: Box<str>,
    id: Span,
    /// `None` for types that this version does not know.
    pub(crate) item_type: Option<ItemType>,
    known: Known,
    /// The values of the known variables, in the order of the variables.
    fields: Box<[Field]>,
    names: Box<[Name]>,
    dates: Box<[DateField]>,
    /// The ids in `seeAlso`, sorted by their text.
    related: Box<[Span]>,
    /// Few references have any, so the others only pay for a pointer.
    variants: Option<Box<Variants>>,
}

/// A set of variables, with one bit for each. Styles ask for far more variables
/// than a reference has, so it must be quick to see that one is missing.
#[derive(Clone, Copy, Debug, Default)]
struct Known([u64; Variable::ALL.len().div_ceil(64)]);

impl Known {
    fn new(variables: impl Iterator<Item = Variable>) -> Self {
        let mut known = Known::default();
        for variable in variables {
            if let Some(word) = known.0.get_mut(variable as usize / 64) {
                *word |= 1 << (variable as usize % 64);
            }
        }
        known
    }

    /// The position of a variable in the sorted list of all in the set.
    fn index(&self, variable: Variable) -> Option<usize> {
        let (before, behind) = self.0.split_at_checked(variable as usize / 64)?;
        let word = behind.first()?;
        let bit = 1 << (variable as usize % 64);
        if word & bit == 0 {
            return None;
        }
        let count = before.iter().map(|word| word.count_ones()).sum::<u32>();
        Some((count + (word & (bit - 1)).count_ones()) as usize)
    }
}

/// Translations and transliterations, an extension of Juris-M. Each list is
/// sorted by what it belongs to.
#[derive(Clone, Debug, Default)]
pub struct Variants {
    pub texts: Vec<Variant<Variable, Span>>,
    /// Variants of names, by the index of the name.
    pub names: Vec<Variant<u32, Name>>,
    /// The names that stand in the place of others.
    replaced: Vec<Replaced>,
    /// The languages of the fields themselves.
    pub text_languages: Vec<(Variable, Span)>,
    pub name_languages: Vec<(u32, Span)>,
    /// A translation or a reprint of the work.
    alternative: Option<Box<Reference>>,
}

/// A name that is not shown, because one of its variants takes its place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Replaced {
    of: u32,
    original: Name,
    /// The language of the variant.
    language: Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant<K, V> {
    pub of: K,
    /// A language code as it stands in the data.
    pub language: Span,
    pub value: V,
}

impl Variants {
    fn is_empty(&self) -> bool {
        self.texts.is_empty()
            && self.names.is_empty()
            && self.text_languages.is_empty()
            && self.name_languages.is_empty()
            && self.alternative.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Text(Span),
    /// Index of the first name and their number.
    Names {
        first: u32,
        count: u32,
    },
    /// Index of the date, which is much larger than the other fields.
    Date(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DateField {
    pub date: Date,
    /// The text of a date without a year, or the name of a season.
    pub literal: Span,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Name {
    pub family: Span,
    pub given: Span,
    pub dropping_particle: Span,
    pub non_dropping_particle: Span,
    pub suffix: Span,
    /// The name of an institution, or one that cannot be split.
    pub literal: Span,
    pub is_institution: bool,
    pub comma_suffix: bool,
    /// The family name always comes first, as in Chinese.
    pub static_ordering: bool,
    /// Whether to look for particles in the names. Unset if the data does not
    /// say so.
    pub parse_names: Option<bool>,
}

impl Name {
    /// Whether it is the name of an institution or one that cannot be split.
    pub(crate) fn is_literal(&self) -> bool {
        self.is_institution || !self.literal.is_empty()
    }

    fn is_empty(&self) -> bool {
        self.family.is_empty() && self.given.is_empty() && self.literal.is_empty()
    }

    fn parts(&self) -> [Span; 6] {
        [
            self.family,
            self.given,
            self.dropping_particle,
            self.non_dropping_particle,
            self.suffix,
            self.literal,
        ]
    }
}

impl Reference {
    /// Reads a CSL-JSON array of references, or a single one.
    ///
    /// Values that make no sense for their variable are left out, because one
    /// bad field should not make a whole library unusable. Malformed JSON and
    /// references without an `id` are errors.
    pub fn parse_all(json: &[u8], limits: &Limits) -> Result<Vec<Self>> {
        let mut reader = Reader::new(json, limits)?;
        let mut builder = Builder::default();
        let mut references = Vec::new();
        match reader.value()? {
            Value::Object => references.push(builder.reference(&mut reader)?),
            Value::Array => {
                while reader.item()? {
                    let offset = reader.offset();
                    if references.len() >= limits.references {
                        let message = format!("more than {} references", limits.references);
                        return Err(Error::limit(offset, message));
                    }
                    if reader.value()? != Value::Object {
                        return Err(Error::invalid(offset, "a reference must be an object"));
                    }
                    references.push(builder.reference(&mut reader)?);
                }
            }
            _ => return Err(Error::invalid(0, "expected an array of references")),
        }
        reader.finish()?;
        Ok(references)
    }

    /// The `id` by which cites name the reference.
    pub fn id(&self) -> &str {
        self.get(self.id)
    }

    pub(crate) fn get(&self, span: Span) -> &str {
        span.of(&self.text)
    }

    /// The text of a variable, or an empty one if it has none.
    pub(crate) fn plain(&self, variable: Variable) -> &str {
        match self.field(variable) {
            Some(Field::Text(span)) => self.get(*span),
            _ => "",
        }
    }

    /// Finds a variable. Some have two names, of which the data may use either.
    pub(crate) fn field(&self, variable: Variable) -> Option<&Field> {
        let find = |variable| {
            let index = self.known.index(variable)?;
            self.fields.get(index)
        };
        find(variable).or_else(|| {
            find(match variable {
                Variable::Event => Variable::EventTitle,
                Variable::EventTitle => Variable::Event,
                Variable::Supplement => Variable::SupplementNumber,
                Variable::SupplementNumber => Variable::Supplement,
                _ => return None,
            })
        })
    }

    pub(crate) fn date(&self, variable: Variable) -> Option<&DateField> {
        match self.field(variable) {
            Some(Field::Date(index)) => self.dates.get(*index as usize),
            _ => None,
        }
    }

    /// Whether both have the same value for a variable. `None` if neither of
    /// them has a value.
    pub(crate) fn has_same(&self, other: &Reference, variable: Variable) -> Option<bool> {
        let same = |a, b| self.get(a) == other.get(b);
        Some(match (self.field(variable), other.field(variable)) {
            (None, None) if variable == Variable::PageFirst => {
                return self.has_same(other, Variable::Page);
            }
            (None, None) => return None,
            (Some(&Field::Text(a)), Some(&Field::Text(b))) => same(a, b),
            (Some(&Field::Date(a)), Some(&Field::Date(b))) => {
                let (a, b) = (self.dates.get(a as usize)?, other.dates.get(b as usize)?);
                a.date == b.date && same(a.literal, b.literal)
            }
            (
                Some(&Field::Names { first: a, count }),
                Some(&Field::Names { first: b, count: n }),
            ) => {
                let pairs = self.names(a, count).iter().zip(other.names(b, n));
                count == n
                    && pairs.into_iter().all(|(a, b)| {
                        let parts = a.parts().into_iter().zip(b.parts());
                        parts.into_iter().all(|(a, b)| same(a, b))
                    })
            }
            _ => false,
        })
    }

    /// Whether `seeAlso` has the id of another reference.
    pub(crate) fn names_as_related(&self, other: &Reference) -> bool {
        let order = |span: &Span| self.get(*span).cmp(other.id());
        self.related.binary_search_by(order).is_ok()
    }

    /// The length of all texts.
    pub(crate) fn size(&self) -> usize {
        let alternative = self.alternative().map_or(0, |other| other.text.len());
        self.text.len() + alternative
    }

    /// CSL-M: the translation or reprint that stands together with the work.
    pub(crate) fn alternative(&self) -> Option<&Reference> {
        self.variants.as_ref()?.alternative.as_deref()
    }

    /// Whether the data says anything about languages.
    pub(crate) fn has_variants(&self) -> bool {
        self.variants.is_some()
    }

    /// The versions of a text in other languages.
    pub(crate) fn versions_of(&self, variable: Variable) -> &[Variant<Variable, Span>] {
        let texts = self.variants.as_ref().map(|v| v.texts.as_slice());
        let texts = texts.unwrap_or_default();
        let start = texts.partition_point(|v| v.of < variable);
        let end = texts.partition_point(|v| v.of <= variable);
        texts.get(start..end).unwrap_or_default()
    }

    /// The language that the data gives for a text.
    pub(crate) fn language_of(&self, variable: Variable) -> Option<&str> {
        let languages = &self.variants.as_ref()?.text_languages;
        let found = languages.binary_search_by_key(&variable, |(variable, _)| *variable);
        let (_, language) = languages.get(found.ok()?)?;
        Some(self.get(*language))
    }

    /// The language that the data gives for one of all names.
    pub(crate) fn language_of_name(&self, index: u32) -> Option<&str> {
        let languages = &self.variants.as_ref()?.name_languages;
        let found = languages.binary_search_by_key(&index, |(name, _)| *name);
        let (_, language) = languages.get(found.ok()?)?;
        Some(self.get(*language))
    }

    /// The versions of one of all names in other languages.
    pub(crate) fn versions_of_name(&self, index: u32) -> &[Variant<u32, Name>] {
        let names = self.variants.as_ref().map(|v| v.names.as_slice());
        let names = names.unwrap_or_default();
        let start = names.partition_point(|v| v.of < index);
        let end = names.partition_point(|v| v.of <= index);
        names.get(start..end).unwrap_or_default()
    }

    fn replaced(&self, index: u32) -> Option<&Replaced> {
        let replaced = &self.variants.as_ref()?.replaced;
        let found = replaced.binary_search_by_key(&index, |r| r.of);
        replaced.get(found.ok()?)
    }

    /// The name from the data if [`Reference::choose_names`] has replaced it.
    pub(crate) fn original_name(&self, index: u32) -> Option<&Name> {
        self.replaced(index).map(|replaced| &replaced.original)
    }

    /// The language of the variant that stands in the place of a name.
    pub(crate) fn language_of_variant(&self, index: u32) -> Option<&str> {
        let replaced = self.replaced(index)?;
        Some(self.get(replaced.language))
    }

    /// Puts the wanted version of each name in the place of the name, so that
    /// cites are compared by what they show.
    pub(crate) fn choose_names(&mut self, wanted: Option<&Wanted>) {
        let Some(mut variants) = self.variants.take() else {
            return;
        };
        for replaced in variants.replaced.drain(..) {
            if let Some(name) = self.names.get_mut(replaced.of as usize) {
                *name = replaced.original;
            }
        }
        if let Some(wanted) = wanted {
            for versions in variants.names.chunk_by(|a, b| a.of == b.of) {
                let of = versions.first().map_or(0, |v| v.of);
                let Some(&original) = self.names.get(of as usize) else {
                    continue;
                };
                let purpose = Purpose::Version(wanted.of_name(original.is_literal()).main);
                if let Some(found) = wanted.find(self, versions, purpose)
                    && let Some(name) = self.names.get_mut(of as usize)
                {
                    *name = found.value;
                    variants.replaced.push(Replaced {
                        of,
                        original,
                        language: found.language,
                    });
                }
            }
        }
        self.variants = Some(variants);
    }

    pub(crate) fn names(&self, first: u32, count: u32) -> &[Name] {
        let first = first as usize;
        self.names
            .get(first..first + count as usize)
            .unwrap_or_default()
    }
}

/// Finds the variable for a key of the data. The keys that differ from the
/// name of the variable come from the CSL-JSON schema.
fn variable(key: &str) -> Option<Variable> {
    match key {
        "journalAbbreviation" => Some(Variable::ContainerTitleShort),
        "shortTitle" => Some(Variable::TitleShort),
        "part" => Some(Variable::PartNumber),
        "printing" => Some(Variable::PrintingNumber),
        _ => Variable::parse(key),
    }
}

/// CSL-M: the key without the prefix for the variables of an alternative.
fn alternative(key: &str) -> Option<&str> {
    key.strip_prefix("alt-")
}

/// The key for the type of an alternative, without its prefix.
const OTHER_TYPE: &str = "type";

/// Collects the parts of a reference. Its memory is used again for the next
/// one, so every reference is stored in memory of exactly the right size.
#[derive(Default)]
struct Builder {
    text: String,
    fields: Vec<(Variable, Field)>,
    names: Vec<Name>,
    dates: Vec<DateField>,
    related: Vec<Span>,
    variants: Variants,
    /// The fields of an alternative, and its type.
    others: Vec<(Variable, Field)>,
    other_type: Option<ItemType>,
}

impl Builder {
    fn add_date(&mut self, date: Date, literal: Span) -> Field {
        self.dates.push(DateField { date, literal });
        Field::Date(self.dates.len() as u32 - 1)
    }

    fn add(&mut self, text: &str) -> Span {
        // The input is smaller than 4 GiB, and escapes only become shorter.
        let start = self.text.len() as u32;
        self.text.push_str(text);
        Span {
            start,
            length: text.len() as u32,
        }
    }

    /// Reads a reference whose start was just read.
    fn reference(&mut self, reader: &mut Reader) -> Result<Reference> {
        self.text.clear();
        self.fields.clear();
        self.names.clear();
        self.dates.clear();
        self.related.clear();
        self.variants = Variants::default();
        self.others.clear();
        self.other_type = None;
        let offset = reader.offset();
        let mut id = None;
        let mut item_type = None;
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            match (&*key, &value) {
                ("id", Value::String(text)) => id = Some(self.add(text)),
                ("id", Value::Number(text)) => id = Some(self.add(text)),
                ("type", Value::String(text)) => item_type = tidy::item_type(text),
                ("multi", Value::Object) => self.text_variants(reader)?,
                ("seeAlso", Value::Array) => self.see_also(reader)?,
                (key, _) => match variable(key) {
                    Some(variable) => self.field(reader, variable, value)?,
                    None => match (alternative(key), &value) {
                        (Some(OTHER_TYPE), Value::String(text)) => {
                            self.other_type = tidy::item_type(text);
                        }
                        (key, _) => match key.and_then(variable) {
                            Some(variable) => {
                                let count = self.fields.len();
                                self.field(reader, variable, value)?;
                                self.others.extend(self.fields.drain(count..));
                            }
                            None => reader.skip(&value)?,
                        },
                    },
                },
            }
        }
        let id = id.ok_or_else(|| Error::invalid(offset, "a reference has no id"))?;
        // The last of several equal keys counts.
        self.fields.reverse();
        sort_by_key(&mut self.fields, |(variable, _)| *variable);
        self.fields.dedup_by_key(|(variable, _)| *variable);
        self.note(&mut item_type);
        let text = self.text.as_str();
        sort_by_key(&mut self.related, |span| span.of(text));
        self.variants.alternative = self.alternative(id, item_type).map(Box::new);
        let variants = std::mem::take(&mut self.variants);
        let variants = (!variants.is_empty()).then(|| {
            let mut variants = Box::new(variants);
            sort_by_key(&mut variants.texts, |v| v.of);
            sort_by_key(&mut variants.text_languages, |(variable, _)| *variable);
            variants
        });
        Ok(Reference {
            known: Known::new(self.fields.iter().map(|(variable, _)| *variable)),
            text: self.text.as_str().into(),
            id,
            item_type,
            fields: self.fields.iter().map(|(_, field)| *field).collect(),
            names: self.names.as_slice().into(),
            dates: self.dates.as_slice().into(),
            related: self.related.as_slice().into(),
            variants,
        })
    }

    /// Puts an alternative together, if `language` names two languages and the
    /// data has anything about it.
    fn alternative(&mut self, id: Span, item_type: Option<ItemType>) -> Option<Reference> {
        let text = self.text.as_str();
        let find = |wanted| self.fields.iter().find(|(variable, _)| *variable == wanted);
        let Some((_, Field::Text(language))) = find(Variable::Language) else {
            return None;
        };
        let (translation, original) = split_language(language.of(text))?;
        let (lang, _) = (&Lang::parse(translation)?, Lang::parse(original)?);
        // The last of several equal keys counts.
        self.others.reverse();
        for (own, other) in [
            (Variable::AltTitle, Variable::Title),
            (Variable::AltContainerTitle, Variable::ContainerTitle),
            (Variable::AltTranslator, Variable::Translator),
            (Variable::AltIssued, Variable::Issued),
        ] {
            let field = self.fields.iter().find(|(variable, _)| *variable == own);
            self.others.extend(field.map(|(_, field)| (other, *field)));
        }
        // A title is often only there as a version in another language. The
        // exact language comes before other regions and scripts.
        let versions = |is_exact: bool| {
            let fits = move |version: &&Variant<Variable, Span>| {
                let own = Lang::parse(version.language.of(text));
                own.is_some_and(|own| {
                    own == *lang || (!is_exact && own.language() == lang.language())
                })
            };
            let field = |v: &Variant<Variable, Span>| (v.of, Field::Text(v.value));
            self.variants.texts.iter().filter(fits).map(field)
        };
        let versions: Vec<_> = versions(true).chain(versions(false)).collect();
        self.others.extend(versions);
        if self.others.is_empty() {
            return None;
        }
        let language = translation.to_owned();
        let language = Field::Text(self.add(&language));
        self.others.push((Variable::Language, language));
        sort_by_key(&mut self.others, |(variable, _)| *variable);
        self.others.dedup_by_key(|(variable, _)| *variable);
        Some(Reference {
            known: Known::new(self.others.iter().map(|(variable, _)| *variable)),
            text: self.text.as_str().into(),
            id,
            item_type: self.other_type.or(item_type),
            fields: self.others.iter().map(|(_, field)| *field).collect(),
            names: self.names.as_slice().into(),
            dates: self.dates.as_slice().into(),
            related: Box::default(),
            variants: None,
        })
    }

    /// Reads the ids of references that are cited together with this one.
    fn see_also(&mut self, reader: &mut Reader) -> Result<()> {
        while reader.item()? {
            let id = match reader.value()? {
                Value::String(id) => self.add(&id),
                Value::Number(id) => self.add(id),
                other => {
                    reader.skip(&other)?;
                    continue;
                }
            };
            self.related.push(id);
        }
        Ok(())
    }

    fn field(&mut self, reader: &mut Reader, variable: Variable, value: Value) -> Result<()> {
        let is_date = variable.kind() == VariableKind::Date;
        let field = match value {
            Value::String(text) if is_date => self.date_from_text(&text),
            Value::String(text) => {
                // The lines of a note can be fields.
                let text = match variable {
                    Variable::Note => tidy::unescaped(text),
                    _ => tidy::text(text),
                };
                let text = tidy::value(variable, &text);
                (!text.is_empty()).then(|| Field::Text(self.add(text)))
            }
            Value::Number(text) if !is_date => Some(Field::Text(self.add(text))),
            Value::Object if is_date => self.date(reader)?,
            Value::Array if !is_date => self.name_list(reader)?,
            other => {
                reader.skip(&other)?;
                None
            }
        };
        self.fields.extend(field.map(|f| (variable, f)));
        Ok(())
    }

    /// Moves the fields that stand in the note to their variables. The other
    /// fields must be sorted and free of duplicates.
    fn note(&mut self, item_type: &mut Option<ItemType>) {
        let is_note = |(variable, _): &(Variable, Field)| *variable == Variable::Note;
        let Some(at) = self.fields.iter().position(is_note) else {
            return;
        };
        let Some(&(_, Field::Text(span))) = self.fields.get(at) else {
            return;
        };
        let text = span.of(&self.text).to_owned();
        let (known, others) = (self.fields.len(), self.others.len());
        let rest = note::split(&text, |key, text| match key {
            "type" => {
                let new = tidy::item_type(text);
                *item_type = new.or(*item_type);
                new.is_some()
            }
            _ => match (variable(key), alternative(key)) {
                (Some(variable), _) => self.note_field(variable, text, known),
                (None, Some(OTHER_TYPE)) => {
                    let new = tidy::item_type(text);
                    self.other_type = self.other_type.or(new);
                    new.is_some()
                }
                (None, key) => key.and_then(variable).is_some_and(|variable| {
                    std::mem::swap(&mut self.fields, &mut self.others);
                    let is_taken = self.note_field(variable, text, others);
                    std::mem::swap(&mut self.fields, &mut self.others);
                    is_taken
                }),
            },
        });
        let rest = tidy::one_line(rest.unwrap_or_else(|| text.clone()).into());
        if rest == text {
            return;
        }
        self.fields.remove(at);
        if !rest.is_empty() {
            let rest = self.add(&rest);
            self.fields.push((Variable::Note, Field::Text(rest)));
        }
        sort_by_key(&mut self.fields, |(variable, _)| *variable);
    }

    /// Adds a field of a note. Returns false if the variable already has a
    /// value and is not a date. Fields from index `known` on come from the note.
    fn note_field(&mut self, variable: Variable, text: &str, known: usize) -> bool {
        let is_known = |(v, _): &(Variable, Field)| *v == variable;
        let is_date = variable.kind() == VariableKind::Date;
        if !is_date && self.fields.iter().take(known).any(is_known) {
            return false;
        }
        if text.trim_matches(['|', ' ']).is_empty() {
            return true;
        }
        if is_date {
            return self.note_date(variable, text);
        }
        if variable.kind() == VariableKind::Names {
            return self.note_name(variable, text, known);
        }
        if self.fields.iter().any(is_known) {
            return false;
        }
        let field = Field::Text(self.add(tidy::value(variable, text)));
        self.fields.push((variable, field));
        true
    }

    /// Adds a date of a note. It replaces the date that the variable has, so
    /// that users can correct what their program stores.
    fn note_date(&mut self, variable: Variable, text: &str) -> bool {
        if let Some(date) = self.date_from_text(text) {
            match self.fields.iter_mut().find(|(v, _)| *v == variable) {
                Some((_, field)) => *field = date,
                None => self.fields.push((variable, date)),
            }
        }
        true
    }

    /// Adds one name of a note, either as `Family || Given` or as a whole.
    /// Several names of a variable stand on lines that follow each other.
    fn note_name(&mut self, variable: Variable, text: &str, known: usize) -> bool {
        let first = self.names.len() as u32;
        let of_note = self.fields.iter().skip(known);
        let continues = of_note.last().is_some_and(|(v, _)| *v == variable);
        if !continues && self.fields.iter().any(|(v, _)| *v == variable) {
            return false;
        }
        match self.fields.last_mut() {
            Some((_, Field::Names { count, .. })) if continues => *count += 1,
            _ => self
                .fields
                .push((variable, Field::Names { first, count: 1 })),
        }
        let mut name = Name::default();
        match text.split_once("||") {
            Some((family, given)) => {
                name.family = self.add(family.trim());
                name.given = self.add(given.trim());
            }
            None => name.literal = self.add(text),
        }
        self.names.push(name);
        true
    }

    fn date_from_text(&mut self, text: &str) -> Option<Field> {
        match Date::from_text(text) {
            Some(date) => Some(self.add_date(date, Span::default())),
            None if text.trim().is_empty() => None,
            None => {
                let literal = self.add(&tidy::unescaped(text.into()));
                Some(self.add_date(Date::default(), literal))
            }
        }
    }

    /// Reads a date whose start was just read.
    fn date(&mut self, reader: &mut Reader) -> Result<Option<Field>> {
        let mut date = Date::default();
        let mut literal = Span::default();
        let mut season = None;
        let mut season_name = Span::default();
        let mut raw = None;
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            match (&*key, value) {
                ("date-parts", Value::Array) => date.read_parts(reader)?,
                ("season", value @ (Value::Number(_) | Value::String(_))) => {
                    season = integer(&value);
                    season_name = match value {
                        Value::String(text) if season.is_none() => self.add(text.trim()),
                        _ => Span::default(),
                    };
                }
                ("circa", value) => date.uncertain = truth(reader, &value)?,
                ("literal", Value::String(text)) => literal = self.add(&tidy::unescaped(text)),
                ("raw", Value::String(text)) => raw = Some(text),
                (_, value) => reader.skip(&value)?,
            }
        }
        if let (0, Some(season @ 1..=4)) = (date.start.month, season) {
            date.start.season = season as u8;
        }
        let DatePoint {
            year,
            month,
            season,
            ..
        } = date.start;
        if year != 0 && month == 0 && season == 0 && !season_name.is_empty() {
            date.start.season = DatePoint::NAMED_SEASON;
            literal = season_name;
        }
        if date.start.is_empty() && literal.is_empty() {
            return Ok(raw.and_then(|raw| self.date_from_text(&raw)));
        }
        Ok(Some(self.add_date(date, literal)))
    }

    /// Reads a list of names whose start was just read.
    fn name_list(&mut self, reader: &mut Reader) -> Result<Option<Field>> {
        let first = self.names.len() as u32;
        while reader.item()? {
            let value = reader.value()?;
            if value == Value::Object {
                let name = self.name(reader)?;
                self.names.extend(name);
            } else {
                reader.skip(&value)?;
            }
        }
        let count = self.names.len() as u32 - first;
        Ok((count > 0).then_some(Field::Names { first, count }))
    }

    /// Reads a name whose start was just read. Empty names count as missing.
    fn name(&mut self, reader: &mut Reader) -> Result<Option<Name>> {
        let known = (
            self.variants.names.len(),
            self.variants.name_languages.len(),
        );
        let mut name = Name::default();
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            if key == "multi" && value == Value::Object {
                self.name_variants(reader)?;
            } else {
                self.name_part(reader, &mut name, &key, value)?;
            }
        }
        if name.is_empty() {
            self.variants.names.truncate(known.0);
            self.variants.name_languages.truncate(known.1);
            return Ok(None);
        }
        Ok(Some(name))
    }

    fn name_part(
        &mut self,
        reader: &mut Reader,
        name: &mut Name,
        key: &str,
        value: Value,
    ) -> Result<()> {
        let part = match key {
            "family" => &mut name.family,
            "given" => &mut name.given,
            "dropping-particle" => &mut name.dropping_particle,
            "non-dropping-particle" => &mut name.non_dropping_particle,
            "suffix" => &mut name.suffix,
            // Crossref calls it "name".
            "literal" | "name" => &mut name.literal,
            _ => {
                let on = truth(reader, &value)?;
                match key {
                    "isInstitution" => name.is_institution = on,
                    "comma-suffix" => name.comma_suffix = on,
                    "static-ordering" => name.static_ordering = on,
                    "parse-names" => name.parse_names = Some(on),
                    _ => {}
                }
                return Ok(());
            }
        };
        match value {
            Value::String(text) => *part = self.add(&tidy::text(text)),
            other => reader.skip(&other)?,
        }
        Ok(())
    }

    /// Reads the `multi` entry of a reference, whose start was just read:
    /// `{"_keys": {"title": {"en": "…"}}, "main": {"title": "ja"}}`.
    fn text_variants(&mut self, reader: &mut Reader) -> Result<()> {
        while let Some(key) = reader.key()? {
            let is_main = key == "main";
            let value = reader.value()?;
            if value != Value::Object || !(is_main || key == "_keys") {
                reader.skip(&value)?;
                continue;
            }
            while let Some(key) = reader.key()? {
                match (variable(&key), reader.value()?) {
                    (Some(variable), Value::String(language)) if is_main => {
                        let language = self.add(&language);
                        self.variants.text_languages.push((variable, language));
                    }
                    (Some(variable), Value::Object) if !is_main => {
                        self.texts_of(reader, variable)?
                    }
                    (_, other) => reader.skip(&other)?,
                }
            }
        }
        Ok(())
    }

    /// Reads the variants of one field: `{"en": "…", "ja-Latn": "…"}`.
    fn texts_of(&mut self, reader: &mut Reader, of: Variable) -> Result<()> {
        while let Some(language) = reader.key()? {
            match reader.value()? {
                Value::String(text) if !text.is_empty() => {
                    let language = self.add(&language);
                    let value = self.add(&tidy::text(text));
                    self.variants.texts.push(Variant {
                        of,
                        language,
                        value,
                    });
                }
                other => reader.skip(&other)?,
            }
        }
        Ok(())
    }

    /// Reads the `multi` entry of the name that is stored next:
    /// `{"_key": {"en": {"family": "…"}}, "main": "ja"}`.
    fn name_variants(&mut self, reader: &mut Reader) -> Result<()> {
        let of = self.names.len() as u32;
        while let Some(key) = reader.key()? {
            match (&*key, reader.value()?) {
                ("main", Value::String(language)) => {
                    let language = self.add(&language);
                    self.variants.name_languages.push((of, language));
                }
                ("_key", Value::Object) => {
                    while let Some(language) = reader.key()? {
                        let value = reader.value()?;
                        if value != Value::Object {
                            reader.skip(&value)?;
                            continue;
                        }
                        let language = self.add(&language);
                        let mut value = Name::default();
                        // A variant has no variants, so this does not recurse.
                        while let Some(key) = reader.key()? {
                            let part = reader.value()?;
                            self.name_part(reader, &mut value, &key, part)?;
                        }
                        if !value.is_empty() {
                            self.variants.names.push(Variant {
                                of,
                                language,
                                value,
                            });
                        }
                    }
                }
                (_, other) => reader.skip(&other)?,
            }
        }
        Ok(())
    }
}

/// Reads a switch. The schema allows strings and numbers as well.
fn truth(reader: &mut Reader, value: &Value) -> Result<bool> {
    reader.skip(value)?;
    Ok(match value {
        Value::Bool(value) => *value,
        Value::Number(text) => text.bytes().any(|b| (b'1'..=b'9').contains(&b)),
        Value::String(text) => !matches!(text.trim(), "" | "0" | "false"),
        _ => false,
    })
}

#[cfg(test)]
mod tests;
