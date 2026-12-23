//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! Styles, locales and reference data are untrusted input. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.

mod error;
#[allow(dead_code)] // The locale reader that uses it follows.
mod vocab;
#[allow(dead_code)] // The style compiler that uses it follows.
mod xml;

pub use error::{Error, ErrorKind, Limits};
