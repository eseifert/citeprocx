//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

// The style compiler that uses these modules follows.
#![allow(dead_code)]

mod error;
mod format;
mod lang;
mod strings;
mod vocab;
mod xml;

pub use error::{Error, ErrorKind, Limits};
