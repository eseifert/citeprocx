//! Rich Text Format, as a part of a document.

use super::{Gap, Writer};
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};
use crate::output::Look;

pub struct Rtf;

/// The start of a group for a look.
fn group(look: Look) -> &'static str {
    match look {
        Look::Display(Display::Indent) => "{\\tab ",
        Look::Display(_) => "{",
        Look::Align(VerticalAlign::Baseline) => "{\\nosupersub ",
        Look::Align(VerticalAlign::Sup) => "{\\super ",
        Look::Align(VerticalAlign::Sub) => "{\\sub ",
        Look::Decoration(TextDecoration::None) => "{\\ulnone ",
        Look::Decoration(TextDecoration::Underline) => "{\\ul ",
        // There is no light weight.
        Look::Weight(FontWeight::Normal | FontWeight::Light) => "{\\b0 ",
        Look::Weight(FontWeight::Bold) => "{\\b ",
        Look::Variant(FontVariant::Normal) => "{\\scaps0 ",
        Look::Variant(FontVariant::SmallCaps) => "{\\scaps ",
        Look::Style(FontStyle::Normal) => "{\\i0 ",
        Look::Style(FontStyle::Italic | FontStyle::Oblique) => "{\\i ",
    }
}

impl Writer for Rtf {
    fn text(&self, out: &mut String, text: &str) {
        for c in text.chars() {
            match c {
                '\\' | '{' | '}' => out.extend(['\\', c]),
                '\n' | '\r' | '\t' => out.push(' '),
                _ if c.is_control() => {}
                _ if c.is_ascii() => out.push(c),
                _ => {
                    // The numbers have a sign. Readers that do not know them
                    // show the question mark.
                    for unit in c.encode_utf16(&mut [0; 2]) {
                        out.push_str("\\u");
                        out.push_str(&unit.cast_signed().to_string());
                        out.push('?');
                    }
                }
            }
        }
    }

    fn open(&self, out: &mut String, look: Look) {
        out.push_str(group(look));
    }

    fn close(&self, out: &mut String, _: Look) {
        out.push('}');
    }

    fn open_link(&self, out: &mut String, target: &str) {
        // The target has no quotation marks or backslashes.
        out.push_str("{\\field{\\*\\fldinst{HYPERLINK \"");
        self.text(out, target);
        out.push_str("\"}}{\\fldrslt{");
    }

    fn close_link(&self, out: &mut String, _: &str) {
        out.push_str("}}}");
    }

    fn gap(&self, out: &mut String, gap: Gap) {
        out.push_str(match gap {
            Gap::Margin => "\\tab ",
            Gap::Line => "\\line ",
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text() {
        for (text, expected) in [
            ("a {b} \\c", "a \\{b\\} \\\\c"),
            ("é 5", "\\u233? 5"),
            ("“語”", "\\u8220?\\u-30050?\\u8221?"),
            ("𝒳", "\\u-10187?\\u-9037?"),
            ("a\r\n\u{0}b", "a  b"),
        ] {
            let mut out = String::new();
            Rtf.text(&mut out, text);
            assert_eq!(out, expected);
        }
    }
}
