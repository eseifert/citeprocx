//! The compiled form of a style.
//!
//! All rendering elements of a style stand in one array in document order.
//! Every element knows where it ends, so the children of an element are the
//! elements between it and its end. This needs no pointers and no allocation
//! per element, and rendering can walk it without recursion.

use std::ops::Range;

use crate::error::{Limits, Result};
use crate::format::Format;
use crate::lang::Lang;
use crate::locale::Locale;
use crate::names::NameOptions;
use crate::strings::{Strings, Sym};
use crate::vocab::words;

/// The content of a style file.
#[derive(Debug)]
pub enum StyleFile {
    /// Boxed, because it is much larger than the other variant.
    Independent(Box<Style>),
    Dependent(DependentStyle),
}

impl StyleFile {
    /// Reads and checks a style file.
    pub fn parse(xml: &[u8], limits: &Limits) -> Result<Self> {
        crate::compile::compile(xml, limits)
    }
}

/// A style that only names another one, usually for a single journal.
#[derive(Debug)]
pub struct DependentStyle {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) parent: String,
    pub(crate) default_locale: Option<Lang>,
}

impl DependentStyle {
    pub fn id(&self) -> &str {
        &self.id
    }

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
#[derive(Debug)]
pub struct Style {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) default_locale: Option<Lang>,
    pub(crate) class: StyleClass,
    /// The style follows the rules of CSL-M instead of plain CSL.
    pub(crate) csl_m: bool,
    pub(crate) name_options: NameOptions,
    pub(crate) strings: Strings,
    pub(crate) nodes: Vec<Node>,
    pub(crate) citation: Section,
    pub(crate) bibliography: Option<Section>,
    pub(crate) locales: Vec<Locale>,
}

impl Style {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn default_locale(&self) -> Option<&str> {
        self.default_locale.as_ref().map(Lang::as_str)
    }

    /// Whether citations belong into footnotes or endnotes.
    pub fn uses_notes(&self) -> bool {
        self.class == StyleClass::Note
    }

    pub fn has_bibliography(&self) -> bool {
        self.bibliography.is_some()
    }
}

/// `cs:citation` or `cs:bibliography`.
#[derive(Debug, Default)]
pub struct Section {
    pub layouts: Vec<Layout>,
}

#[derive(Debug)]
pub struct Layout {
    pub nodes: Range<u32>,
    pub delimiter: Sym,
    pub prefix: Sym,
    pub suffix: Sym,
    pub format: Format,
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
    /// `cs:text` with its own text.
    Value(Sym),
    Group {
        delimiter: Sym,
    },
    /// Its children are the branches, of which the first match is rendered.
    Choose,
    /// `cs:if`, `cs:else-if` and `cs:else`.
    Branch,
    /// An element that refers to something unknown and is always empty.
    Unknown,
}
