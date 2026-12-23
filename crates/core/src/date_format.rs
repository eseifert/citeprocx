//! The `cs:date-part` element, which styles and locales share.

use crate::error::{Error, Result};
use crate::format::{Format, word};
use crate::strings::{Interner, Sym};
use crate::vocab::words;
use crate::xml::{Attribute, Reader};

words! {
DatePartName {
    Day = "day",
    Month = "month",
    Year = "year",
}
}

words! {
DatePartForm {
    Numeric = "numeric",
    NumericLeadingZeros = "numeric-leading-zeros",
    Ordinal = "ordinal",
    Long = "long",
    Short = "short",
    /// CSL-M: the year of a Japanese era.
    Imperial = "imperial",
}
}

words! {
DateForm {
    Text = "text",
    Numeric = "numeric",
    /// CSL-M: numeric with the year of a Japanese era.
    Imperial = "imperial",
}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatePart {
    pub name: DatePartName,
    /// `None` is the default form of the part, or that of the locale.
    pub form: Option<DatePartForm>,
    pub format: Format,
    pub prefix: Sym,
    pub suffix: Sym,
    /// `None` stands for an en dash.
    pub range_delimiter: Option<Sym>,
}

impl DatePart {
    /// Reads the element whose start tag was just returned, including its end.
    pub fn read<'a>(reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<Self> {
        let offset = reader.offset();
        let mut name = None;
        let mut part = DatePart {
            name: DatePartName::Day,
            form: None,
            format: Format::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
            range_delimiter: None,
        };
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "name" => name = Some(word(a, DatePartName::parse)?),
                "form" => part.form = Some(word(a, DatePartForm::parse)?),
                "prefix" => part.prefix = add(a, strings),
                "suffix" => part.suffix = add(a, strings),
                "range-delimiter" => part.range_delimiter = Some(add(a, strings)),
                _ => _ = part.format.read(a)?,
            }
        }
        reader.recycle(attributes);
        part.name = name.ok_or_else(|| Error::invalid(offset, "a date-part has no name"))?;
        reader.skip()?;
        Ok(part)
    }
}

/// Stores the value of an attribute without copying it first.
pub fn add<'a>(a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Sym {
    strings.add(std::mem::take(&mut a.value))
}
