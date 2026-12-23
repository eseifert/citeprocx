//! Elements and attributes that only CSL-M has.

use crate::date_format::add;
use crate::error::{Error, Result};
use crate::format::{count, flag, word};
use crate::locale::Gender;
use crate::names::{Affixed, And, DelimiterPrecedes};
use crate::options::PageRangeFormat;
use crate::strings::{Interner, Sym};
use crate::vocab::{ItemTypes, TermForm, words};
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

words! {
/// A property of the output of a group. "Comma-safe" means that a comma may
/// follow it, "empty label" that a label in it has no text.
GroupTest {
    CommaSafe = "comma-safe",
    CommaSafeNumbersOnly = "comma-safe-numbers-only",
    EmptyLabel = "empty-label",
    EmptyLabelNoDecor = "empty-label-no-decor",
}
}

words! {
/// What happens to articles at the start of a title.
NoiseWords {
    Drop = "drop",
    Demote = "demote",
}
}

words! {
RequireComma {
    Never = "never",
    Always = "always",
    AfterNumber = "after-number",
}
}

/// An attribute that few elements have. They stand in a list of their own, so
/// that nodes stay small and plain styles pay nothing for them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    // On cs:group. The lists of variables are separated by spaces.
    NoRepeat(Sym),
    ParallelFirst(Sym),
    ParallelLast(Sym),
    ParallelLastToFirst(Sym),
    ParallelDelimiterOverride(Sym),
    ParallelDelimiterOverrideOnSuppress(Sym),
    LayoutDelimiterOverride(Sym),
    SubgroupDelimiter(Sym),
    SubgroupDelimiterPrecedesLast(DelimiterPrecedes),
    /// The word in front of the last subgroup.
    SubgroupAnd(And),
    Reject(GroupTest),
    Require(GroupTest),
    // On other elements.
    LabelForm(TermForm),
    LabelCapitalizeIfFirst,
    /// Replaces the gender of the noun that a number belongs to.
    Gender(Gender),
    CapitalizeIfFirst,
    /// Take the term from the default locale of the style.
    DefaultLocale,
    /// Leave out so many characters at the start or, if negative, keep only so
    /// many at the end.
    Substring(i16),
    LeadingNoiseWords(NoiseWords),
    RequireMatch,
}

impl Extra {
    /// Whether it compares a cite with the one next to it.
    pub fn is_about_near(&self) -> bool {
        matches!(
            self,
            Self::NoRepeat(_)
                | Self::ParallelFirst(_)
                | Self::ParallelLast(_)
                | Self::ParallelLastToFirst(_)
                | Self::ParallelDelimiterOverride(_)
                | Self::ParallelDelimiterOverrideOnSuppress(_)
        )
    }

    /// Reads one attribute of a rendering element. `None` stands for other
    /// attributes and for those that are switched off.
    pub fn read<'a>(a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Result<Option<Self>> {
        let switch = |a: &Attribute, extra: Self| flag(a).map(|on| on.then_some(extra));
        Ok(Some(match a.name {
            "no-repeat" => Self::NoRepeat(add(a, strings)),
            "parallel-first" => Self::ParallelFirst(add(a, strings)),
            "parallel-last" => Self::ParallelLast(add(a, strings)),
            "parallel-last-to-first" => Self::ParallelLastToFirst(add(a, strings)),
            "parallel-delimiter-override" => Self::ParallelDelimiterOverride(add(a, strings)),
            "parallel-delimiter-override-on-suppress" => {
                Self::ParallelDelimiterOverrideOnSuppress(add(a, strings))
            }
            "layout-delimiter-override" => Self::LayoutDelimiterOverride(add(a, strings)),
            "subgroup-delimiter" => Self::SubgroupDelimiter(add(a, strings)),
            "subgroup-delimiter-precedes-last" => {
                Self::SubgroupDelimiterPrecedesLast(word(a, DelimiterPrecedes::parse)?)
            }
            "reject" => Self::Reject(word(a, GroupTest::parse)?),
            "require" => Self::Require(word(a, GroupTest::parse)?),
            "label-form" => Self::LabelForm(word(a, TermForm::parse)?),
            "gender" => Self::Gender(word(a, Gender::parse)?),
            "label-capitalize-if-first" => return switch(a, Self::LabelCapitalizeIfFirst),
            "capitalize-if-first" => return switch(a, Self::CapitalizeIfFirst),
            "default-locale" => return switch(a, Self::DefaultLocale),
            "substring" => Self::Substring(word(a, |value| value.parse().ok())?),
            "leading-noise-words" => Self::LeadingNoiseWords(word(a, NoiseWords::parse)?),
            "require-match" => return switch(a, Self::RequireMatch),
            _ => return Ok(None),
        }))
    }
}

/// Options that stand on `cs:style` and `cs:bibliography`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub year_range_format: Option<PageRangeFormat>,
    pub require_comma_on_symbol: Option<RequireComma>,
    /// Types of references whose containers are followed through the document.
    pub track_containers: ItemTypes,
    /// Jurisdictions, separated by spaces.
    pub disable_duplicate_year_suppression: Sym,
    /// Types that do not appear in the bibliography.
    pub exclude_types: ItemTypes,
    /// References with one of these variables do not appear there either. The
    /// list is separated by spaces.
    pub exclude_with_fields: Sym,
    /// Types whose references in one container share an entry.
    pub consolidate_containers: ItemTypes,
}

impl Options {
    pub fn read<'a>(&mut self, a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Result<()> {
        match a.name {
            "year-range-format" => self.year_range_format = Some(word(a, PageRangeFormat::parse)?),
            "require-comma-on-symbol" => {
                self.require_comma_on_symbol = Some(word(a, RequireComma::parse)?)
            }
            "track-containers" => self.track_containers = ItemTypes::parse(&a.value),
            "disable-duplicate-year-suppression" => {
                self.disable_duplicate_year_suppression = add(a, strings)
            }
            "exclude-types" => self.exclude_types = ItemTypes::parse(&a.value),
            "exclude-with-fields" => self.exclude_with_fields = add(a, strings),
            "consolidate-containers" => self.consolidate_containers = ItemTypes::parse(&a.value),
            _ => {}
        }
        Ok(())
    }
}

/// `cs:institution`: how names of institutions and their subunits look.
#[derive(Clone, Copy, Debug)]
pub struct Institution {
    pub parts: InstitutionParts,
    /// `form="short"`: use the short form of the whole name if there is one.
    pub is_short: bool,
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
    /// Number of subunits at the start that `use_last` leaves out.
    pub stop_first: usize,
    pub delimiter_precedes_last: Option<DelimiterPrecedes>,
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
            is_short: false,
            delimiter: None,
            part_separator: None,
            and: None,
            reverse_order: false,
            use_first: None,
            substitute_use_first: None,
            use_last: None,
            stop_first: 0,
            delimiter_precedes_last: None,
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

    /// How many subunits to show from the start and from the end.
    pub fn shown(&self, has_person: bool) -> Option<(usize, usize)> {
        let substitute = self.substitute_use_first.filter(|_| !has_person);
        let count = |option: Option<u16>| option.map_or(0, usize::from);
        let shown = (count(self.use_first.or(substitute)), count(self.use_last));
        Some(shown).filter(|&shown| shown != (0, 0))
    }

    fn read_attribute<'a>(
        &mut self,
        a: &mut Attribute<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<()> {
        match a.name {
            "form" => self.is_short = &*a.value == "short",
            "institution-parts" => self.parts = word(a, InstitutionParts::parse)?,
            "delimiter" => self.delimiter = Some(add(a, strings)),
            "part-separator" => self.part_separator = Some(add(a, strings)),
            "and" => self.and = Some(word(a, And::parse)?),
            "reverse-order" => self.reverse_order = flag(a)?,
            "use-first" => self.use_first = Some(count(a)?),
            "substitute-use-first" => self.substitute_use_first = Some(count(a)?),
            "use-last" => self.use_last = Some(count(a)?),
            "stop-first" => self.stop_first = usize::from(count(a)?),
            "delimiter-precedes-last" => {
                self.delimiter_precedes_last = Some(word(a, DelimiterPrecedes::parse)?);
            }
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
