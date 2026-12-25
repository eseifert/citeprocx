//! HTML with the tags and classes that the test suite expects.

use super::Writer;
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};
use crate::output::Look;

pub struct Html;

/// The element for a look.
fn tag(look: Look) -> (&'static str, &'static str) {
    match look {
        Look::Display(Display::Block) => ("<div class=\"csl-block\">", "</div>"),
        Look::Display(Display::LeftMargin) => ("<div class=\"csl-left-margin\">", "</div>"),
        Look::Display(Display::RightInline) => ("<div class=\"csl-right-inline\">", "</div>"),
        Look::Display(Display::Indent) => ("<div class=\"csl-indent\">", "</div>"),
        Look::Align(VerticalAlign::Baseline) => ("<span class=\"baseline\">", "</span>"),
        Look::Align(VerticalAlign::Sup) => ("<sup>", "</sup>"),
        Look::Align(VerticalAlign::Sub) => ("<sub>", "</sub>"),
        Look::Decoration(TextDecoration::None) => {
            ("<span style=\"text-decoration:none;\">", "</span>")
        }
        Look::Decoration(TextDecoration::Underline) => {
            ("<span style=\"text-decoration:underline;\">", "</span>")
        }
        Look::Weight(FontWeight::Normal) => ("<span style=\"font-weight:normal;\">", "</span>"),
        Look::Weight(FontWeight::Bold) => ("<b>", "</b>"),
        Look::Weight(FontWeight::Light) => ("<span style=\"font-weight:lighter;\">", "</span>"),
        Look::Variant(FontVariant::Normal) => ("<span style=\"font-variant:normal;\">", "</span>"),
        Look::Variant(FontVariant::SmallCaps) => {
            ("<span style=\"font-variant:small-caps;\">", "</span>")
        }
        Look::Style(FontStyle::Normal) => ("<span style=\"font-style:normal;\">", "</span>"),
        Look::Style(FontStyle::Italic) => ("<i>", "</i>"),
        Look::Style(FontStyle::Oblique) => ("<em>", "</em>"),
    }
}

/// Unicode superscripts and the text that they stand for, sorted. Few fonts
/// have them all, so they become markup.
const SUPERSCRIPTS: [(char, &str); 104] = [
    ('ª', "a"),
    ('²', "2"),
    ('³', "3"),
    ('¹', "1"),
    ('º', "o"),
    ('ʰ', "h"),
    ('ʱ', "ɦ"),
    ('ʲ', "j"),
    ('ʳ', "r"),
    ('ʴ', "ɹ"),
    ('ʵ', "ɻ"),
    ('ʶ', "ʁ"),
    ('ʷ', "w"),
    ('ʸ', "y"),
    ('ˀ', "ʔ"),
    ('ˁ', "ʕ"),
    ('ˠ', "ɣ"),
    ('ˡ', "l"),
    ('ˢ', "s"),
    ('ˣ', "x"),
    ('ˤ', "ʕ"),
    ('ۥ', "و"),
    ('ۦ', "ي"),
    ('ᴬ', "A"),
    ('ᴭ', "Æ"),
    ('ᴮ', "B"),
    ('ᴰ', "D"),
    ('ᴱ', "E"),
    ('ᴲ', "Ǝ"),
    ('ᴳ', "G"),
    ('ᴴ', "H"),
    ('ᴵ', "I"),
    ('ᴶ', "J"),
    ('ᴷ', "K"),
    ('ᴸ', "L"),
    ('ᴹ', "M"),
    ('ᴺ', "N"),
    ('ᴼ', "O"),
    ('ᴽ', "Ȣ"),
    ('ᴾ', "P"),
    ('ᴿ', "R"),
    ('ᵀ', "T"),
    ('ᵁ', "U"),
    ('ᵂ', "W"),
    ('ᵃ', "a"),
    ('ᵄ', "ɐ"),
    ('ᵅ', "ɑ"),
    ('ᵆ', "ᴂ"),
    ('ᵇ', "b"),
    ('ᵈ', "d"),
    ('ᵉ', "e"),
    ('ᵊ', "ə"),
    ('ᵋ', "ɛ"),
    ('ᵌ', "ɜ"),
    ('ᵍ', "g"),
    ('ᵏ', "k"),
    ('ᵐ', "m"),
    ('ᵑ', "ŋ"),
    ('ᵒ', "o"),
    ('ᵓ', "ɔ"),
    ('ᵔ', "ᴖ"),
    ('ᵕ', "ᴗ"),
    ('ᵖ', "p"),
    ('ᵗ', "t"),
    ('ᵘ', "u"),
    ('ᵙ', "ᴝ"),
    ('ᵚ', "ɯ"),
    ('ᵛ', "v"),
    ('ᵜ', "ᴥ"),
    ('ᵝ', "β"),
    ('ᵞ', "γ"),
    ('ᵟ', "δ"),
    ('ᵠ', "φ"),
    ('ᵡ', "χ"),
    ('⁰', "0"),
    ('ⁱ', "i"),
    ('⁴', "4"),
    ('⁵', "5"),
    ('⁶', "6"),
    ('⁷', "7"),
    ('⁸', "8"),
    ('⁹', "9"),
    ('⁺', "+"),
    ('⁻', "−"),
    ('⁼', "="),
    ('⁽', "("),
    ('⁾', ")"),
    ('ⁿ', "n"),
    ('℠', "SM"),
    ('™', "TM"),
    ('㆒', "一"),
    ('㆓', "二"),
    ('㆔', "三"),
    ('㆕', "四"),
    ('㆖', "上"),
    ('㆗', "中"),
    ('㆘', "下"),
    ('㆙', "甲"),
    ('㆚', "乙"),
    ('㆛', "丙"),
    ('㆜', "丁"),
    ('㆝', "天"),
    ('㆞', "地"),
    ('㆟', "人"),
];

impl Writer for Html {
    fn text(&self, out: &mut String, text: &str) {
        let is_special = |b: u8| matches!(b, b'&' | b'<' | b'>') || !b.is_ascii();
        if !text.bytes().any(is_special) {
            out.push_str(text);
            return;
        }
        let mut start = 0;
        for (at, c) in text.char_indices() {
            let escaped = match c {
                '&' => "&#38;",
                '<' => "&#60;",
                '>' => "&#62;",
                _ if c.is_ascii() => continue,
                _ => match SUPERSCRIPTS.binary_search_by_key(&c, |(c, _)| *c) {
                    Ok(i) => SUPERSCRIPTS.get(i).map_or("", |(_, plain)| plain),
                    Err(_) => continue,
                },
            };
            out.push_str(text.get(start..at).unwrap_or_default());
            start = at + c.len_utf8();
            if c.is_ascii() {
                out.push_str(escaped);
            } else {
                out.push_str("<sup>");
                out.push_str(escaped);
                out.push_str("</sup>");
            }
        }
        out.push_str(text.get(start..).unwrap_or_default());
    }

    fn open(&self, out: &mut String, look: Look) {
        out.push_str(tag(look).0);
    }

    fn close(&self, out: &mut String, look: Look) {
        out.push_str(tag(look).1);
    }

    fn open_link(&self, out: &mut String, target: &str) {
        out.push_str("<a href=\"");
        out.push_str(&target.replace('&', "&#38;"));
        out.push_str("\">");
    }

    fn close_link(&self, out: &mut String, _: &str) {
        out.push_str("</a>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text() {
        let mut out = String::new();
        Html.text(&mut out, "<a href=\"x\">&amp; ñ</a>");
        let expected = "&#60;a href=\"x\"&#62;&#38;amp; ñ&#60;/a&#62;";
        assert_eq!(out, expected);
    }

    #[test]
    fn superscripts_become_markup() {
        assert!(SUPERSCRIPTS.windows(2).all(|w| w[0].0 < w[1].0));
        let mut out = String::new();
        Html.text(&mut out, "1ʳᵉ x²");
        assert_eq!(out, "1<sup>r</sup><sup>e</sup> x<sup>2</sup>");
    }
}
