//! Options of the whole style, of citations and of the bibliography.

use crate::date_format::add;
use crate::error::Result;
use crate::format::{count, flag, word};
use crate::strings::{Interner, Sym};
use crate::vocab::{Variable, words};
use crate::xml::Attribute;

words! {
/// What happens to particles such as "van" when the family name comes first.
DemoteParticle {
    Never = "never",
    SortOnly = "sort-only",
    DisplayAndSort = "display-and-sort",
}
}

words! {
PageRangeFormat {
    Expanded = "expanded",
    Minimal = "minimal",
    MinimalTwo = "minimal-two",
    Chicago = "chicago",
    Chicago15 = "chicago-15",
    Chicago16 = "chicago-16",
}
}

words! {
Collapse {
    CitationNumber = "citation-number",
    Year = "year",
    YearSuffix = "year-suffix",
    YearSuffixRanged = "year-suffix-ranged",
}
}

impl Collapse {
    /// Cites with the same names show them only once.
    pub fn is_by_year(self) -> bool {
        self != Collapse::CitationNumber
    }
}

words! {
GivennameRule {
    AllNames = "all-names",
    AllNamesWithInitials = "all-names-with-initials",
    PrimaryName = "primary-name",
    PrimaryNameWithInitials = "primary-name-with-initials",
    ByCite = "by-cite",
}
}

/// Where the first field of a bibliography entry stands, such as its number, if
/// the rest is aligned next to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SecondFieldAlign {
    /// The first field starts at the margin of the text.
    Flush,
    /// The first field stands in the margin, and the rest starts at the margin
    /// of the text.
    Margin,
}

impl SecondFieldAlign {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "flush" => Some(SecondFieldAlign::Flush),
            "margin" => Some(SecondFieldAlign::Margin),
            _ => None,
        }
    }
}

words! {
SubstituteRule {
    CompleteAll = "complete-all",
    CompleteEach = "complete-each",
    PartialEach = "partial-each",
    PartialFirst = "partial-first",
}
}

/// Options on `cs:style`.
#[derive(Clone, Copy, Debug)]
pub struct StyleOptions {
    pub demote_non_dropping_particle: DemoteParticle,
    pub initialize_with_hyphen: bool,
    pub page_range_format: Option<PageRangeFormat>,
}

impl Default for StyleOptions {
    fn default() -> Self {
        StyleOptions {
            demote_non_dropping_particle: DemoteParticle::DisplayAndSort,
            initialize_with_hyphen: true,
            page_range_format: None,
        }
    }
}

impl StyleOptions {
    /// Reads one attribute. Others are ignored, as newer versions of CSL may
    /// add some.
    pub fn read(&mut self, a: &Attribute) -> Result<()> {
        match a.name {
            "demote-non-dropping-particle" => {
                self.demote_non_dropping_particle = word(a, DemoteParticle::parse)?
            }
            "initialize-with-hyphen" => self.initialize_with_hyphen = flag(a)?,
            "page-range-format" => self.page_range_format = Some(word(a, PageRangeFormat::parse)?),
            _ => {}
        }
        Ok(())
    }
}

/// Options on `cs:citation`.
#[derive(Clone, Copy, Debug)]
pub struct CitationOptions {
    /// Setting it also turns on the grouping of cites.
    pub cite_group_delimiter: Option<Sym>,
    pub collapse: Option<Collapse>,
    pub year_suffix_delimiter: Option<Sym>,
    pub after_collapse_delimiter: Option<Sym>,
    pub disambiguate_add_names: bool,
    pub disambiguate_add_givenname: bool,
    pub disambiguate_add_year_suffix: bool,
    pub givenname_rule: GivennameRule,
    pub near_note_distance: u16,
}

impl Default for CitationOptions {
    fn default() -> Self {
        CitationOptions {
            cite_group_delimiter: None,
            collapse: None,
            year_suffix_delimiter: None,
            after_collapse_delimiter: None,
            disambiguate_add_names: false,
            disambiguate_add_givenname: false,
            disambiguate_add_year_suffix: false,
            givenname_rule: GivennameRule::ByCite,
            near_note_distance: 5,
        }
    }
}

impl CitationOptions {
    /// Whether names that look the same are told apart in the whole document,
    /// and not only in ambiguous cites.
    pub fn expands_all_names(&self) -> bool {
        self.disambiguate_add_givenname && self.givenname_rule != GivennameRule::ByCite
    }

    pub fn read<'a>(&mut self, a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Result<()> {
        match a.name {
            "cite-group-delimiter" => self.cite_group_delimiter = Some(add(a, strings)),
            "collapse" => self.collapse = Some(word(a, Collapse::parse)?),
            "year-suffix-delimiter" => self.year_suffix_delimiter = Some(add(a, strings)),
            "after-collapse-delimiter" => self.after_collapse_delimiter = Some(add(a, strings)),
            "disambiguate-add-names" => self.disambiguate_add_names = flag(a)?,
            "disambiguate-add-givenname" => self.disambiguate_add_givenname = flag(a)?,
            "disambiguate-add-year-suffix" => self.disambiguate_add_year_suffix = flag(a)?,
            "givenname-disambiguation-rule" => self.givenname_rule = word(a, GivennameRule::parse)?,
            "near-note-distance" => self.near_note_distance = count(a)?,
            _ => {}
        }
        Ok(())
    }
}

/// Options on `cs:bibliography`.
#[derive(Clone, Copy, Debug)]
pub struct BibliographyOptions {
    pub hanging_indent: bool,
    pub entry_spacing: u16,
    pub line_spacing: u16,
    pub second_field_align: Option<SecondFieldAlign>,
    pub subsequent_author_substitute: Option<Sym>,
    pub substitute_rule: SubstituteRule,
}

impl Default for BibliographyOptions {
    fn default() -> Self {
        BibliographyOptions {
            hanging_indent: false,
            entry_spacing: 1,
            line_spacing: 1,
            second_field_align: None,
            subsequent_author_substitute: None,
            substitute_rule: SubstituteRule::CompleteAll,
        }
    }
}

impl BibliographyOptions {
    pub fn read<'a>(&mut self, a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Result<()> {
        match a.name {
            "hanging-indent" => self.hanging_indent = flag(a)?,
            "entry-spacing" => self.entry_spacing = count(a)?,
            "line-spacing" => self.line_spacing = count(a)?,
            "second-field-align" => {
                self.second_field_align = Some(word(a, SecondFieldAlign::parse)?)
            }
            "subsequent-author-substitute" => {
                self.subsequent_author_substitute = Some(add(a, strings))
            }
            "subsequent-author-substitute-rule" => {
                self.substitute_rule = word(a, SubstituteRule::parse)?
            }
            _ => {}
        }
        Ok(())
    }
}

/// `cs:key`.
#[derive(Clone, Copy, Debug)]
pub struct SortKey {
    pub by: SortBy,
    pub descending: bool,
    pub names_min: Option<u16>,
    pub names_use_first: Option<u16>,
    pub names_use_last: Option<bool>,
}

impl SortKey {
    pub fn new(by: SortBy) -> Self {
        SortKey {
            by,
            descending: false,
            names_min: None,
            names_use_first: None,
            names_use_last: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SortBy {
    Variable(Variable),
    /// Index of a macro.
    Macro(u32),
    /// The first names of the layout, or what stands in for them.
    Names,
    /// A variable that this version does not know. All references are equal.
    Unknown,
}
