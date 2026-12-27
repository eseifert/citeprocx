//! Joins the pieces of the output: merges punctuation that would stand twice
//! and moves it into quotation marks where the language wants that.

use super::{Buffer, Mark, MarkKind};

/// What is left of two punctuation marks that meet at a seam.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kept {
    Both,
    First,
    Second,
}

/// The rules follow the test suite (`punctuation_FullMonty*`).
fn meet(first: char, second: char) -> Kept {
    use Kept::{Both, First, Second};
    match (first, second) {
        (':', ':' | '.')
        | ('.', '.')
        | (';', ':' | '.' | ';')
        | ('!', ':' | '.' | '!')
        | ('?', ':' | '.' | '?')
        | (',', ',') => First,
        (':' | ';', '!' | '?') => Second,
        _ => Both,
    }
}

/// Copies `from` to `to` without its seams.
pub fn join(from: &Buffer, to: &mut Buffer, punctuation_in_quote: bool) {
    to.clear();
    // Whether the last piece and the one that starts here are affixes.
    let (mut last_affix, mut affix) = (false, false);
    let mut at_seam = false;
    let mut start = 0;
    let end = Mark {
        at: from.text.len() as u32,
        kind: MarkKind::Seam { affix: false },
    };
    for mark in from.marks.iter().chain([&end]) {
        let mut text = from.text.get(start..mark.at as usize).unwrap_or_default();
        start = mark.at as usize;
        if !text.is_empty() {
            if at_seam {
                text = to.meet(text, last_affix && affix, punctuation_in_quote);
            }
            to.text.push_str(text);
            at_seam = false;
            last_affix = affix;
        }
        if let MarkKind::Seam { affix: next } = mark.kind {
            affix = next;
            at_seam = true;
        } else {
            to.mark(mark.kind);
        }
    }
}

impl Buffer {
    /// Settles what happens to the first character of the next piece and
    /// returns what is left to add.
    fn meet<'a>(&mut self, text: &'a str, affixes: bool, punctuation_in_quote: bool) -> &'a str {
        let (Some(first), Some(second)) = (self.text.chars().next_back(), text.chars().next())
        else {
            return text;
        };
        let rest = text.get(second.len_utf8()..).unwrap_or_default();
        if matches!(first, ' ' | '\u{a0}') {
            let is_double = second == ' ' || second == first;
            return if is_double && affixes { rest } else { text };
        }
        if !matches!(second, '.' | ',' | ':' | ';' | '!' | '?') {
            return text;
        }
        // The dots of an ellipsis stay together.
        if rest.starts_with("..") && second == '.' {
            let before = self.text.bytes().rev().take(3);
            let dots = before.take_while(|byte| *byte == b'.').count();
            return text.get(dots..).unwrap_or_default();
        }
        match meet(first, second) {
            Kept::First => return rest,
            Kept::Second => {
                self.text.pop();
                let end = self.text.len() as u32;
                for mark in self.marks.iter_mut().rev().take_while(|m| m.at > end) {
                    mark.at = end;
                }
            }
            Kept::Both => {}
        }
        let moves = matches!(second, '.' | ',' | '!' | '?') && !rest.starts_with('.');
        if !punctuation_in_quote || !moves {
            return text;
        }
        // Everything that ends or starts here moves behind the punctuation,
        // except markup at the end of a title, as in "CO<sub>2</sub>".
        let end = self.text.len() as u32;
        let here = self.marks.partition_point(|m| m.at < end);
        let here = self.marks.get_mut(here..).unwrap_or_default();
        let markup = here.iter().take_while(|m| m.kind == MarkKind::CloseMarkup);
        let moving = here.get_mut(markup.count()..).unwrap_or_default();
        if !moving.iter().any(|m| m.kind == MarkKind::CloseQuote) {
            return text;
        }
        for mark in moving {
            mark.at = end + 1;
        }
        self.text.push(second);
        rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::FontStyle;
    use crate::output::rich::Quotes;
    use crate::output::{Look, Quote};

    /// Joins pieces and shows quotes as `[` and `]` and italics as `<` and `>`.
    fn show(write: impl Fn(&mut Buffer), punctuation_in_quote: bool) -> String {
        let (mut from, mut to) = (Buffer::default(), Buffer::default());
        write(&mut from);
        join(&from, &mut to, punctuation_in_quote);
        let mut shown = String::new();
        let mut start = 0;
        for mark in &to.marks {
            shown.push_str(&to.text[start..mark.at as usize]);
            start = mark.at as usize;
            shown.push(match mark.kind {
                MarkKind::Open(_) | MarkKind::Toggle(_) => '<',
                MarkKind::Close | MarkKind::CloseMarkup => '>',
                MarkKind::Quote(..) => '[',
                MarkKind::CloseQuote => ']',
                _ => '#',
            });
        }
        shown + &to.text[start..]
    }

    fn quoted(buffer: &mut Buffer, text: &str) {
        buffer.mark(MarkKind::Quote(Quote::Element, 0));
        buffer.mark(MarkKind::Open(Look::Style(FontStyle::Italic)));
        buffer.content(text);
        buffer.mark(MarkKind::Close);
        buffer.mark(MarkKind::CloseQuote);
    }

    #[test]
    fn merges_punctuation_only_between_pieces() {
        let pair = |first: &str, second: &str| {
            show(
                |b| {
                    b.content(first);
                    b.affix(second);
                },
                false,
            )
        };
        assert_eq!(pair("Vol.", ". A"), "Vol. A");
        assert_eq!(pair("Why?", ". A"), "Why? A");
        assert_eq!(pair("Oh:", "! A"), "Oh! A");
        assert_eq!(pair("Mich.", ": A"), "Mich.: A");
        assert_eq!(pair("a..", " b,, c"), "a.. b,, c");
        assert_eq!(pair("a…", "."), "a….");
        assert_eq!(pair("Why?", "... A"), "Why?... A");
        assert_eq!(pair("Vol.", "... A"), "Vol... A");
        assert_eq!(pair("a...", "... A"), "a... A");
    }

    #[test]
    fn merges_spaces_of_affixes_only() {
        let pieces = |b: &mut Buffer| {
            b.content("a ");
            b.affix(" (");
            b.content("b");
            b.affix(") ");
            b.affix(" c\u{a0}");
            b.affix(" d\u{a0}");
            b.affix("\u{a0}e ");
            b.affix("\u{a0}f");
        };
        assert_eq!(show(pieces, false), "a  (b) c\u{a0}d\u{a0}e \u{a0}f");
    }

    #[test]
    fn moves_punctuation_into_quotes() {
        let after = |affixes: &'static [&str], inside| {
            show(
                |b| {
                    quoted(b, "A");
                    affixes.iter().for_each(|a| b.affix(a));
                },
                inside,
            )
        };
        assert_eq!(after(&[", b"], true), "[<A,>] b");
        assert_eq!(after(&[", b"], false), "[<A>], b");
        assert_eq!(after(&["; b"], true), "[<A>]; b");
        assert_eq!(after(&[",", ". b"], true), "[<A,.>] b");
        assert_eq!(after(&[":", "! b"], true), "[<A!>] b");
        assert_eq!(after(&[")", ". b"], true), "[<A>]). b");
        assert_eq!(after(&["...", ", b"], true), "[<A>]..., b");
    }

    #[test]
    fn keeps_punctuation_out_of_markup() {
        let quotes = Quotes {
            outer: ["“", "”"].map(str::to_owned),
            inner: ["‘", "’"].map(str::to_owned),
        };
        for (title, shown) in [
            ("CO<sub>2</sub>", "[<CO<2>,>] b"),
            ("a <i>b <b>c</b></i>", "[<a <b <c>>,>] b"),
            ("a “<i>b</i>”", "[<a [<b>,]>] b"),
            ("a <i>“b”</i>", "[<a <[b,]>>] b"),
            ("<i>a</i> b", "[<<a> b,>] b"),
            ("a<i></i>", "[<a,<>>] b"),
        ] {
            let pieces = |b: &mut Buffer| {
                b.mark(MarkKind::Quote(Quote::Element, 0));
                b.mark(MarkKind::Open(Look::Style(FontStyle::Italic)));
                b.rich(title, &quotes);
                b.mark(MarkKind::Close);
                b.mark(MarkKind::CloseQuote);
                b.affix(", b");
            };
            assert_eq!(show(pieces, true), shown, "{title}");
        }
    }

    #[test]
    fn keeps_the_order_of_marks_when_punctuation_moves() {
        let pieces = |b: &mut Buffer| {
            quoted(b, "A");
            b.mark(MarkKind::Open(Look::Style(FontStyle::Italic)));
            b.affix(". B");
            b.mark(MarkKind::Close);
        };
        assert_eq!(show(pieces, true), "[<A.>]< B>");
    }
}
