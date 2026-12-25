//! LaTeX for text mode. It runs in every engine and with every font encoding.

use super::Writer;
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};
use crate::output::Look;

pub struct Latex;

/// The command for a look. The documents define those for blocks themselves.
fn command(look: Look) -> &'static str {
    match look {
        Look::Display(Display::Block) => "\\CSLBlock{",
        Look::Display(Display::LeftMargin) => "\\CSLLeftMargin{",
        Look::Display(Display::RightInline) => "\\CSLRightInline{",
        Look::Display(Display::Indent) => "\\CSLIndent{",
        Look::Align(VerticalAlign::Sup) => "\\textsuperscript{",
        Look::Align(VerticalAlign::Sub) => "\\textsubscript{",
        Look::Decoration(TextDecoration::Underline) => "\\underline{",
        // LaTeX cannot undo these for a part of the text.
        Look::Align(VerticalAlign::Baseline) | Look::Decoration(TextDecoration::None) => "{",
        Look::Weight(FontWeight::Bold) => "\\textbf{",
        // The standard fonts have no light series.
        Look::Weight(FontWeight::Normal | FontWeight::Light) => "\\textmd{",
        Look::Variant(FontVariant::SmallCaps) => "\\textsc{",
        Look::Variant(FontVariant::Normal) => "\\textulc{",
        Look::Style(FontStyle::Normal) => "\\textup{",
        Look::Style(FontStyle::Italic) => "\\textit{",
        Look::Style(FontStyle::Oblique) => "\\textsl{",
    }
}

/// What stands for a character that LaTeX does not print as it is.
fn escape(c: char) -> Option<&'static str> {
    Some(match c {
        '\\' => "\\textbackslash{}",
        '{' => "\\{",
        '}' => "\\}",
        '$' => "\\$",
        '&' => "\\&",
        '#' => "\\#",
        '%' => "\\%",
        '_' => "\\_",
        '^' => "\\textasciicircum{}",
        '~' => "\\textasciitilde{}",
        // The usual encoding of old engines has other characters in their place.
        '<' => "\\textless{}",
        '>' => "\\textgreater{}",
        '|' => "\\textbar{}",
        // In some languages it is a command of babel.
        '"' => "\\char34{}",
        '\'' => "\\textquotesingle{}",
        '`' => "\\textasciigrave{}",
        // They would be arguments behind commands such as `\item`.
        '[' => "{[}",
        ']' => "{]}",
        '*' => "{*}",
        '\n' | '\r' | '\t' => " ",
        _ if c.is_control() => "",
        _ => return None,
    })
}

impl Writer for Latex {
    fn text(&self, out: &mut String, text: &str) {
        for c in text.chars() {
            match escape(c) {
                Some(escaped) => out.push_str(escaped),
                None => {
                    // Two of them would become another character.
                    if matches!(c, '-' | ',') && out.ends_with(c) {
                        out.push_str("{}");
                    }
                    out.push(c);
                }
            }
        }
    }

    fn open(&self, out: &mut String, look: Look) {
        out.push_str(command(look));
    }

    fn close(&self, out: &mut String, _: Look) {
        out.push('}');
    }

    /// The target is not text for `hyperref`, so other rules apply to it.
    fn open_link(&self, out: &mut String, target: &str) {
        out.push_str("\\href{");
        let mut has_fragment = false;
        for c in target.chars() {
            match c {
                // A second one would end the address.
                '#' if has_fragment => out.push_str("\\%23"),
                '#' | '%' | '&' => {
                    out.extend(['\\', c]);
                    has_fragment |= c == '#';
                }
                _ if c.is_ascii() => out.push(c),
                _ => {
                    for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                        out.push_str(&format!("\\%{byte:02X}"));
                    }
                }
            }
        }
        out.push_str("}{");
    }

    fn close_link(&self, out: &mut String, _: &str) {
        out.push('}');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escaped(pieces: &[&str]) -> String {
        let mut out = String::new();
        pieces.iter().for_each(|piece| Latex.text(&mut out, piece));
        out
    }

    #[test]
    fn writes_the_targets_of_links() {
        let mut out = String::new();
        Latex.open_link(&mut out, "https://a.org/x_$~é?b=%20&c#d#e");
        Latex.text(&mut out, "x_");
        Latex.close_link(&mut out, "");
        assert_eq!(
            out,
            "\\href{https://a.org/x_$~\\%C3\\%A9?b=\\%20\\&c\\#d\\%23e}{x\\_}"
        );
    }

    #[test]
    fn escapes_text() {
        for (text, expected) in [
            ("Müller & Söhne: 50 %", "Müller \\& Söhne: 50 \\%"),
            ("\\input{x}", "\\textbackslash{}input\\{x\\}"),
            ("$x_1^2$", "\\$x\\_1\\textasciicircum{}2\\$"),
            (
                "#1 ~ <a>",
                "\\#1 \\textasciitilde{} \\textless{}a\\textgreater{}",
            ),
            ("[1] *", "{[}1{]} {*}"),
            (
                "\"a\" 'b' `c`",
                "\\char34{}a\\char34{} \\textquotesingle{}b\\textquotesingle{} \\textasciigrave{}c\\textasciigrave{}",
            ),
            ("a--b---c,,", "a-{}-b-{}-{}-c,{},"),
            ("a\n\nb\u{0}\u{7f}", "a  b"),
        ] {
            assert_eq!(escaped(&[text]), expected);
        }
        assert_eq!(escaped(&["a-", "-b"]), "a-{}-b");
    }
}
