//! Markdown by the rules of CommonMark, with HTML for what it cannot express.

use super::html::Html;
use super::{Gap, Writer};
use crate::format::{FontStyle, FontWeight};
use crate::output::Look;

pub struct Markdown;

/// The start and the end of emphasis while a text is written. Whether asterisks
/// have an effect depends on the characters on both sides of them, so
/// [`Writer::finish`] replaces these. The input cannot contain them, because
/// control characters are left out.
const MARKS: [(Look, char, char, [&str; 3]); 2] = [
    (
        Look::Style(FontStyle::Italic),
        '\u{1}',
        '\u{2}',
        ["*", "<em>", "</em>"],
    ),
    (
        Look::Weight(FontWeight::Bold),
        '\u{3}',
        '\u{4}',
        ["**", "<strong>", "</strong>"],
    ),
];

const LINE_BREAK: &str = "\\\n";

impl Writer for Markdown {
    fn text(&self, out: &mut String, text: &str) {
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let is_special = match c {
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '&' => true,
                // Extensions give them a meaning.
                '~' | '^' | '$' | '|' | '@' => true,
                // Headings, lists and quotes at the start of a line.
                '#' | '+' | '-' | '=' => is_line_start(out),
                // Some readers find addresses and small pictures such as `:x:`.
                // They would take the backslashes in an address for a part of it.
                ':' => chars.peek() != Some(&' '),
                '.' if out.ends_with("www") => true,
                '.' | ')' => is_number(out),
                _ => false,
            };
            match c {
                // Space at the start of a line could make it a block of code.
                ' ' | '\n' | '\r' | '\t' if is_line_start(out) => {}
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
        match MARKS.iter().find(|(known, ..)| *known == look) {
            Some((_, start, ..)) => out.push(*start),
            // Markdown is not read within a `div`.
            None if matches!(look, Look::Display(_)) => {}
            None => Html.open(out, look),
        }
    }

    fn close(&self, out: &mut String, look: Look) {
        match MARKS.iter().find(|(known, ..)| *known == look) {
            Some((_, _, end, _)) => out.push(*end),
            None if matches!(look, Look::Display(_)) => {}
            None => Html.close(out, look),
        }
    }

    fn open_link(&self, out: &mut String, _: &str) {
        out.push('[');
    }

    fn close_link(&self, out: &mut String, target: &str) {
        // Without the backslash, `&amp;` would be another character.
        out.extend(["](<", &target.replace('&', "\\&"), ">)"]);
    }

    fn gap(&self, out: &mut String, gap: Gap) {
        out.push_str(match gap {
            Gap::Margin if out.ends_with(' ') => "",
            Gap::Margin => " ",
            Gap::Line => LINE_BREAK,
        });
    }

    fn finish(&self, out: &mut String) {
        if out.contains(is_mark) {
            *out = emphasize(out);
        }
    }
}

fn is_mark(c: char) -> bool {
    MARKS
        .iter()
        .any(|(_, start, end, _)| c == *start || c == *end)
}

/// What was written last, without the marks for emphasis.
fn before(out: &str) -> impl Iterator<Item = char> {
    out.chars().rev().filter(|&c| !is_mark(c))
}

fn is_line_start(out: &str) -> bool {
    before(out).next().is_none_or(|c| c == '\n')
}

/// Whether the line could be the number of a list.
fn is_number(out: &str) -> bool {
    // Longer numbers do not start a list.
    let count = before(out).take(10).take_while(char::is_ascii_digit);
    let count = count.count();
    (1..10).contains(&count) && before(out).nth(count).is_none_or(|c| c == '\n')
}

/// Writes emphasis with asterisks where every reader understands them, and with
/// tags elsewhere, for example within a word.
fn emphasize(text: &str) -> String {
    let marks: Vec<(usize, char)> = text.char_indices().filter(|(_, c)| is_mark(*c)).collect();
    // For the start of each emphasis, the position of its end.
    let mut ends = vec![None; marks.len()];
    let mut open = Vec::new();
    for (index, (at, c)) in marks.iter().enumerate() {
        if MARKS.iter().any(|(_, start, ..)| start == c) {
            open.push(index);
        } else if let Some(end) = open.pop().and_then(|start| ends.get_mut(start)) {
            *end = Some(*at);
        }
    }
    let mut result = String::with_capacity(text.len() + 16);
    // The tags or asterisks that end what is open.
    let mut open: Vec<&str> = Vec::new();
    let mut from = 0;
    for ((at, c), end) in marks.iter().zip(ends) {
        let before = text.get(from..*at).unwrap_or_default();
        result.push_str(before);
        from = at + 1;
        let start = MARKS.iter().find(|(_, start, ..)| start == c);
        let Some((.., [asterisks, tag, end_tag])) = start else {
            result.push_str(open.pop().unwrap_or_default());
            continue;
        };
        let around = |at: usize| {
            let (before, rest) = text.split_at_checked(at).unwrap_or_default();
            let behind = rest.chars().nth(1);
            (before.chars().next_back(), behind)
        };
        let is_clear = end.is_some_and(|end| {
            let (outside, inside) = around(*at);
            let (last, behind) = around(end);
            is_boundary(outside, inside) && is_boundary(behind, last)
        });
        result.push_str(if is_clear { asterisks } else { tag });
        open.push(if is_clear { asterisks } else { end_tag });
    }
    result.push_str(text.get(from..).unwrap_or_default());
    result
}

/// Whether asterisks between these two characters only have one meaning. Some
/// characters count as punctuation in one version of CommonMark and not in
/// another, so they only stand next to asterisks where it does not matter.
fn is_boundary(outside: Option<char>, inside: Option<char>) -> bool {
    let Some(inside) = inside.filter(|c| !c.is_whitespace() && !is_mark(*c)) else {
        return false;
    };
    match outside {
        None => true,
        Some(c) if c.is_whitespace() => true,
        Some(c) => {
            let is_punctuation = c.is_ascii_punctuation() || "“”‘’«»„‚–—…".contains(c);
            is_punctuation && inside.is_alphanumeric()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(pieces: &[&str]) -> String {
        let mut out = String::new();
        pieces.iter().for_each(|piece| match *piece {
            "i" => Markdown.open(&mut out, MARKS[0].0),
            "/i" => Markdown.close(&mut out, MARKS[0].0),
            "b" => Markdown.open(&mut out, MARKS[1].0),
            "/b" => Markdown.close(&mut out, MARKS[1].0),
            "a" => Markdown.open_link(&mut out, ""),
            "/a" => Markdown.close_link(&mut out, "https://a.org/_*&amp;(#"),
            piece => Markdown.text(&mut out, piece),
        });
        Markdown.finish(&mut out);
        out
    }

    #[test]
    fn escapes_text() {
        for (pieces, expected) in [
            (
                &["a*b_c [d](e) `f` <g> &amp; \\"][..],
                "a\\*b\\_c \\[d\\](e) \\`f\\` \\<g\\> \\&amp; \\\\",
            ),
            (&["12", ". Title 1.5"], "12\\. Title 1.5"),
            (&["i", "12", "/i", ". Title"], "*12*\\. Title"),
            (&["a: b :x: https://c", ":"], "a: b \\:x: https\\://c\\:"),
            (&["www.a_b.org"], "www\\.a\\_b.org"),
            (&["1234567890. A"], "1234567890. A"),
            (&["- a - b"], "\\- a - b"),
            (&["  # a # b"], "\\# a # b"),
            (&["a\n\n- b\u{1}"], "a  - b"),
            (
                &["a", "i", "12", "/i", ". [b]", "/a", "c"],
                "[*12*. \\[b\\]](<https://a.org/_*\\&amp;(#>)c",
            ),
        ] {
            assert_eq!(written(pieces), expected);
        }
    }

    #[test]
    fn emphasis_works_everywhere() {
        for (pieces, expected) in [
            (&["i", "A b", "/i", ". C"][..], "*A b*. C"),
            (&["(", "i", "A", "/i", ")"], "(*A*)"),
            (&["x", "i", "A", "/i", "y"], "x<em>A</em>y"),
            (&["i", "A.", "/i", " B"], "*A.* B"),
            (&["i", "A.", "/i", ", B"], "<em>A.</em>, B"),
            (&["x,", "i", " A", "/i", " B"], "x,<em> A</em> B"),
            (&["b", "A ", "i", "B", "/i", " C", "/b"], "**A *B* C**"),
            (&["b", "i", "A", "/i", "/b"], "<strong><em>A</em></strong>"),
            (
                &["i", "A", "/i", "b", "B", "/b"],
                "<em>A</em><strong>B</strong>",
            ),
            (&["語", "i", "語", "/i", "語"], "語<em>語</em>語"),
        ] {
            assert_eq!(written(pieces), expected);
        }
    }
}
