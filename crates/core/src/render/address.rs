//! Makes identifiers part of an address.

use std::borrow::Cow;

/// What stands in front of a DOI to make an address of it.
const DOI_RESOLVER: &str = "doi.org/";

/// The form of a DOI behind `prefix`. In an address, some of the characters
/// that a DOI can have are not allowed or mean something else.
pub fn doi<'a>(text: &'a str, prefix: &str) -> Cow<'a, str> {
    if !prefix.ends_with(DOI_RESOLVER) || !text.bytes().any(is_special) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    for (at, c) in text.char_indices() {
        // What is encoded already stays as it is.
        let is_encoded = || {
            let digits = text.get(at + 1..at + 3);
            digits.is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()))
        };
        match u8::try_from(c) {
            Ok(byte) if is_special(byte) && !(byte == b'%' && is_encoded()) => {
                out.push('%');
                for digit in [byte >> 4, byte & 15] {
                    let digit = char::from_digit(digit.into(), 16).unwrap_or_default();
                    out.push(digit.to_ascii_uppercase());
                }
            }
            _ => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn is_special(byte: u8) -> bool {
    byte <= b' ' || b"\"#%<>?[\\]^`{|}\x7f".contains(&byte)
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
}
