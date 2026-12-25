//! Processor for the [Citation Style Language](https://citationstyles.org/).
//!
//! 1. Read a style with [`StyleFile::parse`]. Many styles only name another one,
//!    which is then loaded instead.
//! 2. Read the locales that [`Style::locales`] lists with [`Locale::parse`]. The
//!    crate `citeprocx-locales` contains them.
//! 3. Make a [`Document`] with both and an [`OutputFormat`].
//! 4. Add references and citations, call [`Document::update`], and read the texts.
//!
//! Edits are cheap, because only the update renders. It returns the [`Changes`],
//! so a program that shows a document knows which texts to replace:
//!
//! ```
//! use citeprocx::{Authors, Citation, Cite, Document, Limits, Locale, OutputFormat};
//! use citeprocx::{Reference, StyleFile};
//!
//! # let style = br#"<style xmlns="http://purl.org/net/xbiblio/csl" class="in-text" version="1.0">
//! #   <info><title>Example</title><id>http://example.org/style</id></info>
//! #   <citation disambiguate-add-year-suffix="true"><layout prefix="(" suffix=")" delimiter="; ">
//! #     <group delimiter=", ">
//! #       <names variable="author"><name form="short"/></names>
//! #       <date variable="issued"><date-part name="year"/></date>
//! #       <text variable="locator"/>
//! #     </group>
//! #   </layout></citation>
//! # </style>"#;
//! # let locale = br#"<locale xmlns="http://purl.org/net/xbiblio/csl" xml:lang="en-US"/>"#;
//! # let references = br#"[
//! #   {"id": "tides", "type": "book", "issued": {"date-parts": [[2020]]}, "author": [{"family": "Doe"}]},
//! #   {"id": "waves", "type": "book", "issued": {"date-parts": [[2020]]}, "author": [{"family": "Doe"}]}
//! # ]"#;
//! // `style`, `locale` and `references` are the bytes of files.
//! let limits = Limits::default();
//! let StyleFile::Independent(style) = StyleFile::parse(style, &limits)? else {
//!     panic!("load the parent of this style");
//! };
//! let locale = Locale::parse(locale, &limits)?;
//! let mut document = Document::new(&style, None, &[&locale], OutputFormat::Html, limits.clone());
//! document.add_references(Reference::parse_all(references, &limits)?);
//!
//! let cites = vec![Cite { locator: "12".into(), ..Cite::new("tides") }];
//! document.push_citation(Citation { cites, note: 0 })?;
//! document.update()?;
//! assert_eq!(document.citation(0), Some("(Doe, 2020, 12)"));
//!
//! // The second work by the same author also changes the first citation.
//! let cites = vec![Cite { authors: Authors::Hidden, ..Cite::new("waves") }];
//! document.push_citation(Citation { cites, note: 0 })?;
//! let changes = document.update()?;
//! assert_eq!(changes.citations, [0, 1]);
//! assert_eq!(document.citation(0), Some("(Doe, 2020a, 12)"));
//! assert_eq!(document.citation(1), Some("(2020b)"));
//! # Ok::<(), citeprocx::Error>(())
//! ```
//!
//! # More than plain styles
//!
//! - [`Document::set_uncited`] lists references in the bibliography that are not
//!   cited, and [`Document::render_citation`] renders a preview.
//! - [`Style::hanging_indent`] and its neighbours tell how the bibliography is
//!   laid out, which its texts do not contain.
//! - [`OutputFormat::Runs`] is for programs that draw text themselves, together
//!   with [`runs`].
//! - For styles of CSL-M there are modules for jurisdictions
//!   ([`Style::modules`]), lists of [`Abbreviations`], and references in several
//!   languages ([`Multilingual`]).
//!
//! # Untrusted input
//!
//! Styles, locales and reference data can come from strangers. The crate does no
//! file, network or environment access. Broken input leads to an [`Error`],
//! never to a panic, and input beyond the [`Limits`] is refused, never cut off.
//! All text from the data is escaped, except in [`OutputFormat::Plain`].

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

mod abbreviations;
mod address;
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
pub use document::{Authors, Changes, Citation, Cite, Document, Entry, Rendered};
pub use error::{Error, ErrorKind, Limits};
pub use locale::Locale;
pub use multilingual::{Multilingual, Version, Versions};
pub use options::SecondFieldAlign;
pub use output::write::OutputFormat;
pub use output::write::runs::{Block, Run, Script, Slant, Weight, runs};
pub use reference::Reference;
pub use style::{DependentStyle, Style, StyleFile};
