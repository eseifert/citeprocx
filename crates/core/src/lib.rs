//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

// The locale reader and the style compiler that use these modules follow.
#![allow(dead_code)]

mod error;
mod format;
mod strings;
mod vocab;
mod xml;

pub use error::{Error, ErrorKind, Limits};
