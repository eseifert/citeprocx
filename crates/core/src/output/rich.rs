//! Reads the markup and the quotation marks in the text of references.
//!
//! Only a small set of tags exists. Everything else that looks like markup,
//! and every tag without its counterpart, is ordinary text.

use super::{Buffer, Look, MarkKind, Quote};
use crate::format::{FontStyle, FontVariant, FontWeight, VerticalAlign};

/// The quotation marks of a language.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quotes {
    /// Opening and closing marks.
    pub outer: [String; 2],
    pub inner: [String; 2],
}

/// What must be closed by the same kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pair {
    I,
    B,
    Sc,
    Sup,
    Sub,
    Span,
    /// Straight quotation marks.
    Double,
    Single,
    /// The marks of the language itself.
    Outer,
    Inner,
    /// An apostrophe, which never has a partner.
    Apostrophe,
}

const PAIRS: usize = Pair::Apostrophe as usize + 1;

/// A tag or quotation mark.
#[derive(Clone, Copy, Debug)]
pub struct Token {
    start: u32,
    length: u32,
    pair: Pair,
    mark: MarkKind,
    is_open: bool,
    has_partner: bool,
}

/// Memory that is used again for every text.
#[derive(Debug, Default)]
pub struct Scratch {
    tokens: Vec<Token>,
    open: Vec<u32>,
}

const SMALL_CAPS: MarkKind = MarkKind::Toggle(Look::Variant(FontVariant::SmallCaps));

const TAGS: [(&str, Pair, Option<MarkKind>); 16] = [
    (
        "<i>",
        Pair::I,
        Some(MarkKind::Toggle(Look::Style(FontStyle::Italic))),
    ),
    ("</i>", Pair::I, None),
    (
        "<b>",
        Pair::B,
        Some(MarkKind::Toggle(Look::Weight(FontWeight::Bold))),
    ),
    ("</b>", Pair::B, None),
    (
        "<sup>",
        Pair::Sup,
        Some(MarkKind::Toggle(Look::Align(VerticalAlign::Sup))),
    ),
    ("</sup>", Pair::Sup, None),
    (
        "<sub>",
        Pair::Sub,
        Some(MarkKind::Toggle(Look::Align(VerticalAlign::Sub))),
    ),
    ("</sub>", Pair::Sub, None),
    ("<sc>", Pair::Sc, Some(SMALL_CAPS)),
    ("</sc>", Pair::Sc, None),
    (
        "<span class=\"nocase\">",
        Pair::Span,
        Some(MarkKind::KeepCase),
    ),
    (
        "<span class=\"nodecor\">",
        Pair::Span,
        Some(MarkKind::Plain),
    ),
    (
        "<span style=\"font-variant:small-caps;\">",
        Pair::Span,
        Some(SMALL_CAPS),
    ),
    (
        "<span style=\"font-variant: small-caps;\">",
        Pair::Span,
        Some(SMALL_CAPS),
    ),
    (
        "<span style=\"font-variant:small-caps\">",
        Pair::Span,
        Some(SMALL_CAPS),
    ),
    ("</span>", Pair::Span, None),
];

fn quote(inner: bool) -> MarkKind {
    let quote = Quote::Text {
        inner,
        nested_inner: false,
    };
    MarkKind::Quote(quote, 0)
}

impl Token {
    fn new(start: usize, length: usize, pair: Pair, open: Option<MarkKind>) -> Self {
        Token {
            start: start as u32,
            length: length as u32,
            pair,
            mark: open.unwrap_or(match pair {
                Pair::Double | Pair::Single | Pair::Outer | Pair::Inner => MarkKind::CloseQuote,
                _ => MarkKind::CloseMarkup,
            }),
            is_open: open.is_some(),
            has_partner: false,
        }
    }
}

/// Finds a tag or quotation mark at the start of `rest`, which begins at the
/// position `at`. `before` is the character in front of it, or `None` behind
/// the start of the text or something that was opened.
fn token(rest: &str, at: usize, before: Option<char>, quotes: &Quotes) -> Option<Token> {
    let first = rest.chars().next()?;
    if first == '<' {
        let (tag, pair, open) = TAGS.iter().find(|(tag, ..)| rest.starts_with(tag))?;
        return Some(Token::new(at, tag.len(), *pair, *open));
    }
    let next = rest.chars().nth(1);
    let in_word = next.is_some_and(char::is_alphanumeric);
    if let '"' | '\'' = first {
        let starts = before.is_none_or(|c| c.is_whitespace() || c == '(');
        let pair = match first {
            '"' => Pair::Double,
            _ if in_word && !starts => Pair::Apostrophe,
            _ => Pair::Single,
        };
        // Whether the mark is an inner one is settled by `Buffer::rich`.
        return Some(Token::new(at, 1, pair, starts.then_some(quote(false))));
    }
    if first.is_ascii() {
        return None;
    }
    for (pair, [open, close]) in [(Pair::Outer, &quotes.outer), (Pair::Inner, &quotes.inner)] {
        // Marks that open and close in the same way are left as they are.
        if open.is_empty() || close.is_empty() || open == close {
            continue;
        }
        if rest.starts_with(open.as_str()) {
            let mark = quote(pair == Pair::Inner);
            return Some(Token::new(at, open.len(), pair, Some(mark)));
        }
        if rest.starts_with(close.as_str()) && !(close == "’" && in_word) {
            return Some(Token::new(at, close.len(), pair, None));
        }
    }
    None
}

impl Scratch {
    /// Finds all tokens and joins those that belong together. What was opened
    /// later and is still open when something closes stays without a partner.
    /// Every token enters and leaves the list of open ones at most once, so
    /// the time grows with the length of the text only.
    fn read(&mut self, text: &str, quotes: &Quotes) {
        self.tokens.clear();
        self.open.clear();
        let mut waiting = [0_u32; PAIRS];
        let mut before = None;
        let mut skip_to = 0;
        for (at, c) in text.char_indices() {
            if at < skip_to {
                continue;
            }
            let special = matches!(c, '<' | '"' | '\'') || !c.is_ascii();
            let rest = text.get(at..).unwrap_or_default();
            let Some(mut token) = special.then(|| token(rest, at, before, quotes)).flatten() else {
                before = Some(c);
                continue;
            };
            skip_to = at + token.length as usize;
            let index = self.tokens.len() as u32;
            let Some(count) = waiting.get_mut(token.pair as usize) else {
                continue;
            };
            if token.is_open {
                *count += 1;
                self.open.push(index);
                before = None;
            } else {
                before = Some(c);
                token.has_partner = *count > 0;
                while token.has_partner
                    && let Some(open) = self.open.pop()
                    && let Some(open) = self.tokens.get_mut(open as usize)
                {
                    if let Some(count) = waiting.get_mut(open.pair as usize) {
                        *count -= 1;
                    }
                    if open.pair == token.pair {
                        open.has_partner = true;
                        break;
                    }
                }
            }
            self.tokens.push(token);
        }
    }
}

impl Buffer {
    /// Adds text of a reference with its markup.
    pub fn rich(&mut self, text: &str, quotes: &Quotes) {
        let special = |b: u8| matches!(b, b'<' | b'"' | b'\'') || !b.is_ascii();
        if !text.bytes().any(special) {
            self.content(text);
            return;
        }
        let mut scratch = std::mem::take(&mut self.scratch);
        scratch.read(text, quotes);
        self.mark(MarkKind::Seam { affix: false });
        // The kind of quotation mark that comes first is the outer one.
        let mut first_straight = None;
        let mut depth = 0_u32;
        let mut start = 0;
        for token in &scratch.tokens {
            let is_apostrophe = matches!(token.pair, Pair::Single | Pair::Apostrophe);
            if !token.has_partner && !is_apostrophe {
                continue;
            }
            let before = text.get(start..token.start as usize);
            self.text.push_str(before.unwrap_or_default());
            start = (token.start + token.length) as usize;
            if !token.has_partner {
                self.text.push('’');
                continue;
            }
            let mut mark = token.mark;
            if let MarkKind::Quote(quote, language) = &mut mark
                && let Quote::Text {
                    inner,
                    nested_inner,
                } = quote
            {
                *language = self.language;
                let is_inner = matches!(token.pair, Pair::Single | Pair::Inner);
                // Within other marks, those next to each other look the same.
                *nested_inner = depth % 2 == 1;
                depth += 1;
                if matches!(token.pair, Pair::Double | Pair::Single) {
                    *inner = *first_straight.get_or_insert(is_inner) != is_inner;
                }
            }
            depth = depth.saturating_sub(u32::from(mark == MarkKind::CloseQuote));
            self.mark(mark);
        }
        self.text.push_str(text.get(start..).unwrap_or_default());
        self.scratch = scratch;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn english() -> Quotes {
        Quotes {
            outer: ["“", "”"].map(str::to_owned),
            inner: ["‘", "’"].map(str::to_owned),
        }
    }

    /// Shows outer quotes as `[]`, inner ones as `{}` and other marks as `|`.
    fn show(text: &str) -> String {
        let mut buffer = Buffer::default();
        buffer.rich(text, &english());
        let mut shown = String::new();
        let mut start = 0;
        let mut closers = Vec::new();
        for mark in buffer.marks.iter().skip(1) {
            shown.push_str(&buffer.text[start..mark.at as usize]);
            start = mark.at as usize;
            shown.push(match mark.kind {
                MarkKind::Quote(quote, _) => {
                    let is_inner = matches!(quote, Quote::Text { inner: true, .. });
                    closers.push(if is_inner { '}' } else { ']' });
                    if is_inner { '{' } else { '[' }
                }
                MarkKind::CloseQuote => closers.pop().unwrap(),
                _ => '|',
            });
        }
        shown + &buffer.text[start..]
    }

    #[test]
    fn reads_quotes_and_apostrophes() {
        for (text, shown) in [
            ("a \"b\" (\"c\"), d", "a [b] ([c]), d"),
            ("'c' \"d\"", "[c] {d}"),
            ("\"x 'y' x\"", "[x {y} x]"),
            ("“b ‘c’ d” ‘e’", "[b {c} d] {e}"),
            ("it's rock 'n' roll", "it’s rock [n] roll"),
            ("'90s and '80s'", "’90s and [80s]"),
            ("'don't go'", "[don’t go]"),
            ("dogs' 5' 6\"", "dogs’ 5’ 6\""),
            ("a \"b \" c", "a \"b \" c"),
            ("a\"b\"c \"d", "a\"b\"c \"d"),
        ] {
            assert_eq!(show(text), shown, "{text}");
        }
    }

    #[test]
    fn reads_tags_only_in_pairs() {
        for (text, shown) in [
            ("<i>a <b>b</b></i> c", "|a |b|| c"),
            ("<span class=\"nocase\">a's</span>", "|a’s|"),
            ("a</i> <b>c", "a</i> <b>c"),
            ("<i>a <b>b</i> c</b>", "|a <b>b| c</b>"),
            ("\"<i>a\"</i>", "[<i>a]</i>"),
            ("<i>a \"b</i> c\" d", "|a \"b| c\" d"),
            ("<em>a</em> 1 < 2", "<em>a</em> 1 < 2"),
        ] {
            assert_eq!(show(text), shown, "{text}");
        }
    }

    #[test]
    fn needs_linear_time_for_unclosed_tags() {
        let text = "<i>\"a</b> ".repeat(100_000) + "</i>";
        let mut buffer = Buffer::default();
        buffer.rich(&text, &english());
        assert_eq!(buffer.marks.len(), 3);
    }
}
