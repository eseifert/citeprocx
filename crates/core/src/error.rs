use std::fmt;

/// The cause of an [`Error`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The input is not well-formed XML or JSON.
    Syntax,
    /// The input is well-formed, but not a valid style, locale or reference.
    Invalid,
    /// The input exceeds one of the [`Limits`].
    Limit,
}

/// Explains why an input was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    offset: usize,
    message: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, offset: usize, message: impl Into<String>) -> Self {
        Error {
            kind,
            offset,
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

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Position in the input, in bytes.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// The explanation without the position.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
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

/// Upper bounds for the input. They are counted in bytes and items, not in
/// time, so that the same input always gives the same result.
#[derive(Clone, Debug)]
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
        assert_eq!((e.kind(), e.offset()), (ErrorKind::Invalid, 12));
    }

    #[test]
    fn quotes_only_the_start_of_long_input() {
        assert!(quote(&"é".repeat(1_000_000)).chars().count() < 50);
    }
}
