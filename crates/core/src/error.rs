use std::fmt;

/// The cause of an [`Error`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The input is not well-formed XML or JSON.
    Syntax,
    /// The input is well-formed, but not a valid style, locale or reference,
    /// or a call names a reference or citation that does not exist.
    Invalid,
    /// The input exceeds one of the [`Limits`].
    Limit,
}

/// Explains why an input was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    offset: Option<usize>,
    message: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, offset: usize, message: impl Into<String>) -> Self {
        Error {
            kind,
            offset: Some(offset),
            message: message.into(),
        }
    }

    pub(crate) fn syntax(offset: usize, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Syntax, offset, message)
    }

    pub(crate) fn invalid(offset: usize, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Invalid, offset, message)
    }

    pub(crate) fn limit(offset: usize, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Limit, offset, message)
    }

    /// Rendering exceeds a limit.
    pub(crate) fn rendering(message: impl Into<String>) -> Self {
        Error {
            kind: ErrorKind::Limit,
            offset: None,
            message: message.into(),
        }
    }

    /// A call that does not fit the state of a document.
    pub(crate) fn request(message: impl Into<String>) -> Self {
        Error {
            kind: ErrorKind::Invalid,
            offset: None,
            message: message.into(),
        }
    }

    /// Adds what the error is about.
    pub(crate) fn within(mut self, what: &str, name: &str) -> Self {
        self.message = format!("{what} {}: {}", quote(name), self.message);
        self
    }

    /// The cause, for programs that treat them differently.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Position in the input, in bytes. Errors of documents have none.
    pub fn offset(&self) -> Option<usize> {
        self.offset
    }

    /// The explanation without the position.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.offset {
            Some(offset) => write!(f, "{} at byte {offset}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for Error {}

pub(crate) type Result<T> = std::result::Result<T, Error>;

/// Quotes a piece of input for a message. It is shortened, so that a message
/// stays small whatever the input holds, and control characters are escaped.
pub(crate) fn quote(text: &str) -> String {
    const LONGEST: usize = 40;
    let mut short: String = text.chars().take(LONGEST).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    format!("{short:?}")
}

/// Upper bounds for the input and the work it causes. They are counted in bytes and items, not in
/// time, so that the same input always gives the same result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Size of a style or locale file in bytes.
    pub xml_bytes: usize,
    /// Number of elements in a style or locale file.
    pub xml_elements: usize,
    /// Nesting of elements in a style or locale file.
    pub xml_depth: usize,
    /// Nesting of macro calls in a style.
    pub macro_depth: usize,
    /// Size of the reference data in bytes.
    pub json_bytes: usize,
    /// Nesting of arrays and objects in the reference data.
    pub json_depth: usize,
    /// Number of references in one input.
    pub references: usize,
    /// Number of elements, conditions and names that one cite or bibliography
    /// entry may take, with an extra one for every 64 bytes of text that is
    /// read. The published styles need up to 1,200, and one more for each name
    /// if they show thousands of them.
    pub render_steps: usize,
    /// Number of such steps that all cites and entries may take on average in
    /// one update of a document, together with their sort keys. This keeps a
    /// style from using up `render_steps` for each of them. A single one can
    /// still do that, because this is added once.
    pub average_render_steps: usize,
    /// Number of such steps that it may take to tell the ambiguous cites of a
    /// document apart, in addition to those for each reference.
    pub disambiguation_steps: usize,
    /// Number of such steps that each reference adds. Very ambiguous documents
    /// take about 100, and papers that share thousands of authors take one for
    /// each of them.
    pub average_disambiguation_steps: usize,
    /// Size of one citation or bibliography entry in bytes, without markup.
    pub output_bytes: usize,
    /// Size of everything that a document keeps to show or to sort it, in
    /// bytes. A long title that is cited often makes this much larger than the
    /// input.
    pub document_bytes: usize,
}

impl Default for Limits {
    /// Leaves ample room above the largest published styles, which have
    /// 246 kB, 3,554 elements, 19 levels and 12 nested macro calls.
    fn default() -> Self {
        Limits {
            xml_bytes: 4 << 20,
            xml_elements: 100_000,
            xml_depth: 128,
            macro_depth: 64,
            json_bytes: 64 << 20,
            json_depth: 32,
            references: 250_000,
            render_steps: 100_000,
            average_render_steps: 10_000,
            disambiguation_steps: 5_000_000,
            average_disambiguation_steps: 1_000,
            output_bytes: 1 << 20,
            document_bytes: 256 << 20,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_is_wrong_and_where() {
        let e = Error::invalid(12, format!("unknown element {}", quote("a\nb")));
        assert_eq!(e.to_string(), r#"unknown element "a\nb" at byte 12"#);
        assert_eq!((e.kind(), e.offset()), (ErrorKind::Invalid, Some(12)));
    }

    #[test]
    fn quotes_only_the_start_of_long_input() {
        assert!(quote(&"é".repeat(1_000_000)).chars().count() < 50);
    }
}
