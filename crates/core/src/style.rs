//! The compiled form of a style.
//!
//! All rendering elements of a style stand in one array in document order.
//! Every element knows where it ends, so the children of an element are the
//! elements between it and its end. This needs no pointers and no allocation
//! per element, and rendering can walk it without recursion.

use std::iter;
use std::ops::Range;

use crate::condition::{Condition, Test};
use crate::csl_m::{self, Extra, Institution};
use crate::date_format::{Date, DatePart};
use crate::error::{Error, Limits, Result};
use crate::format::Format;
use crate::lang::{Lang, Languages};
use crate::locale::Locale;
use crate::modules::Module;
use crate::multilingual::Tags;
use crate::names::{NameOptions, Names};
use crate::options::{
    BibliographyOptions, CitationOptions, Collapse, SecondFieldAlign, SortKey, StyleOptions,
};
use crate::strings::{Strings, Sym};
use crate::vocab::{Term, TermForm, Variable, words};

/// The content of a style file.
#[derive(Clone, Debug)]
pub enum StyleFile {
    /// Boxed, because it is much larger than the other variant.
    Independent(Box<Style>),
    /// It only names the style to use instead.
    Dependent(DependentStyle),
}

impl StyleFile {
    /// Reads and checks a style file.
    pub fn parse(xml: &[u8], limits: &Limits) -> Result<Self> {
        crate::compile::compile(xml, limits)
    }
}

/// A style that only names another one, usually for a single journal.
#[derive(Clone, Debug)]
pub struct DependentStyle {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) parent: String,
    pub(crate) default_locale: Option<Lang>,
}

impl DependentStyle {
    /// The identifier, usually a URL.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The name for a list of styles.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The identifier of the style to use, usually a URL.
    pub fn parent(&self) -> &str {
        &self.parent
    }

    /// The language to use instead of that of the parent.
    pub fn default_locale(&self) -> Option<&str> {
        self.default_locale.as_ref().map(Lang::as_str)
    }
}

words! {
/// Where the citations of a style stand.
StyleClass {
    InText = "in-text",
    Note = "note",
}
}

/// A compiled style. It never changes, so one can serve many documents and
/// threads at the same time.
#[derive(Clone, Debug)]
pub struct Style {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) default_locale: Option<Lang>,
    /// The versions of fields that the style wants.
    pub(crate) tags: Tags,
    pub(crate) class: StyleClass,
    /// The style follows the rules of CSL-M instead of plain CSL.
    pub(crate) csl_m: bool,
    /// CSL-M: the style only holds macros for one jurisdiction. The value
    /// lists the types of references that they are for.
    pub(crate) law_module: Option<Sym>,
    pub(crate) options: StyleOptions,
    pub(crate) name_options: NameOptions,
    pub(crate) strings: Strings,
    pub(crate) nodes: Vec<Node>,
    /// Those of the style itself, and those of its modules behind them.
    pub(crate) macros: Vec<Macro>,
    pub(crate) own_macros: u32,
    /// CSL-M: sorted by name.
    pub(crate) modules: Vec<Module>,
    pub(crate) tests: Vec<Test>,
    pub(crate) dates: Vec<Date>,
    pub(crate) date_parts: Vec<DatePart>,
    pub(crate) names: Vec<Names>,
    pub(crate) name_variables: Vec<Variable>,
    pub(crate) institutions: Vec<Institution>,
    /// Further attributes of nodes, sorted by the index of the node.
    pub(crate) extras: Vec<(u32, Extra)>,
    pub(crate) csl_m_options: csl_m::Options,
    pub(crate) citation: Section,
    pub(crate) citation_options: CitationOptions,
    pub(crate) bibliography: Option<Section>,
    pub(crate) bibliography_options: BibliographyOptions,
    pub(crate) locales: Vec<Locale>,
    pub(crate) languages: Languages,
    pub(crate) warnings: Vec<Error>,
}

impl Style {
    /// The identifier, usually a URL.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The name for a list of styles.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The language that the style is meant for, if it names one.
    pub fn default_locale(&self) -> Option<&str> {
        self.default_locale.as_ref().map(Lang::as_str)
    }

    /// The languages of the locale files that this style needs, the most
    /// important one first. `lang` overrides the default language of the style.
    /// A file that is missing only makes its terms fall back to the next one.
    ///
    /// The codes contain nothing but letters, digits and hyphens, so they are
    /// safe to use in file names.
    pub fn locales(&self, lang: Option<&str>) -> Vec<String> {
        let lang = lang
            .and_then(Lang::parse)
            .or_else(|| self.default_locale.clone());
        let lang = lang.unwrap_or_default();
        let mut files: Vec<String> = Vec::new();
        for lang in iter::once(&lang).chain(self.languages.iter()) {
            for file in lang.fallback() {
                if !files.iter().any(|known| known == file.as_str()) {
                    files.push(file.as_str().to_owned());
                }
            }
        }
        files
    }

    /// The macro that is rendered if a style calls the one with this index.
    /// There may be none in the module.
    pub(crate) fn called(&self, index: u32, module: Option<&Module>) -> Option<u32> {
        let Some(module) = module else {
            return Some(index);
        };
        match self.macros.get(index as usize)?.role {
            Some(role) => module.macros.get(usize::from(role)).copied().flatten(),
            None => Some(index),
        }
    }

    /// The elements of such a macro.
    pub(crate) fn macro_nodes(&self, index: u32, module: Option<&Module>) -> Option<Range<u32>> {
        let index = self.called(index, module)?;
        self.macros.get(index as usize)?.nodes.clone()
    }

    /// The further attributes of a node.
    pub(crate) fn extras(&self, node: u32) -> &[(u32, Extra)] {
        if self.extras.is_empty() {
            return &[];
        }
        let start = self.extras.partition_point(|(index, _)| *index < node);
        let rest = self.extras.get(start..).unwrap_or_default();
        let count = rest.iter().take_while(|(index, _)| *index == node).count();
        rest.get(..count).unwrap_or_default()
    }

    /// Whether citations belong into footnotes or endnotes.
    pub fn uses_notes(&self) -> bool {
        self.class == StyleClass::Note
    }

    /// Whether cites with the same names belong together.
    pub(crate) fn groups_cites(&self) -> bool {
        let options = &self.citation_options;
        options.cite_group_delimiter.is_some() || options.collapse.is_some_and(Collapse::is_by_year)
    }

    /// Whether the style has a bibliography at all.
    pub fn has_bibliography(&self) -> bool {
        self.bibliography.is_some()
    }

    /// Whether cites or entries are sorted at all.
    pub(crate) fn has_sort_keys(&self) -> bool {
        let mut sections = self.bibliography.iter().chain([&self.citation]);
        sections.any(|section| !section.sort.is_empty())
    }

    /// Whether all lines of a bibliography entry but the first are indented.
    /// Like the other options below, this is for the application, which lays out
    /// the entries.
    pub fn hanging_indent(&self) -> bool {
        self.bibliography_options.hanging_indent
    }

    /// The space between two bibliography entries, as a multiple of the height
    /// of a line. One if the style does not say it.
    pub fn entry_spacing(&self) -> u16 {
        self.bibliography_options.entry_spacing
    }

    /// The distance of the lines in the bibliography, as a multiple of the
    /// height of a line. One if the style does not say it.
    pub fn line_spacing(&self) -> u16 {
        self.bibliography_options.line_spacing
    }

    /// Whether the first field of an entry stands apart, and how. Its text is
    /// then marked as a block of its own, such as `csl-left-margin` in HTML.
    pub fn second_field_align(&self) -> Option<SecondFieldAlign> {
        self.bibliography_options.second_field_align
    }

    /// Problems that do not keep the style from working, such as variables
    /// that this version does not know. At most 100 are kept.
    pub fn warnings(&self) -> &[Error] {
        &self.warnings
    }
}

/// `cs:citation` or `cs:bibliography`.
#[derive(Clone, Debug, Default)]
pub struct Section {
    pub name_options: NameOptions,
    pub sort: Vec<SortKey>,
    /// The last one applies to all languages. Only a module may have none.
    pub layouts: Vec<Layout>,
}

#[derive(Clone, Debug)]
pub struct Layout {
    /// CSL-M: the list with the languages of the references that this layout
    /// is for. `None` for all others.
    pub languages: Option<u32>,
    pub nodes: Range<u32>,
    pub delimiter: Sym,
    pub prefix: Sym,
    pub suffix: Sym,
    pub format: Format,
}

#[derive(Clone, Debug)]
pub struct Macro {
    pub name: Sym,
    /// `None` if a CSL-M style calls a macro that it does not define.
    pub nodes: Option<Range<u32>>,
    /// CSL-M: its number in [`modules::ROLES`](crate::modules::ROLES).
    pub role: Option<u8>,
}

/// A rendering element.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub kind: Kind,
    /// Index of the first node behind this one and its children.
    pub end: u32,
    pub format: Format,
    pub prefix: Sym,
    pub suffix: Sym,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// `cs:text` with a variable.
    Variable {
        variable: Variable,
        short: bool,
    },
    /// `cs:text` with a macro, as an index into the macros.
    Macro(u32),
    /// `cs:text` with a term.
    Term {
        term: Term,
        form: TermForm,
        plural: bool,
    },
    /// `cs:text` with a term that only the style itself defines.
    OwnTerm {
        name: Sym,
        form: TermForm,
        plural: bool,
    },
    /// `cs:text` with its own text.
    Value(Sym),
    Number {
        variable: Variable,
        form: NumberForm,
    },
    Label {
        variable: Variable,
        form: TermForm,
        /// The form is written in the style and not just the default.
        has_form: bool,
        plural: Plural,
    },
    /// `cs:date`, with an index into the dates.
    Date {
        variable: Variable,
        date: u32,
    },
    /// `cs:names`, as an index into the names. The only child it can have is
    /// `Substitute`.
    Names(u32),
    /// Its first child that is not empty replaces empty names.
    Substitute,
    Group {
        delimiter: Sym,
    },
    /// Its children are the branches, of which the first match is rendered.
    Choose,
    /// `cs:if`, `cs:else-if` and `cs:else`, the last one without a condition.
    Branch(Option<Condition>),
    /// CSL-M: `cs:alternative`, a scope for the details of a translation or
    /// reprint. The documentation of CSL-M lists it as withdrawn, but some
    /// published styles still contain it.
    Alternative,
    /// CSL-M: `cs:alternative-text`, withdrawn as well.
    AlternativeText,
    /// An element that refers to something unknown and is always empty.
    Unknown,
}

words! {
NumberForm {
    Numeric = "numeric",
    Ordinal = "ordinal",
    LongOrdinal = "long-ordinal",
    Roman = "roman",
}
}

words! {
/// When a label is in the plural.
Plural {
    Contextual = "contextual",
    Always = "always",
    Never = "never",
}
}
