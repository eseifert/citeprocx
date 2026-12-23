//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

#[allow(dead_code)] // The parsers that use it follow.
mod error;

pub use error::{Error, ErrorKind, Limits};
