//! A pull parser for the subset of XML 1.0 that styles and locales need.
//!
//! Document type definitions are refused, which rules out custom and external
//! entities. The parser never recurses and borrows from the input wherever a
//! text contains no references.

use std::borrow::Cow;

use crate::error::{Error, Limits, Result, quote};

const NAMESPACE: &str = "http://purl.org/net/xbiblio/csl";

/// No published file has more than 15 attributes on an element. The limit
/// keeps the search for duplicates cheap.
const MAX_ATTRIBUTES: usize = 64;

#[derive(Debug)]
pub struct Attribute<'a> {
    pub name: &'a str,
    pub value: Cow<'a, str>,
    pub offset: usize,
}

#[derive(Debug, PartialEq)]
pub enum Event<'a> {
    /// The start of a CSL element, given without its namespace prefix. Every
    /// start is followed by a matching end, also for `<empty/>`.
    Start(&'a str),
    End,
    /// Text that is not only white space, unless `keep_space` is set.
    Text(Cow<'a, str>),
    /// The end of the document.
    Eof,
}

pub struct Reader<'a> {
    text: &'a str,
    at: usize,
    /// Start of the event returned last.
    offset: usize,
    /// Qualified names of the open elements.
    open: Vec<&'a str>,
    attributes: Vec<Attribute<'a>>,
    /// Report text that is only white space as well.
    keep_space: bool,
    /// The last start tag was `<empty/>`, so its end comes next.
    empty: bool,
    /// Prefix of the CSL namespace including the colon, usually "".
    prefix: &'a str,
    root_seen: bool,
    elements: usize,
    max_elements: usize,
    max_depth: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], limits: &Limits) -> Result<Self> {
        // Positions of strings are stored in 32 bits.
        let largest = limits.xml_bytes.min(u32::MAX as usize);
        if bytes.len() > largest {
            let message = format!("the file is larger than {largest} bytes");
            return Err(Error::limit(largest, message));
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|e| Error::syntax(e.valid_up_to(), "the file is not valid UTF-8"))?;
        // XML 1.0 forbids these characters everywhere.
        let bad = |c: char| {
            (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || c == '\u{fffe}' || c == '\u{ffff}'
        };
        // Most files have no byte that these can start with, and looking at all
        // bytes without a branch is much faster than decoding characters.
        let is_suspect = |b: u8| (b < b' ' && !matches!(b, b'\t' | b'\n' | b'\r')) || b == 0xef;
        let has_suspect = bytes.iter().fold(false, |any, &b| any | is_suspect(b));
        if has_suspect && let Some(offset) = text.find(bad) {
            return Err(Error::syntax(offset, "forbidden control character"));
        }
        Ok(Reader {
            text,
            at: if text.starts_with('\u{feff}') { 3 } else { 0 },
            offset: 0,
            open: Vec::new(),
            attributes: Vec::new(),
            keep_space: false,
            empty: false,
            prefix: "",
            root_seen: false,
            elements: 0,
            max_elements: limits.xml_elements,
            max_depth: limits.xml_depth,
        })
    }

    /// Chooses whether white space between elements is reported. Set it only
    /// inside an element whose white space has a meaning.
    pub fn keep_space(&mut self, keep: bool) {
        self.keep_space = keep;
    }

    /// The attributes of the last start tag, without namespace declarations.
    pub fn attributes(&self) -> &[Attribute<'a>] {
        &self.attributes
    }

    pub fn take_attributes(&mut self) -> Vec<Attribute<'a>> {
        std::mem::take(&mut self.attributes)
    }

    /// Gives the memory of `take_attributes` back for the next element.
    pub fn recycle(&mut self, attributes: Vec<Attribute<'a>>) {
        self.attributes = attributes;
    }

    /// Position of the last event in bytes.
    pub fn offset(&self) -> usize {
        self.offset
    }

    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    /// Returns the text before `end` and moves behind `end`.
    fn until(&mut self, end: &str, what: &str) -> Result<&'a str> {
        let rest = self.rest();
        match rest.split_once(end) {
            Some((found, _)) => {
                self.at += found.len() + end.len();
                Ok(found)
            }
            None => Err(Error::syntax(self.offset, format!("{what} has no end"))),
        }
    }

    /// Returns the next event. Comments, processing instructions, white space
    /// between elements and elements of other namespaces are left out.
    pub fn next(&mut self) -> Result<Event<'a>> {
        loop {
            self.offset = self.at;
            if self.empty {
                self.empty = false;
                self.open.pop();
                return Ok(Event::End);
            }
            let rest = self.rest();
            if rest.is_empty() {
                return match self.open.last() {
                    Some(name) => {
                        let message = format!("element {} has no end", quote(name));
                        Err(Error::syntax(self.at, message))
                    }
                    None if !self.root_seen => Err(Error::syntax(self.at, "the file is empty")),
                    None => Ok(Event::Eof),
                };
            }
            if let Some(tag) = rest.strip_prefix('<') {
                if tag.starts_with("!--") {
                    self.at += "<!--".len();
                    self.until("-->", "comment")?;
                } else if tag.starts_with('?') {
                    self.at += "<?".len();
                    let instruction = self.until("?>", "processing instruction")?;
                    self.check_declaration(instruction)?;
                } else if tag.starts_with("![CDATA[") {
                    self.at += "<![CDATA[".len();
                    let text = self.until("]]>", "CDATA section")?;
                    if let Some(event) = self.text_event(line_ends(text))? {
                        return Ok(event);
                    }
                } else if tag.starts_with('!') {
                    return Err(Error::syntax(
                        self.at,
                        "document type definitions are not allowed",
                    ));
                } else if tag.starts_with('/') {
                    self.end_tag()?;
                    return Ok(Event::End);
                } else if let Some(name) = self.start_tag()? {
                    return Ok(Event::Start(name));
                } else {
                    self.skip_open()?;
                }
            } else {
                let raw = rest.split('<').next().unwrap_or_default();
                self.at += raw.len();
                let text = references(raw, self.offset, line_ends)?;
                if let Some(event) = self.text_event(text)? {
                    return Ok(event);
                }
            }
        }
    }

    fn text_event(&self, text: Cow<'a, str>) -> Result<Option<Event<'a>>> {
        if text.is_empty() || (!self.keep_space && text.bytes().all(is_space)) {
            return Ok(None);
        }
        if self.open.is_empty() {
            return Err(Error::syntax(self.offset, "text outside the root element"));
        }
        Ok(Some(Event::Text(text)))
    }

    /// Only UTF-8 is supported, so another declared encoding is an error.
    fn check_declaration(&self, instruction: &str) -> Result<()> {
        let Some((_, value)) = instruction
            .strip_prefix("xml ")
            .and_then(|d| d.split_once("encoding"))
        else {
            return Ok(());
        };
        let value = value.trim_start().trim_start_matches('=').trim_start();
        let name = value.get(1..).unwrap_or_default();
        let name = name.split(['"', '\'']).next().unwrap_or_default();
        if ["utf-8", "utf8", "us-ascii", "ascii"]
            .iter()
            .any(|e| name.eq_ignore_ascii_case(e))
        {
            Ok(())
        } else {
            let message = format!("encoding {} is not supported, only UTF-8", quote(name));
            Err(Error::syntax(self.offset, message))
        }
    }

    fn end_tag(&mut self) -> Result<()> {
        self.at += "</".len();
        let name = self.until(">", "tag")?.trim_end_matches(space);
        if self.open.pop() == Some(name) {
            Ok(())
        } else {
            let message = format!("end tag {} does not match", quote(name));
            Err(Error::syntax(self.offset, message))
        }
    }

    /// Reads a start tag. Returns `None` for elements of other namespaces.
    fn start_tag(&mut self) -> Result<Option<&'a str>> {
        if self.open.is_empty() && self.root_seen {
            return Err(Error::syntax(self.at, "more than one root element"));
        }
        self.elements += 1;
        if self.elements > self.max_elements {
            let message = format!("more than {} elements", self.max_elements);
            return Err(Error::limit(self.at, message));
        }
        if self.open.len() >= self.max_depth {
            let message = format!("more than {} nested elements", self.max_depth);
            return Err(Error::limit(self.at, message));
        }
        self.at += 1;
        let qualified = self.name()?;
        self.attributes.clear();
        // Namespace declared on this element: for no prefix, and for its own.
        let own_prefix = qualified.split_once(':').map_or("", |(p, _)| p);
        let mut declared = None;
        loop {
            let before = self.at;
            self.skip_space();
            let rest = self.rest();
            if rest.starts_with('>') {
                self.at += 1;
                break;
            }
            if rest.starts_with("/>") {
                self.at += 2;
                self.empty = true;
                break;
            }
            if self.at == before {
                return Err(Error::syntax(self.at, "malformed tag"));
            }
            let attribute = self.attribute()?;
            if attribute.name == "xmlns" {
                if own_prefix.is_empty() {
                    declared = Some(attribute.value);
                }
            } else if let Some(prefix) = attribute.name.strip_prefix("xmlns:") {
                if prefix == own_prefix {
                    declared = Some(attribute.value);
                }
            } else if self.attributes.iter().any(|a| a.name == attribute.name) {
                let message = format!("duplicate attribute {}", quote(attribute.name));
                return Err(Error::syntax(attribute.offset, message));
            } else if self.attributes.len() == MAX_ATTRIBUTES {
                let message = format!("more than {MAX_ATTRIBUTES} attributes");
                return Err(Error::limit(attribute.offset, message));
            } else {
                self.attributes.push(attribute);
            }
        }
        let is_csl = declared.as_deref().is_none_or(|d| d.trim() == NAMESPACE);
        if !self.root_seen {
            self.root_seen = true;
            if declared.is_none() || !is_csl {
                let message = format!("the root element is not in the namespace {NAMESPACE}");
                return Err(Error::invalid(self.offset, message));
            }
            let colon = qualified.find(':').map_or(0, |i| i + 1);
            self.prefix = qualified.get(..colon).unwrap_or_default();
        }
        self.open.push(qualified);
        let local = qualified.strip_prefix(self.prefix);
        Ok(local.filter(|name| is_csl && !name.contains(':')))
    }

    fn name(&mut self) -> Result<&'a str> {
        let stop = |c: char| space(c) || matches!(c, '<' | '>' | '/' | '=' | '"' | '\'' | '&');
        let name = self.rest().split(stop).next().unwrap_or_default();
        if name.is_empty() {
            return Err(Error::syntax(self.at, "expected a name"));
        }
        self.at += name.len();
        Ok(name)
    }

    fn attribute(&mut self) -> Result<Attribute<'a>> {
        let offset = self.at;
        let name = self.name()?;
        self.skip_space();
        let malformed = || Error::syntax(offset, format!("attribute {} has no value", quote(name)));
        if !self.rest().starts_with('=') {
            return Err(malformed());
        }
        self.at += 1;
        self.skip_space();
        let delimiter = match self.rest().bytes().next() {
            Some(b'"') => "\"",
            Some(b'\'') => "'",
            _ => return Err(malformed()),
        };
        self.at += 1;
        let start = self.at;
        let raw = self.until(delimiter, "attribute value")?;
        if raw.contains('<') {
            return Err(Error::syntax(start, "\"<\" in an attribute value"));
        }
        Ok(Attribute {
            name,
            value: references(raw, start, spaces)?,
            offset,
        })
    }

    fn skip_space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches(space).len();
    }

    /// Skips the rest of the element that was opened last, including its end.
    fn skip_open(&mut self) -> Result<()> {
        let depth = self.open.len();
        while self.open.len() >= depth {
            // An element of another namespace may contain further ones, so
            // tags are read here without going through `next`.
            self.offset = self.at;
            if self.empty {
                self.empty = false;
                self.open.pop();
                continue;
            }
            let rest = self.rest();
            if rest.starts_with("<!--") {
                self.at += "<!--".len();
                self.until("-->", "comment")?;
            } else if rest.starts_with("<![CDATA[") {
                self.until("]]>", "CDATA section")?;
            } else if rest.starts_with("<?") {
                self.until("?>", "processing instruction")?;
            } else if rest.starts_with("</") {
                self.end_tag()?;
            } else if rest.starts_with("<!") {
                return Err(Error::syntax(
                    self.at,
                    "document type definitions are not allowed",
                ));
            } else if rest.starts_with('<') {
                self.start_tag()?;
            } else {
                match rest.find('<') {
                    Some(length) => self.at += length,
                    None => return Err(Error::syntax(self.at, "an element has no end")),
                }
            }
        }
        Ok(())
    }

    /// Skips the content of the current element including its end.
    pub fn skip(&mut self) -> Result<()> {
        self.skip_open()
    }

    /// Reads the text of the current element including its end. Elements
    /// inside are an error.
    pub fn text(&mut self) -> Result<Cow<'a, str>> {
        let keep_space = std::mem::replace(&mut self.keep_space, true);
        let mut text = Cow::Borrowed("");
        loop {
            match self.next()? {
                Event::Text(more) if text.is_empty() => text = more,
                Event::Text(more) => text.to_mut().push_str(&more),
                Event::End | Event::Eof => break,
                Event::Start(name) => return Err(self.unexpected(name)),
            }
        }
        self.keep_space = keep_space;
        Ok(text)
    }

    /// The error for an element that is not allowed where it stands.
    pub fn unexpected(&self, name: &str) -> Error {
        Error::invalid(self.offset, format!("unexpected element {}", quote(name)))
    }
}

fn space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// Line ends in text become `\n`, as XML demands.
fn line_ends(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// White space in attribute values becomes a space, as XML demands.
fn spaces(text: &str) -> Cow<'_, str> {
    if text.contains(['\t', '\n', '\r']) {
        Cow::Owned(text.replace("\r\n", " ").replace(['\t', '\n', '\r'], " "))
    } else {
        Cow::Borrowed(text)
    }
}

/// Replaces character references. `normalize` is applied to the text between
/// them, because `&#10;` means a real line feed even in an attribute.
///
/// Some published styles escape twice and write `&amp;#160;` for a no-break
/// space. As in citeproc-js, this is read as what they mean.
fn references(
    raw: &str,
    offset: usize,
    normalize: impl Fn(&str) -> Cow<'_, str>,
) -> Result<Cow<'_, str>> {
    let Some((first, _)) = raw.split_once('&') else {
        return Ok(normalize(raw));
    };
    let mut text = String::with_capacity(raw.len());
    text.push_str(&normalize(first));
    let mut at = first.len();
    for part in raw.split('&').skip(1) {
        let error = || Error::syntax(offset + at, "unknown or malformed character reference");
        let (mut name, mut rest) = part.split_once(';').ok_or_else(error)?;
        if let ("amp", Some((inner, behind))) = (name, rest.split_once(';'))
            && (matches!(inner, "lt" | "gt" | "quot") || numeric(inner).is_some())
        {
            (name, rest) = (inner, behind);
        }
        text.push(match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => numeric(name).ok_or_else(error)?,
        });
        text.push_str(&normalize(rest));
        at += part.len() + 1;
    }
    Ok(Cow::Owned(text))
}

/// Decodes `#38` and `#x26`.
fn numeric(name: &str) -> Option<char> {
    let digits = name.strip_prefix('#')?;
    let (digits, radix) = match digits.strip_prefix('x') {
        Some(hex) => (hex, 16),
        None => (digits, 10),
    };
    // `from_str_radix` would accept a sign.
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    char::from_u32(u32::from_str_radix(digits, radix).ok()?).filter(|&c| {
        (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}') || matches!(c, '\t' | '\n' | '\r')
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    /// Writes all events in a short form, or the error.
    fn events(xml: &str) -> std::result::Result<String, Error> {
        let mut reader = Reader::new(xml.as_bytes(), &Limits::default())?;
        let mut out = String::new();
        loop {
            match reader.next()? {
                Event::Start(name) => {
                    out += &format!("<{name}");
                    for a in reader.attributes() {
                        out += &format!(" {}={:?}", a.name, a.value);
                    }
                    out += ">";
                }
                Event::End => out += "</>",
                Event::Text(text) => out += &text,
                Event::Eof => return Ok(out),
            }
        }
    }

    /// Puts the content into a root element.
    fn inside(content: &str) -> std::result::Result<String, Error> {
        events(&format!("<s xmlns='{NAMESPACE}'>{content}</s>"))
            .map(|e| e["<s>".len()..e.len() - "</>".len()].to_owned())
    }

    fn kind(xml: &str) -> ErrorKind {
        events(xml).unwrap_err().kind()
    }

    #[test]
    fn reads_elements_attributes_and_text() {
        assert_eq!(
            inside("\n <a x='1' y = \"&lt;2\"/>\n<b>one<c/> two</b >").unwrap(),
            r#"<a x="1" y="<2"></><b>one<c></> two</>"#
        );
    }

    #[test]
    fn leaves_out_comments_and_instructions() {
        let xml = format!(
            "\u{feff}<?xml version='1.0' encoding=\"UTF-8\"?><!-- <x> --><s xmlns='{NAMESPACE}'><?p <?><!----></s>\n"
        );
        assert_eq!(events(&xml).unwrap(), "<s></>");
    }

    #[test]
    fn decodes_references_and_cdata() {
        assert_eq!(
            inside("&amp;amp;&#8212;&#x41;<![CDATA[<&amp;>]]>").unwrap(),
            "&amp;—A<&amp;>"
        );
        assert_eq!(
            inside("&amp;#8212;&amp;#x41;&amp;lt;&amp;gt;&amp;quot;&amp;apos;").unwrap(),
            "—A<>\"&apos;"
        );
        assert_eq!(
            inside("&amp;#38;lt;&amp;#0;&amp;#160&amp;b;").unwrap(),
            "&lt;&#0;&#160&b;"
        );
        for bad in [
            "&nbsp;",
            "&amp",
            "&;",
            "&#0;",
            "&#xD800;",
            "&#+65;",
            "&#x110000;",
            "&#99999999999;",
        ] {
            assert!(inside(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn normalizes_line_ends_and_attribute_space() {
        assert_eq!(inside("a\r\nb\rc").unwrap(), "a\nb\nc");
        assert_eq!(
            inside("<a x='1\r\n2\t3&#10;'/>").unwrap(),
            r#"<a x="1 2 3\n"></>"#
        );
    }

    #[test]
    fn understands_prefixes_and_skips_other_namespaces() {
        let xml = format!(
            "<c:s xmlns:c='{NAMESPACE}'><c:a/><b/><d:e xmlns:d='urn:x'><c:f><g/></c:f><!--</d:e>--></d:e><c:h/></c:s>"
        );
        assert_eq!(events(&xml).unwrap(), "<s><a></><h></></>");
        assert_eq!(
            inside("<a xmlns='urn:x'><b/>text</a><c/>").unwrap(),
            "<c></>"
        );
        assert_eq!(kind("<style/>"), ErrorKind::Invalid);
    }

    #[test]
    fn refuses_malformed_input() {
        for bad in [
            "<a>",
            "</a>",
            "<a></b>",
            "<a",
            "<a x>",
            "<a x=1/>",
            "<a x='1'y='2'/>",
            "<a x='1' x='2'/>",
            "<a x='<'/>",
            "< a/>",
            "<!--",
            "<![CDATA[",
        ] {
            assert!(inside(bad).is_err(), "{bad}");
        }
        let root = format!("<s xmlns='{NAMESPACE}'/>");
        for bad in [
            "",
            "text",
            &format!("{root}{root}"),
            &format!("{root}x"),
            &format!("<?xml version='1.0' encoding='latin1'?>{root}"),
        ] {
            assert_eq!(kind(bad), ErrorKind::Syntax, "{bad}");
        }
        assert!(Reader::new(b"<s>\xff</s>", &Limits::default()).is_err());
        for (text, offset) in [
            ("<s>\0</s>", Some(3)),
            ("<s>é\u{1f}</s>", Some(5)),
            ("<s>\u{ff46}\u{fffe}</s>", Some(6)),
            ("<s>\u{ffff}</s>", Some(3)),
            ("\u{feff}<s>\t\r\n\u{ff46}\u{7f}</s>", None),
        ] {
            let error = Reader::new(text.as_bytes(), &Limits::default()).err();
            assert_eq!(error.and_then(|e| e.offset()), offset, "{text:?}");
        }
    }

    #[test]
    fn refuses_entity_definitions() {
        let bomb = r#"<!DOCTYPE s [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><s>&b;</s>"#;
        assert_eq!(kind(bomb), ErrorKind::Syntax);
        let file = r#"<!DOCTYPE s [<!ENTITY a SYSTEM "file:///etc/passwd">]><s>&a;</s>"#;
        assert_eq!(kind(file), ErrorKind::Syntax);
    }

    #[test]
    fn enforces_limits() {
        let limits = Limits {
            xml_depth: 3,
            xml_elements: 4,
            xml_bytes: 200,
            ..Limits::default()
        };
        let check = |content: &str| {
            let xml = format!("<s xmlns='{NAMESPACE}'>{content}</s>");
            let mut reader = Reader::new(xml.as_bytes(), &limits)?;
            while reader.next()? != Event::Eof {}
            Ok(())
        };
        let refused =
            |content: &str| check(content).is_err_and(|e: Error| e.kind() == ErrorKind::Limit);
        assert!(check("<a><b/></a><c/>").is_ok());
        assert!(refused("<a><b><c/></b></a>"));
        assert!(refused("<a/><a/><a/><a/>"));
        assert!(refused("<x:a><x:b><x:c/></x:b></x:a>"));
        assert!(refused(&" ".repeat(200)));
        let many: String = (0..=MAX_ATTRIBUTES).map(|i| format!(" a{i}=''")).collect();
        assert_eq!(
            inside(&format!("<a{many}/>")).unwrap_err().kind(),
            ErrorKind::Limit
        );
    }

    #[test]
    fn keeps_white_space_only_in_text() {
        let xml = format!("<s xmlns='{NAMESPACE}'> <a> </a> </s>");
        let mut reader = Reader::new(xml.as_bytes(), &Limits::default()).unwrap();
        assert_eq!(reader.next().unwrap(), Event::Start("s"));
        assert_eq!(reader.next().unwrap(), Event::Start("a"));
        assert_eq!(reader.text().unwrap(), " ");
        assert_eq!(reader.next().unwrap(), Event::End);
    }
}
