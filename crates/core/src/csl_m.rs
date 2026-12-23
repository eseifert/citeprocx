//! Elements and attributes that only CSL-M has.

use crate::date_format::add;
use crate::error::{Error, Result};
use crate::format::{count, flag, word};
use crate::names::{Affixed, And};
use crate::strings::{Interner, Sym};
use crate::vocab::words;
use crate::xml::{Attribute, Event, Reader};

words! {
/// Which forms of an institution name are shown.
InstitutionParts {
    Long = "long",
    Short = "short",
    LongShort = "long-short",
    ShortLong = "short-long",
}
}

/// `cs:institution`: how names of institutions and their subunits look.
#[derive(Clone, Copy, Debug)]
pub struct Institution {
    pub parts: InstitutionParts,
    pub delimiter: Option<Sym>,
    pub part_separator: Option<Sym>,
    pub and: Option<And>,
    pub reverse_order: bool,
    /// Number of subunits to show from the start.
    pub use_first: Option<u16>,
    /// Like `use_first`, but only without a personal name.
    pub substitute_use_first: Option<u16>,
    /// Number of subunits to show from the end.
    pub use_last: Option<u16>,
    /// Number of subunits to leave out at the start and at the end.
    pub stop_first: Option<u16>,
    pub stop_last: Option<u16>,
    pub suppress_min: Option<u16>,
    pub suppress_max: Option<u16>,
    pub long: Affixed,
    pub short: Affixed,
    /// Use the look of `long` only if there is a short form as well.
    pub long_if_short: bool,
}

impl Institution {
    /// Reads the element whose start tag was just returned, including its end.
    pub fn read<'a>(reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<Self> {
        let mut institution = Institution {
            parts: InstitutionParts::Long,
            delimiter: None,
            part_separator: None,
            and: None,
            reverse_order: false,
            use_first: None,
            substitute_use_first: None,
            use_last: None,
            stop_first: None,
            stop_last: None,
            suppress_min: None,
            suppress_max: None,
            long: Affixed::default(),
            short: Affixed::default(),
            long_if_short: false,
        };
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            institution.read_attribute(a, strings)?;
        }
        reader.recycle(attributes);
        loop {
            match reader.next()? {
                Event::Start("institution-part") => institution.read_part(reader, strings)?,
                Event::Start(name) => return Err(reader.unexpected(name)),
                Event::Text(_) => return Err(Error::invalid(reader.offset(), "unexpected text")),
                Event::End | Event::Eof => return Ok(institution),
            }
        }
    }

    fn read_attribute<'a>(
        &mut self,
        a: &mut Attribute<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<()> {
        match a.name {
            "institution-parts" => self.parts = word(a, InstitutionParts::parse)?,
            "delimiter" => self.delimiter = Some(add(a, strings)),
            "part-separator" => self.part_separator = Some(add(a, strings)),
            "and" => self.and = Some(word(a, And::parse)?),
            "reverse-order" => self.reverse_order = flag(a)?,
            "use-first" => self.use_first = Some(count(a)?),
            "substitute-use-first" => self.substitute_use_first = Some(count(a)?),
            "use-last" => self.use_last = Some(count(a)?),
            "stop-first" => self.stop_first = Some(count(a)?),
            "stop-last" => self.stop_last = Some(count(a)?),
            "suppress-min" => self.suppress_min = Some(count(a)?),
            "suppress-max" => self.suppress_max = Some(count(a)?),
            _ => {}
        }
        Ok(())
    }

    fn read_part<'a>(&mut self, reader: &mut Reader<'a>, strings: &mut Interner<'a>) -> Result<()> {
        let offset = reader.offset();
        let mut is_long = None;
        let mut look = Affixed::default();
        let mut attributes = reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "name" => {
                    is_long = Some(word(a, |name| match name {
                        "long" => Some(true),
                        "short" => Some(false),
                        _ => None,
                    })?);
                }
                "if-short" => self.long_if_short = flag(a)?,
                _ => _ = look.read(a, strings)?,
            }
        }
        reader.recycle(attributes);
        match is_long {
            Some(true) => self.long = look,
            Some(false) => self.short = look,
            None => return Err(Error::invalid(offset, "an institution-part has no name")),
        }
        reader.skip()
    }
}
