//! Addresses of works on the web, and identifiers that become part of one.

use std::borrow::Cow;

/// What stands in front of a DOI to make an address of it.
const DOI_RESOLVER: &str = "doi.org/";

/// What leads to a work on the web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identifier {
    Url,
    Doi,
    Pmid,
    Pmcid,
}

impl Identifier {
    /// Whether a text can be the target of a link. Everything else stays plain
    /// text, above all addresses that would run a script.
    pub fn accepts(self, text: &str) -> bool {
        let text = text.trim();
        let is_number =
            |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        match self {
            Identifier::Url => ["http://", "https://"].iter().any(|scheme| {
                let start = text.get(..scheme.len());
                start.is_some_and(|start| start.eq_ignore_ascii_case(scheme))
                    && text.len() > scheme.len()
            }),
            Identifier::Doi => text.starts_with("10."),
            Identifier::Pmid => is_number(text),
            Identifier::Pmcid => is_number(text.strip_prefix("PMC").unwrap_or(text)),
        }
    }

    /// Adds the target of the link for a text that is accepted. It starts with
    /// `http://` or `https://` in small letters, and has no spaces, control
    /// characters, quotation marks, backslashes, angle brackets or braces, so
    /// that every format can contain it.
    pub fn target(self, text: &str, out: &mut String) {
        let is_special = match self {
            Identifier::Url => is_unsafe,
            _ => is_special,
        };
        // The first part comes from the specification.
        out.push_str(match self {
            Identifier::Url => "",
            Identifier::Doi => "https://doi.org/",
            Identifier::Pmid => "https://www.ncbi.nlm.nih.gov/pubmed/",
            Identifier::Pmcid => "https://www.ncbi.nlm.nih.gov/pmc/articles/",
        });
        let mut rest = text.trim();
        if self == Identifier::Url
            && let Some((scheme, behind)) = rest.split_once(':')
        {
            out.push_str(&scheme.to_ascii_lowercase());
            out.push(':');
            rest = behind;
        }
        encode(rest, is_special, out);
    }
}

/// How many bytes at the end of a prefix are the start of an address, as in
/// "DOI: https://doi.org/".
pub fn start_in(prefix: &str) -> usize {
    let word = prefix
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default();
    let starts = ["https://", "http://", DOI_RESOLVER];
    let start = starts.iter().filter_map(|start| word.find(start)).min();
    start.map_or(0, |start| word.len() - start)
}

/// The form of a DOI behind `prefix`. In an address, some of the characters
/// that a DOI can have are not allowed or mean something else.
pub fn doi<'a>(text: &'a str, prefix: &str) -> Cow<'a, str> {
    if !prefix.ends_with(DOI_RESOLVER) || !text.bytes().any(is_special) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    encode(text, is_special, &mut out);
    Cow::Owned(out)
}

fn encode(text: &str, is_special: fn(u8) -> bool, out: &mut String) {
    for (at, c) in text.char_indices() {
        // What is encoded already stays as it is.
        let is_encoded = || {
            let digits = text.get(at + 1..at + 3);
            digits.is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()))
        };
        if c.is_ascii() && !is_special(c as u8) || c == '%' && is_encoded() {
            out.push(c);
        } else if c.is_ascii() || c.is_control() {
            for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                out.push('%');
                for digit in [byte >> 4, byte & 15] {
                    let digit = char::from_digit(digit.into(), 16).unwrap_or_default();
                    out.push(digit.to_ascii_uppercase());
                }
            }
        } else {
            out.push(c);
        }
    }
}

/// What a part of an address must not contain.
fn is_special(byte: u8) -> bool {
    is_unsafe(byte) || b"#%?[]".contains(&byte)
}

/// What no address contains.
fn is_unsafe(byte: u8) -> bool {
    byte <= b' ' || b"\"<>\\^`{|}\x7f".contains(&byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_special_characters_in_addresses() {
        let old = "10.1002/(SICI)1097-4571(199806)49:8<693::AID-ASI4>3.0.CO;2-O";
        assert_eq!(doi(old, "doi:"), old);
        assert_eq!(
            doi(old, "https://doi.org/"),
            "10.1002/(SICI)1097-4571(199806)49:8%3C693::AID-ASI4%3E3.0.CO;2-O"
        );
        for (text, expected) in [
            ("10.1/a_b+c&d;é", "10.1/a_b+c&d;é"),
            ("10.1/a#b?[é] 7%", "10.1/a%23b%3F%5Bé%5D%207%25"),
            ("10.1/a%3Cb%zz%é", "10.1/a%3Cb%25zz%25é"),
        ] {
            assert_eq!(doi(text, "http://dx.doi.org/"), expected);
        }
    }
    #[test]
    fn links_lead_to_the_work() {
        use Identifier::{Doi, Pmcid, Pmid, Url};
        for (identifier, text, target) in [
            (
                Url,
                "https://a.org/b?c=1&d=%20#e",
                "https://a.org/b?c=1&d=%20#e",
            ),
            (Url, " HTTP://[::1]/É ", "http://[::1]/É"),
            (
                Url,
                "https://a.org/\"><i>\u{1b}\u{85}\\{b}",
                "https://a.org/%22%3E%3Ci%3E%1B%C2%85%5C%7Bb%7D",
            ),
            (Doi, "10.1/a<b>%3Cé", "https://doi.org/10.1/a%3Cb%3E%3Cé"),
            (Pmid, "123", "https://www.ncbi.nlm.nih.gov/pubmed/123"),
            (
                Pmcid,
                "PMC9",
                "https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9",
            ),
        ] {
            assert!(identifier.accepts(text), "{text}");
            let mut found = String::new();
            identifier.target(text, &mut found);
            assert_eq!(found, target);
        }
        for (identifier, text) in [
            (Url, "javascript:alert(1)"),
            (Url, "www.a.org"),
            (Url, "https://"),
            (Url, "é"),
            (Doi, "n/a"),
            (Pmid, "12 3"),
            (Pmid, ""),
            (Pmcid, "PMC"),
        ] {
            assert!(!identifier.accepts(text), "{text}");
        }
    }

    #[test]
    fn finds_the_start_of_an_address() {
        for (prefix, length) in [
            ("", 0),
            ("doi:", 0),
            ("https://doi.org/", 16),
            (" DOI: <https://doi.org/", 16),
            ("DOI:\u{a0}http://dx.doi.org/", 18),
            ("doi: doi.org/", 8),
            ("https://a.org ", 0),
        ] {
            assert_eq!(start_in(prefix), length, "{prefix}");
        }
    }
}
