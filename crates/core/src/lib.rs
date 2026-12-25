//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

mod abbreviations;
mod compile;
mod condition;
mod csl_m;
mod date;
mod date_format;
mod document;
mod error;
mod format;
mod json;
mod lang;
mod locale;
mod modules;
mod multilingual;
mod names;
mod needs;
mod note;
mod number;
mod options;
mod output;
mod person;
mod reference;
mod render;
mod renderer;
mod sorting;
mod strings;
mod style;
mod text_case;
mod vocab;
mod xml;

pub use abbreviations::Abbreviations;
pub use document::{Authors, Changes, Citation, Cite, Document, Entry};
pub use error::{Error, ErrorKind, Limits};
pub use locale::Locale;
pub use multilingual::{Multilingual, Version, Versions};
pub use options::SecondFieldAlign;
pub use output::write::OutputFormat;
pub use output::write::runs::{Block, Run, Script, Slant, Weight, runs};
pub use reference::Reference;
pub use style::{DependentStyle, Style, StyleFile};
