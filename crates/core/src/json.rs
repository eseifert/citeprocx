//! A pull parser for JSON.
//!
//! The caller asks for one value after the other and stores what it needs, so
//! no tree of values is ever built. The parser never recurses.

use std::borrow::Cow;

use crate::error::{Error, Limits, Result};

#[derive(Debug, PartialEq)]
pub enum Value<'a> {
    Null,
    Bool(bool),
    /// A number as it was written.
    Number(&'a str),
    String(Cow<'a, str>),
    /// The start of an array. Call `item` until it returns false.
    Array,
    /// The start of an object. Call `key` until it returns nothing.
    Object,
}

pub struct Reader<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    max_depth: usize,
    /// The array or object was just opened, so no comma is expected.
    first: bool,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], limits: &Limits) -> Result<Self> {
        // Positions of strings are stored in 32 bits.
        let largest = limits.json_bytes.min(u32::MAX as usize);
        if bytes.len() > largest {
            return Err(Error::limit(
                largest,
                format!("the data is larger than {largest} bytes"),
            ));
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|e| Error::syntax(e.valid_up_to(), "the data is not valid UTF-8"))?;
        let at = if text.starts_with('\u{feff}') { 3 } else { 0 };
        Ok(Reader {
            text,
            at,
            depth: 0,
            max_depth: limits.json_depth,
            first: true,
        })
    }

    pub fn offset(&self) -> usize {
        self.at
    }

    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn error(&self, message: &str) -> Error {
        Error::syntax(self.at, message)
    }

    /// Skips white space and returns the next byte without consuming it.
    fn peek(&mut self) -> Option<u8> {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
        self.rest().bytes().next()
    }

    fn take(&mut self, expected: u8) -> bool {
        let found = self.peek() == Some(expected);
        self.at += usize::from(found);
        found
    }

    /// Reads a value, or the start of an array or object.
    pub fn value(&mut self) -> Result<Value<'a>> {
        match self.peek() {
            Some(b'"') => Ok(Value::String(self.string()?)),
            Some(b'[') => self.open(Value::Array),
            Some(b'{') => self.open(Value::Object),
            Some(b'-' | b'0'..=b'9') => Ok(Value::Number(self.number()?)),
            _ => {
                let rest = self.rest();
                for (word, value) in [
                    ("null", Value::Null),
                    ("true", Value::Bool(true)),
                    ("false", Value::Bool(false)),
                ] {
                    if rest.starts_with(word) {
                        self.at += word.len();
                        return Ok(value);
                    }
                }
                Err(self.error("expected a value"))
            }
        }
    }

    fn open(&mut self, value: Value<'a>) -> Result<Value<'a>> {
        if self.depth >= self.max_depth {
            let message = format!("more than {} nested arrays and objects", self.max_depth);
            return Err(Error::limit(self.at, message));
        }
        self.depth += 1;
        self.at += 1;
        self.first = true;
        Ok(value)
    }

    /// Moves to the next item of the current array. Returns false at its end.
    pub fn item(&mut self) -> Result<bool> {
        self.advance(b']')
    }

    /// Moves to the next entry of the current object and returns its key, or
    /// nothing at the end of the object.
    pub fn key(&mut self) -> Result<Option<Cow<'a, str>>> {
        if !self.advance(b'}')? {
            return Ok(None);
        }
        if self.peek() != Some(b'"') {
            return Err(self.error("expected a key"));
        }
        let key = self.string()?;
        if !self.take(b':') {
            return Err(self.error("expected a colon"));
        }
        Ok(Some(key))
    }

    fn advance(&mut self, end: u8) -> Result<bool> {
        let first = std::mem::replace(&mut self.first, false);
        if self.take(end) {
            self.depth = self.depth.saturating_sub(1);
            return Ok(false);
        }
        if !first && !self.take(b',') {
            return Err(self.error("expected a comma or the end of the list"));
        }
        Ok(true)
    }

    /// Skips the rest of a value whose start was returned by `value`.
    pub fn skip(&mut self, value: &Value) -> Result<()> {
        // Whether each open level is an object. Its length has the limit that
        // `open` checks.
        let mut levels = match value {
            Value::Array => vec![false],
            Value::Object => vec![true],
            _ => return Ok(()),
        };
        while let Some(&is_object) = levels.last() {
            let more = if is_object {
                self.key()?.is_some()
            } else {
                self.item()?
            };
            if !more {
                levels.pop();
                continue;
            }
            match self.value()? {
                Value::Array => levels.push(false),
                Value::Object => levels.push(true),
                _ => {}
            }
        }
        Ok(())
    }

    /// Checks that nothing follows the outermost value.
    pub fn finish(&mut self) -> Result<()> {
        match self.peek() {
            None => Ok(()),
            Some(_) => Err(self.error("unexpected text after the data")),
        }
    }

    fn number(&mut self) -> Result<&'a str> {
        let rest = self.rest();
        let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
        let after = |at: usize| rest.get(at..).unwrap_or_default();
        let mut length = usize::from(rest.starts_with('-'));
        let whole = digits(after(length));
        if whole == 0 || (whole > 1 && after(length).starts_with('0')) {
            return Err(self.error("malformed number"));
        }
        length += whole;
        if after(length).starts_with('.') {
            let fraction = digits(after(length + 1));
            if fraction == 0 {
                return Err(self.error("malformed number"));
            }
            length += 1 + fraction;
        }
        if after(length).starts_with(['e', 'E']) {
            let sign = usize::from(after(length + 1).starts_with(['+', '-']));
            let exponent = digits(after(length + 1 + sign));
            if exponent == 0 {
                return Err(self.error("malformed number"));
            }
            length += 1 + sign + exponent;
        }
        self.at += length;
        Ok(rest.get(..length).unwrap_or_default())
    }

    fn string(&mut self) -> Result<Cow<'a, str>> {
        self.at += 1;
        let mut text = Cow::Borrowed("");
        loop {
            let rest = self.rest();
            let end = rest
                .bytes()
                .position(|b| b < b' ' || b == b'"' || b == b'\\');
            let end = end.ok_or_else(|| self.error("a string has no end"))?;
            let plain = rest.get(..end).unwrap_or_default();
            if text.is_empty() {
                text = Cow::Borrowed(plain);
            } else {
                text.to_mut().push_str(plain);
            }
            self.at += end;
            match rest.as_bytes().get(end) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(text);
                }
                Some(b'\\') => {
                    let c = self.escape()?;
                    text.to_mut().push(c);
                }
                _ => return Err(self.error("control character in a string")),
            }
        }
    }

    /// Reads an escape sequence.
    fn escape(&mut self) -> Result<char> {
        let kind = self.rest().as_bytes().get(1).copied();
        let c = match kind {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => return self.unicode_escape(),
            _ => return Err(self.error("unknown escape sequence")),
        };
        self.at += 2;
        Ok(c)
    }

    /// Reads `\u00e9` or a surrogate pair. Half a pair, which programs produce
    /// when they cut a text, becomes the replacement character.
    fn unicode_escape(&mut self) -> Result<char> {
        let unit = |at: usize| {
            let digits = self.rest().get(at..at + 6)?.strip_prefix("\\u")?;
            let valid = digits.bytes().all(|b| b.is_ascii_hexdigit());
            valid
                .then(|| u16::from_str_radix(digits, 16).ok())
                .flatten()
        };
        let first = unit(0).ok_or_else(|| self.error("malformed escape sequence"))?;
        let units = [first, unit(6).unwrap_or_default()];
        let c = char::decode_utf16(units).next().and_then(|c| c.ok());
        let c = c.unwrap_or(char::REPLACEMENT_CHARACTER);
        self.at += if c.len_utf16() == 2 { 12 } else { 6 };
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    /// Reads a document and writes it down again in a normalized form.
    fn read(json: &str) -> Result<String> {
        let mut reader = Reader::new(json.as_bytes(), &Limits::default())?;
        let mut out = String::new();
        let mut levels = Vec::new();
        loop {
            match reader.value()? {
                Value::Array => {
                    out.push('[');
                    levels.push(false);
                }
                Value::Object => {
                    out.push('{');
                    levels.push(true);
                }
                value => out += &format!("{value:?} "),
            }
            loop {
                let Some(&is_object) = levels.last() else {
                    reader.finish()?;
                    return Ok(out);
                };
                let more = if is_object {
                    let key = reader.key()?;
                    key.inspect(|k| out += &format!("{k}:")).is_some()
                } else {
                    reader.item()?
                };
                if more {
                    break;
                }
                out.push(if is_object { '}' } else { ']' });
                levels.pop();
            }
        }
    }

    #[test]
    fn reads_all_kinds_of_values() {
        let json =
            "\u{feff} { \"a\" : [ 1 , -2.50e+3, [ ], {} ],\"b\":null , \"c\":[true,false]}\n";
        assert_eq!(
            read(json).unwrap(),
            r#"{a:[Number("1") Number("-2.50e+3") []{}]b:Null c:[Bool(true) Bool(false) ]}"#
        );
    }

    #[test]
    fn decodes_strings() {
        let string = |json: &str| match Reader::new(json.as_bytes(), &Limits::default())
            .unwrap()
            .value()
        {
            Ok(Value::String(s)) => Some(s.into_owned()),
            _ => None,
        };
        assert_eq!(string(r#""Größe""#).as_deref(), Some("Größe"));
        assert_eq!(
            string(r#""\"\\\/\b\f\n\r\tx\u00e9\ud83d\ude00""#).as_deref(),
            Some("\"\\/\u{8}\u{c}\n\r\txé😀")
        );
        assert_eq!(
            string(r#""a\ud83db\ude00""#).as_deref(),
            Some("a\u{fffd}b\u{fffd}")
        );
        for bad in [
            r#"""#,
            r#""\"#,
            r#""\x""#,
            r#""\u12""#,
            r#""\u+123""#,
            "\"\n\"",
            r#""\u12é4""#,
        ] {
            assert_eq!(string(bad), None, "{bad}");
        }
    }

    #[test]
    fn refuses_malformed_input() {
        for bad in [
            "",
            "[",
            "[1",
            "[1,]",
            "[,1]",
            "[1 2]",
            "{\"a\"}",
            "{\"a\":}",
            "{a:1}",
            "{\"a\":1,}",
            "[1}",
            "01",
            "1.",
            "-",
            "1e",
            "+1",
            "nul",
            "1 2",
            "'a'",
            "[]]",
        ] {
            assert_eq!(read(bad).unwrap_err().kind(), ErrorKind::Syntax, "{bad}");
        }
        assert!(Reader::new(b"\"\xff\"", &Limits::default()).is_err());
    }

    #[test]
    fn enforces_limits() {
        let nested = |depth| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(read(&nested(32)).is_ok());
        assert_eq!(read(&nested(33)).unwrap_err().kind(), ErrorKind::Limit);
        assert_eq!(
            read(&"[".repeat(1_000_000)).unwrap_err().kind(),
            ErrorKind::Limit
        );
        let limits = Limits {
            json_bytes: 3,
            ..Limits::default()
        };
        assert!(Reader::new(b"1234", &limits).is_err_and(|e| e.kind() == ErrorKind::Limit));
    }

    #[test]
    fn skips_values_but_checks_them() {
        let skip = |json: &str| -> Result<usize> {
            let mut reader = Reader::new(json.as_bytes(), &Limits::default())?;
            let value = reader.value()?;
            reader.skip(&value)?;
            Ok(reader.offset())
        };
        assert_eq!(skip(r#"{"a":[1,{"b":[]}],"c":2} rest"#), Ok(24));
        assert!(skip(r#"{"a":[1,{"b":[}],"c":2}"#).is_err());
        assert_eq!(skip(&"[".repeat(100)).unwrap_err().kind(), ErrorKind::Limit);
    }
}
