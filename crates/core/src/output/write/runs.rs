//! Text in pieces that look the same everywhere, for programs that draw text
//! themselves.
//!
//! Documents keep their texts as strings in every format. In this one, an
//! escape character starts the description of what follows.

use super::Writer;
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};
use crate::output::Look;

pub struct Runs;

const ESCAPE: char = '\u{1b}';

/// Stands behind the escape character at the end of a look.
const CLOSE: char = '/';

/// Stands behind the escape character in front of the target of a link.
const LINK: char = '@';

/// Stands behind the escape character between the target and the text.
const LINKED: char = '>';

/// All looks with the letter for each.
const LOOKS: [(char, Look); 17] = [
    ('B', Look::Display(Display::Block)),
    ('M', Look::Display(Display::LeftMargin)),
    ('R', Look::Display(Display::RightInline)),
    ('I', Look::Display(Display::Indent)),
    ('0', Look::Align(VerticalAlign::Baseline)),
    ('+', Look::Align(VerticalAlign::Sup)),
    ('-', Look::Align(VerticalAlign::Sub)),
    ('n', Look::Decoration(TextDecoration::None)),
    ('u', Look::Decoration(TextDecoration::Underline)),
    ('m', Look::Weight(FontWeight::Normal)),
    ('b', Look::Weight(FontWeight::Bold)),
    ('l', Look::Weight(FontWeight::Light)),
    ('v', Look::Variant(FontVariant::Normal)),
    ('c', Look::Variant(FontVariant::SmallCaps)),
    ('r', Look::Style(FontStyle::Normal)),
    ('i', Look::Style(FontStyle::Italic)),
    ('o', Look::Style(FontStyle::Oblique)),
];

impl Writer for Runs {
    fn text(&self, out: &mut String, text: &str) {
        // Nobody can see an escape character, so none is lost.
        text.split(ESCAPE).for_each(|part| out.push_str(part));
    }

    fn open(&self, out: &mut String, look: Look) {
        let letter = LOOKS.iter().find(|(_, known)| *known == look);
        out.push(ESCAPE);
        out.push(letter.map_or(CLOSE, |(letter, _)| *letter));
    }

    fn close(&self, out: &mut String, _: Look) {
        out.extend([ESCAPE, CLOSE]);
    }

    fn open_link(&self, out: &mut String, target: &str) {
        out.extend([ESCAPE, LINK]);
        out.push_str(target);
        out.extend([ESCAPE, LINKED]);
    }

    fn close_link(&self, out: &mut String, _: &str) {
        out.extend([ESCAPE, CLOSE]);
    }
}

/// The slant of the letters of a [`Run`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slant {
    /// Upright letters.
    #[default]
    Normal,
    /// Italic letters.
    Italic,
    /// Slanted letters.
    Oblique,
}

/// The weight of the letters of a [`Run`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weight {
    /// The weight of the text around it.
    #[default]
    Normal,
    /// Bold letters.
    Bold,
    /// Thin letters.
    Light,
}

/// The height at which a [`Run`] stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Script {
    /// On the line.
    #[default]
    Normal,
    /// Superscript.
    Super,
    /// Subscript.
    Sub,
}

/// The part of a bibliography entry to which a [`Run`] belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// A paragraph of its own.
    Paragraph,
    /// To the left of the entry, for example its number.
    LeftMargin,
    /// To the right of the left margin.
    RightInline,
    /// An indented paragraph.
    Indent,
}

/// A piece of text that looks the same everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Run<'a> {
    /// The text without any markup or escaping. It is never empty.
    pub text: &'a str,
    /// The slant of the letters.
    pub slant: Slant,
    /// The weight of the letters.
    pub weight: Weight,
    /// Superscript or subscript.
    pub script: Script,
    /// Small letters look like small capitals.
    pub small_caps: bool,
    /// There is a line below the text.
    pub underline: bool,
    /// The part of the entry. Citations and most entries have none.
    pub block: Option<Block>,
    /// The run is the first one in its part or behind one.
    pub starts_block: bool,
    /// Where the text leads, if the document has
    /// [links](crate::Document::set_links) and it is part of one.
    pub link: Option<&'a str>,
}

impl Run<'_> {
    fn set(&mut self, look: Look) {
        match look {
            Look::Display(display) => {
                self.block = Some(match display {
                    Display::Block => Block::Paragraph,
                    Display::LeftMargin => Block::LeftMargin,
                    Display::RightInline => Block::RightInline,
                    Display::Indent => Block::Indent,
                });
            }
            Look::Align(align) => {
                self.script = match align {
                    VerticalAlign::Baseline => Script::Normal,
                    VerticalAlign::Sup => Script::Super,
                    VerticalAlign::Sub => Script::Sub,
                };
            }
            Look::Decoration(decoration) => {
                self.underline = decoration == TextDecoration::Underline;
            }
            Look::Weight(weight) => {
                self.weight = match weight {
                    FontWeight::Normal => Weight::Normal,
                    FontWeight::Bold => Weight::Bold,
                    FontWeight::Light => Weight::Light,
                };
            }
            Look::Variant(variant) => self.small_caps = variant == FontVariant::SmallCaps,
            Look::Style(style) => {
                self.slant = match style {
                    FontStyle::Normal => Slant::Normal,
                    FontStyle::Italic => Slant::Italic,
                    FontStyle::Oblique => Slant::Oblique,
                };
            }
        }
    }
}

/// Takes a text in the format [`OutputFormat::Runs`](crate::OutputFormat::Runs)
/// apart.
///
/// ```
/// use citeprocx::{Run, Slant};
///
/// # let text = "Doe. \u{1b}iOn Citations\u{1b}/.";
/// // `text` comes from `Document::citation` or `Document::bibliography`.
/// for run in citeprocx::runs(text) {
///     let is_italic = run.slant == Slant::Italic;
///     assert_eq!(is_italic, run.text == "On Citations");
/// }
/// ```
pub fn runs(text: &str) -> impl Iterator<Item = Run<'_>> {
    // The look around each look that is open.
    let mut around = Vec::new();
    let mut now = Run::default();
    let mut starts_block = false;
    // No text stands in front of the first escape character of the format, and
    // one character behind each of them describes a look.
    text.split(ESCAPE)
        .enumerate()
        .filter_map(move |(index, part)| {
            let mut chars = part.chars();
            let letter = if index == 0 { None } else { chars.next() };
            if let Some(letter) = letter {
                let block = now.block;
                match LOOKS.iter().find(|(known, _)| *known == letter) {
                    Some((_, look)) => {
                        around.push(now);
                        now.set(*look);
                    }
                    None if letter == LINK => {
                        around.push(now);
                        now.link = Some(chars.as_str());
                        return None;
                    }
                    None if letter == LINKED => {}
                    None => now = around.pop().unwrap_or_default(),
                }
                starts_block |= now.block != block;
            }
            let text = chars.as_str();
            (!text.is_empty()).then(|| Run {
                text,
                starts_block: std::mem::take(&mut starts_block),
                ..now
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_every_look_once() {
        for (index, (letter, look)) in LOOKS.iter().enumerate() {
            let others = LOOKS.iter().skip(index + 1);
            assert!(others.clone().all(|(l, o)| l != letter && o != look));
            assert!(![CLOSE, LINK, LINKED].contains(letter));
        }
    }

    #[test]
    fn takes_texts_apart() {
        let mut text = String::new();
        let bold = Look::Weight(FontWeight::Bold);
        let italic = Look::Style(FontStyle::Italic);
        let block = Look::Display(Display::Block);
        Runs.text(&mut text, "a\u{1b}ic");
        Runs.open(&mut text, block);
        Runs.open(&mut text, bold);
        Runs.text(&mut text, "b");
        Runs.open(&mut text, italic);
        Runs.text(&mut text, "c");
        Runs.close(&mut text, italic);
        Runs.close(&mut text, bold);
        Runs.close(&mut text, block);
        Runs.open(&mut text, block);
        Runs.text(&mut text, "d");
        Runs.close(&mut text, block);
        Runs.text(&mut text, "e");
        let part = |text, weight, slant, block, starts_block| Run {
            text,
            weight,
            slant,
            block,
            starts_block,
            ..Run::default()
        };
        let block = Some(Block::Paragraph);
        let found: Vec<Run> = runs(&text).collect();
        assert_eq!(
            found,
            [
                part("aic", Weight::Normal, Slant::Normal, None, false),
                part("b", Weight::Bold, Slant::Normal, block, true),
                part("c", Weight::Bold, Slant::Italic, block, false),
                part("d", Weight::Normal, Slant::Normal, block, true),
                part("e", Weight::Normal, Slant::Normal, None, true),
            ]
        );
    }

    #[test]
    fn links_reach_over_several_runs() {
        let mut text = String::new();
        let italic = Look::Style(FontStyle::Italic);
        Runs.text(&mut text, "a");
        Runs.open_link(&mut text, "https://b.org");
        Runs.text(&mut text, "b");
        Runs.open(&mut text, italic);
        Runs.text(&mut text, "c");
        Runs.close(&mut text, italic);
        Runs.close_link(&mut text, "https://b.org");
        Runs.text(&mut text, "d");
        let found: Vec<_> = runs(&text).map(|run| (run.text, run.link)).collect();
        let link = Some("https://b.org");
        assert_eq!(found, [("a", None), ("b", link), ("c", link), ("d", None)]);
    }

    #[test]
    fn reads_any_text() {
        for text in [
            "",
            "\u{1b}",
            "\u{1b}\u{1b}",
            "\u{1b}/\u{1b}?x",
            "\u{1b}é",
            "\u{1b}@",
            "\u{1b}>",
        ] {
            let text: String = runs(text).map(|run| run.text).collect();
            assert!(!text.contains(ESCAPE));
        }
    }
}
