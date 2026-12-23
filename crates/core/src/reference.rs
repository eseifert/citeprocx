//! References as they come in CSL-JSON.

use crate::date::{Date, integer};
use crate::error::{Error, Limits, Result};
use crate::json::{Reader, Value};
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
}

/// The data of one source. All of its text stands in a single string.
#[derive(Debug)]
pub struct Reference {
    text: Box<str>,
    id: Span,
    /// `None` for types that this version does not know.
    pub(crate) item_type: Option<ItemType>,
    /// Sorted by variable, without duplicates.
    fields: Box<[(Variable, Field)]>,
    names: Box<[Name]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Text(Span),
    /// Index of the first name and their number.
    Names {
        first: u32,
        count: u32,
    },
    Date {
        date: Date,
        literal: Span,
    },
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

    pub fn id(&self) -> &str {
        self.get(self.id)
    }

    pub(crate) fn get(&self, span: Span) -> &str {
        let start = span.start as usize;
        self.text
            .get(start..start + span.length as usize)
            .unwrap_or_default()
    }

    /// Finds a variable. Some have two names, of which the data may use either.
    pub(crate) fn field(&self, variable: Variable) -> Option<&Field> {
        let find = |variable| {
            let i = self
                .fields
                .binary_search_by_key(&variable, |(v, _)| *v)
                .ok()?;
            self.fields.get(i).map(|(_, field)| field)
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

/// Collects the parts of a reference. Its memory is used again for the next
/// one, so every reference is stored in memory of exactly the right size.
#[derive(Default)]
struct Builder {
    text: String,
    fields: Vec<(Variable, Field)>,
    names: Vec<Name>,
}

impl Builder {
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
        let offset = reader.offset();
        let mut id = None;
        let mut item_type = None;
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            match (&*key, &value) {
                ("id", Value::String(text)) => id = Some(self.add(text)),
                ("id", Value::Number(text)) => id = Some(self.add(text)),
                ("type", Value::String(text)) => item_type = ItemType::parse(text),
                (key, _) => match variable(key) {
                    Some(variable) => self.field(reader, variable, value)?,
                    None => reader.skip(&value)?,
                },
            }
        }
        let id = id.ok_or_else(|| Error::invalid(offset, "a reference has no id"))?;
        // The last of several equal keys counts.
        self.fields.reverse();
        self.fields.sort_by_key(|(variable, _)| *variable);
        self.fields.dedup_by_key(|(variable, _)| *variable);
        Ok(Reference {
            text: self.text.as_str().into(),
            id,
            item_type,
            fields: self.fields.as_slice().into(),
            names: self.names.as_slice().into(),
        })
    }

    fn field(&mut self, reader: &mut Reader, variable: Variable, value: Value) -> Result<()> {
        let is_date = variable.kind() == VariableKind::Date;
        let field = match value {
            Value::String(text) if is_date => self.date_from_text(&text),
            Value::String(text) => (!text.is_empty()).then(|| Field::Text(self.add(&text))),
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

    fn date_from_text(&mut self, text: &str) -> Option<Field> {
        match Date::parse(text) {
            Some(date) => Some(Field::Date {
                date,
                literal: Span::default(),
            }),
            None if text.trim().is_empty() => None,
            None => Some(Field::Date {
                date: Date::default(),
                literal: self.add(text),
            }),
        }
    }

    /// Reads a date whose start was just read.
    fn date(&mut self, reader: &mut Reader) -> Result<Option<Field>> {
        let mut date = Date::default();
        let mut literal = Span::default();
        let mut season = None;
        let mut raw = None;
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            match (&*key, value) {
                ("date-parts", Value::Array) => date.read_parts(reader)?,
                ("season", value @ (Value::Number(_) | Value::String(_))) => {
                    season = integer(&value)
                }
                ("circa", value) => date.uncertain = truth(reader, &value)?,
                ("literal", Value::String(text)) => literal = self.add(&text),
                ("raw", Value::String(text)) => raw = Some(text),
                (_, value) => reader.skip(&value)?,
            }
        }
        if let (0, Some(season @ 1..=4)) = (date.start.month, season) {
            date.start.season = season as u8;
        }
        if date.start.is_empty() && literal.is_empty() {
            return Ok(raw.and_then(|raw| self.date_from_text(&raw)));
        }
        Ok(Some(Field::Date { date, literal }))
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
        let mut name = Name::default();
        while let Some(key) = reader.key()? {
            let value = reader.value()?;
            let part = match &*key {
                "family" => &mut name.family,
                "given" => &mut name.given,
                "dropping-particle" => &mut name.dropping_particle,
                "non-dropping-particle" => &mut name.non_dropping_particle,
                "suffix" => &mut name.suffix,
                "literal" => &mut name.literal,
                "isInstitution" => {
                    name.is_institution = truth(reader, &value)?;
                    continue;
                }
                "comma-suffix" => {
                    name.comma_suffix = truth(reader, &value)?;
                    continue;
                }
                "static-ordering" => {
                    name.static_ordering = truth(reader, &value)?;
                    continue;
                }
                "parse-names" => {
                    name.parse_names = Some(truth(reader, &value)?);
                    continue;
                }
                _ => {
                    reader.skip(&value)?;
                    continue;
                }
            };
            match value {
                Value::String(text) => *part = self.add(&text),
                other => reader.skip(&other)?,
            }
        }
        let parts = [name.family, name.given, name.literal];
        Ok(parts.iter().any(|p| !p.is_empty()).then_some(name))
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
