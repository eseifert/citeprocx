//! Typst markup.

use super::{Gap, Writer};
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};
use crate::output::Look;

pub struct Typst;

/// The call of a function for a look.
fn call(look: Look) -> &'static str {
    match look {
        Look::Display(Display::Block) => "#block[",
        Look::Display(Display::Indent) => "#block(inset: (left: 2em))[",
        // Typst cannot undo these for a part of the text.
        Look::Display(Display::LeftMargin | Display::RightInline)
        | Look::Align(VerticalAlign::Baseline)
        | Look::Decoration(TextDecoration::None)
        | Look::Variant(FontVariant::Normal) => "#[",
        Look::Align(VerticalAlign::Sup) => "#super[",
        Look::Align(VerticalAlign::Sub) => "#sub[",
        Look::Decoration(TextDecoration::Underline) => "#underline[",
        Look::Weight(FontWeight::Normal) => "#text(weight: \"regular\")[",
        Look::Weight(FontWeight::Bold) => "#strong[",
        Look::Weight(FontWeight::Light) => "#text(weight: \"light\")[",
        Look::Variant(FontVariant::SmallCaps) => "#smallcaps[",
        Look::Style(FontStyle::Normal) => "#text(style: \"normal\")[",
        Look::Style(FontStyle::Italic) => "#emph[",
        Look::Style(FontStyle::Oblique) => "#text(style: \"oblique\")[",
    }
}

impl Writer for Typst {
    fn text(&self, out: &mut String, text: &str) {
        let mut chars = text.chars().peekable();
        let mut before = None;
        while let Some(c) = chars.next() {
            let is_special = match c {
                '\\' | '*' | '_' | '`' | '$' | '#' | '[' | ']' | '<' | '>' | '@' | '~' | '"'
                | '\'' | '/' => true,
                // It belongs to a longer sign, unless it stands within a word.
                '-' => {
                    let is_letter = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic());
                    !(is_letter(before.as_ref()) && is_letter(chars.peek()))
                }
                // Three of them become one sign.
                '.' => out.ends_with('.') || is_number(out),
                // Headings and lists.
                '=' | '+' => out.is_empty() || out.ends_with(['[', ' ']),
                _ => false,
            };
            before = Some(c);
            match c {
                ' ' | '\n' | '\r' | '\t' if is_opened(out) => out.push_str(SPACE),
                '\n' | '\r' | '\t' => out.push(' '),
                _ if c.is_control() => {}
                _ => {
                    if is_special {
                        out.push('\\');
                    }
                    out.push(c);
                }
            }
        }
    }

    fn open(&self, out: &mut String, look: Look) {
        out.push_str(call(look));
    }

    fn close(&self, out: &mut String, _: Look) {
        end_call(out);
    }

    fn open_link(&self, out: &mut String, target: &str) {
        // It has no quotation marks or backslashes.
        out.extend(["#link(\"", target, "\")["]);
    }

    fn close_link(&self, out: &mut String, _: &str) {
        end_call(out);
    }

    fn gap(&self, out: &mut String, gap: Gap) {
        // Functions keep the blocks apart.
        if gap == Gap::Margin {
            out.push(' ');
        }
    }
}

fn end_call(out: &mut String) {
    if out.ends_with(' ') {
        out.pop();
        out.push_str(SPACE);
    }
    // Without the semicolon, the text behind it could belong to the call.
    out.push_str("];");
}

/// Typst ignores plain spaces at the start and at the end of a call.
const SPACE: &str = "\\u{20}";

/// Whether a call has begun, but not yet its text.
fn is_opened(out: &str) -> bool {
    out.ends_with('[') && !out.ends_with("\\[")
}

/// Whether a period would turn the text into the number of a list.
fn is_number(out: &str) -> bool {
    let digits = out.trim_end_matches(|c: char| c.is_ascii_digit());
    digits.len() < out.len() && (digits.is_empty() || digits.ends_with(['[', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_spaces_in_calls() {
        let mut out = String::new();
        let italic = Look::Style(FontStyle::Italic);
        Typst.text(&mut out, "a[");
        Typst.open(&mut out, italic);
        Typst.text(&mut out, " b ");
        Typst.close(&mut out, italic);
        Typst.text(&mut out, "(c)");
        assert_eq!(out, "a\\[#emph[\\u{20}b\\u{20}];(c)");
        out.clear();
        Typst.open_link(&mut out, "https://a.org");
        Typst.text(&mut out, "d ");
        Typst.close_link(&mut out, "");
        assert_eq!(out, "#link(\"https://a.org\")[d\\u{20}];");
    }

    #[test]
    fn escapes_text() {
        for (pieces, expected) in [
            (&["#eval(\"1\")"][..], "\\#eval(\\\"1\\\")"),
            (&["a*b_c`d$e@f~g<h>"], "a\\*b\\_c\\`d\\$e\\@f\\~g\\<h\\>"),
            (&["https://x.org/a\\b"], "https:\\/\\/x.org\\/a\\\\b"),
            (&["well-known -5 a--b"], "well-known \\-5 a\\-\\-b"),
            (&["[1] 'x'"], "\\[1\\] \\'x\\'"),
            (&["wait..."], "wait.\\.\\."),
            (&["12", ". Title 3.5"], "12\\. Title 3\\.5"),
            (&["= a = b1.2 + c"], "\\= a \\= b1.2 \\+ c"),
            (&["a\n\nb\u{0}"], "a  b"),
        ] {
            let mut out = String::new();
            pieces.iter().for_each(|piece| Typst.text(&mut out, piece));
            assert_eq!(out, expected);
        }
    }
}
