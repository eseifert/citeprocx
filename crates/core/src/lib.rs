//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

// Names and whole documents follow.
#![allow(dead_code)]

mod compile;
mod condition;
mod csl_m;
mod date;
mod date_format;
mod error;
mod format;
mod json;
mod lang;
mod locale;
mod names;
mod number;
mod options;
mod output;
mod person;
mod processor;
mod reference;
mod render;
mod strings;
mod style;
mod text_case;
mod vocab;
mod xml;

pub use error::{Error, ErrorKind, Limits};
pub use locale::Locale;
pub use output::write::OutputFormat;
pub use processor::{Cite, Processor};
pub use reference::Reference;
pub use style::{DependentStyle, Style, StyleFile};
