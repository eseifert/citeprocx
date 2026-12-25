//! Writes the output in a format. Text is escaped here and nowhere else.

use super::rich::Quotes;
use super::{Buffer, Look, MarkKind, Quote};
use crate::format::{Display, FontStyle, FontVariant, FontWeight, TextDecoration, VerticalAlign};

mod html;
mod latex;
mod markdown;
mod rest;
mod rtf;
pub mod runs;
mod typst;

/// A format for the rendered text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutputFormat {
    /// HTML with the tags and classes that citeproc-js uses. Text is escaped.
    #[default]
    Html,
    /// Text without any markup. Blocks in an entry start on a new line.
    Plain,
    /// LaTeX for the text of a document. Text is escaped, so it cannot run any
    /// commands.
    ///
    /// It needs LaTeX from 2020 or later. Entries of some styles have parts in
    /// `\CSLLeftMargin`, `\CSLRightInline`, `\CSLBlock` or `\CSLIndent`, which
    /// the document has to define. The templates of Pandoc do so. Links are for
    /// the package `hyperref`.
    Latex,
    /// Typst markup. Text is escaped, so it cannot run any code.
    Typst,
    /// A part of a document in the Rich Text Format (RTF). The number of an
    /// entry ends with a tab.
    Rtf,
    /// Markdown by the rules of CommonMark. It has tags such as `<sup>` for
    /// what Markdown cannot express, so the reader must allow HTML to show
    /// them. Text is escaped, and no tag comes from the input.
    Markdown,
    /// reStructuredText for a part of a paragraph. Parts of an entry follow each
    /// other in the same line.
    ///
    /// Its markup cannot be nested, so everything but italic, bold, superscript
    /// and subscript needs a role that the document defines. The name is `csl-`
    /// and then those of these words that apply, in this order and with hyphens
    /// between them: `italic` or `oblique`, `bold` or `light`, `small-caps`,
    /// `underline`, `sup` or `sub`. An example is `csl-italic-small-caps`.
    ReStructuredText,
    /// For programs that draw the text themselves. [`runs`](crate::runs) takes
    /// it apart. Its form can change with every version, so do not store it.
    Runs,
}

/// What a format must be able to write. Everything that is opened is closed
/// in reverse order.
trait Writer {
    fn text(&self, out: &mut String, text: &str);
    fn open(&self, out: &mut String, look: Look);
    fn close(&self, out: &mut String, look: Look);
    /// Starts a link. See [`Identifier::target`](crate::address::Identifier::target)
    /// for what the target cannot contain.
    fn open_link(&self, _out: &mut String, _target: &str) {}
    fn close_link(&self, _out: &mut String, _target: &str) {}
    /// Keeps blocks apart, for formats in which `open` cannot do it.
    fn gap(&self, _out: &mut String, _gap: Gap) {}
    /// Changes the whole text at the end.
    fn finish(&self, _out: &mut String) {}
}

/// What stands between two pieces of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gap {
    /// Behind the left margin, for example behind the number of the entry.
    Margin,
    /// In front of a block and behind it.
    Line,
}

struct Plain;

impl Writer for Plain {
    fn text(&self, out: &mut String, text: &str) {
        out.push_str(text);
    }

    fn open(&self, _: &mut String, _: Look) {}

    fn close(&self, _: &mut String, _: Look) {}

    fn gap(&self, out: &mut String, gap: Gap) {
        match gap {
            Gap::Margin if out.ends_with(char::is_whitespace) => {}
            Gap::Margin => out.push(' '),
            Gap::Line => out.push('\n'),
        }
    }
}

/// The look of the text at one position.
#[derive(Clone, Copy, Debug)]
struct State {
    align: VerticalAlign,
    decoration: TextDecoration,
    weight: FontWeight,
    variant: FontVariant,
    style: FontStyle,
}

const NORMAL: State = State {
    align: VerticalAlign::Baseline,
    decoration: TextDecoration::None,
    weight: FontWeight::Normal,
    variant: FontVariant::Normal,
    style: FontStyle::Normal,
};

impl State {
    fn looks(&self) -> [Look; 5] {
        [
            Look::Align(self.align),
            Look::Decoration(self.decoration),
            Look::Weight(self.weight),
            Look::Variant(self.variant),
            Look::Style(self.style),
        ]
    }

    fn has(&self, look: Look) -> bool {
        self.looks().contains(&look)
    }

    fn set(&mut self, look: Look) {
        match look {
            Look::Display(_) => {}
            Look::Align(value) => self.align = value,
            Look::Decoration(value) => self.decoration = value,
            Look::Weight(value) => self.weight = value,
            Look::Variant(value) => self.variant = value,
            Look::Style(value) => self.style = value,
        }
    }
}

/// The look that undoes this one.
fn normal(look: Look) -> Look {
    match look {
        Look::Display(_) => look,
        Look::Align(_) => Look::Align(NORMAL.align),
        Look::Decoration(_) => Look::Decoration(NORMAL.decoration),
        Look::Weight(_) => Look::Weight(NORMAL.weight),
        Look::Variant(_) => Look::Variant(NORMAL.variant),
        Look::Style(_) => Look::Style(NORMAL.style),
    }
}

/// Something that was opened.
#[derive(Debug)]
struct Open {
    kind: MarkKind,
    before: State,
    /// Number of entries in the list of written looks.
    written: usize,
    /// The inner quotation marks were used.
    is_inner: bool,
}

/// Memory that is used again for every text.
#[derive(Debug, Default)]
pub struct Scratch {
    open: Vec<Open>,
    written: Vec<Look>,
    target: String,
}

struct Run<'a, W, Q> {
    writer: W,
    quotes: Q,
    out: &'a mut String,
    state: State,
    open: &'a mut Vec<Open>,
    /// Number of entries in `open` that already had an effect. The others
    /// wait for text, so that nothing is written around empty text.
    begun: usize,
    /// All looks that must be closed again.
    written: &'a mut Vec<Look>,
    /// Where the last link leads. No link contains another one.
    target: &'a mut String,
    /// Number of elements with quotation marks around the current text.
    quoted: usize,
    /// Some text was written.
    has_text: bool,
    /// What has to stand in front of the next text.
    gap: Option<Gap>,
}

/// Writes a buffer whose pieces were joined. `quotes` gets the number of a
/// language.
pub fn write<'q>(
    buffer: &Buffer,
    quotes: impl Fn(u8) -> &'q Quotes,
    format: OutputFormat,
    scratch: &mut Scratch,
    out: &mut String,
) {
    match format {
        OutputFormat::Html => run(html::Html, buffer, quotes, scratch, out),
        OutputFormat::Plain => run(Plain, buffer, quotes, scratch, out),
        OutputFormat::Typst => run(typst::Typst, buffer, quotes, scratch, out),
        OutputFormat::Rtf => run(rtf::Rtf, buffer, quotes, scratch, out),
        OutputFormat::Markdown => run(markdown::Markdown, buffer, quotes, scratch, out),
        OutputFormat::ReStructuredText => {
            let start = out.len();
            run(runs::Runs, buffer, quotes, scratch, out);
            let text = rest::convert(out.get(start..).unwrap_or_default());
            out.truncate(start);
            out.push_str(&text);
        }
        OutputFormat::Runs => run(runs::Runs, buffer, quotes, scratch, out),
        OutputFormat::Latex => run(latex::Latex, buffer, quotes, scratch, out),
    }
}

/// Whether something stands on lines of its own.
fn starts_line(kind: MarkKind) -> bool {
    matches!(
        kind,
        MarkKind::Open(Look::Display(Display::Block | Display::Indent))
    )
}

fn run<'q, W: Writer>(
    writer: W,
    buffer: &Buffer,
    quotes: impl Fn(u8) -> &'q Quotes,
    scratch: &mut Scratch,
    out: &mut String,
) {
    scratch.open.clear();
    scratch.written.clear();
    let mut run = Run {
        writer,
        quotes,
        out,
        state: NORMAL,
        open: &mut scratch.open,
        begun: 0,
        written: &mut scratch.written,
        target: &mut scratch.target,
        quoted: 0,
        has_text: false,
        gap: None,
    };
    let mut start = 0;
    for (index, mark) in buffer.marks.iter().enumerate() {
        run.text(buffer.text.get(start..mark.at as usize).unwrap_or_default());
        start = mark.at as usize;
        if mark.kind == MarkKind::Link {
            run.target.clear();
            buffer.add_target(index, run.target);
        }
        match mark.kind {
            MarkKind::Seam { .. } => {}
            MarkKind::Close | MarkKind::CloseMarkup | MarkKind::CloseQuote => run.close(),
            kind => run.open.push(Open {
                kind,
                before: run.state,
                written: 0,
                is_inner: false,
            }),
        }
    }
    run.text(buffer.text.get(start..).unwrap_or_default());
    while !run.open.is_empty() {
        run.close();
    }
    run.writer.finish(run.out);
}

impl<'q, W: Writer, Q: Fn(u8) -> &'q Quotes> Run<'_, W, Q> {
    fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if self.begun < self.open.len() {
            let new = self.open.get(self.begun..).unwrap_or_default();
            if new.iter().any(|open| starts_line(open.kind)) {
                self.gap = Some(Gap::Line);
            }
        }
        if let Some(gap) = self.gap.take()
            && self.has_text
        {
            self.writer.gap(self.out, gap);
        }
        while self.begun < self.open.len() {
            self.begin();
        }
        self.has_text = true;
        self.writer.text(self.out, text);
    }

    /// Gives effect to the first entry that still waits.
    fn begin(&mut self) {
        let Some(open) = self.open.get_mut(self.begun) else {
            return;
        };
        self.begun += 1;
        open.before = self.state;
        open.written = self.written.len();
        match open.kind {
            // Undoing something that was never done needs no markup.
            MarkKind::Open(look) if look == normal(look) && self.state.has(look) => {}
            MarkKind::Open(look) => self.written.push(look),
            MarkKind::Toggle(look) if self.state.has(look) => self.written.push(normal(look)),
            MarkKind::Toggle(look) => self.written.push(look),
            MarkKind::Plain => {
                let looks = self.state.looks().into_iter();
                self.written
                    .extend(looks.filter(|&l| l != normal(l)).map(normal));
            }
            MarkKind::Quote(quote, language) => {
                open.is_inner = match quote {
                    Quote::Element => self.quoted % 2 == 1,
                    Quote::Text { inner, .. } if self.quoted == 0 => inner,
                    Quote::Text { nested_inner, .. } => (self.quoted % 2 == 1) != nested_inner,
                };
                self.quoted += usize::from(quote == Quote::Element);
                let [glyph, _] = if open.is_inner {
                    &(self.quotes)(language).inner
                } else {
                    &(self.quotes)(language).outer
                };
                self.writer.text(self.out, glyph);
            }
            MarkKind::Link => self.writer.open_link(self.out, self.target),
            _ => {}
        }
        for &look in self.written.get(open.written..).unwrap_or_default() {
            self.state.set(look);
            self.writer.open(self.out, look);
        }
    }

    /// Closes the last entry.
    fn close(&mut self) {
        let Some(open) = self.open.pop() else { return };
        if self.open.len() >= self.begun {
            return;
        }
        self.begun -= 1;
        while self.written.len() > open.written
            && let Some(look) = self.written.pop()
        {
            self.writer.close(self.out, look);
        }
        self.state = open.before;
        if starts_line(open.kind) {
            self.gap = Some(Gap::Line);
        } else if open.kind == MarkKind::Open(Look::Display(Display::LeftMargin)) {
            self.gap = Some(Gap::Margin);
        }
        if open.kind == MarkKind::Link {
            self.writer.close_link(self.out, self.target);
        }
        if let MarkKind::Quote(quote, language) = open.kind {
            self.quoted -= usize::from(quote == Quote::Element);
            let [_, glyph] = if open.is_inner {
                &(self.quotes)(language).inner
            } else {
                &(self.quotes)(language).outer
            };
            self.writer.text(self.out, glyph);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Format;

    fn show(format: OutputFormat, write_pieces: impl Fn(&mut Buffer, &Quotes)) -> String {
        let quotes = Quotes {
            outer: ["“", "”"].map(str::to_owned),
            inner: ["‘", "’"].map(str::to_owned),
        };
        let mut buffer = Buffer::default();
        write_pieces(&mut buffer, &quotes);
        let mut out = String::new();
        write(
            &buffer,
            |_| &quotes,
            format,
            &mut Scratch::default(),
            &mut out,
        );
        out
    }

    /// Text of a reference in an element with this format.
    fn html(format: Format, text: &str) -> String {
        show(OutputFormat::Html, |buffer, quotes| {
            buffer.open(&format, "");
            buffer.rich(text, quotes);
            buffer.close(&format, "");
        })
    }

    #[test]
    fn nests_the_looks_of_an_element() {
        let format = Format {
            font_style: Some(FontStyle::Italic),
            font_weight: Some(FontWeight::Bold),
            display: Some(Display::Block),
            quotes: true,
            ..Format::default()
        };
        assert_eq!(
            html(format, "A"),
            "<div class=\"csl-block\">“<b><i>A</i></b>”</div>"
        );
        assert_eq!(html(format, ""), "");
    }

    #[test]
    fn markup_in_text_stands_out() {
        let italic = Format {
            font_style: Some(FontStyle::Italic),
            ..Format::default()
        };
        let normal = "<span style=\"font-style:normal;\">";
        assert_eq!(
            html(italic, "a <i>b <i>c</i></i>"),
            format!("<i>a {normal}b <i>c</i></span></i>")
        );
        assert_eq!(
            html(italic, "a <span class=\"nodecor\">b</span>"),
            format!("<i>a {normal}b</span></i>")
        );
        assert_eq!(html(Format::default(), "<i></i>a"), "a");
        let upright = Format {
            font_style: Some(FontStyle::Normal),
            ..Format::default()
        };
        assert_eq!(html(upright, "a"), "a");
    }

    #[test]
    fn alternates_quotes() {
        let quoted = Format {
            quotes: true,
            ..Format::default()
        };
        assert_eq!(html(quoted, "a \"b 'c'\""), "“a ‘b “c”’”");
        assert_eq!(html(quoted, "a “b ‘c’”"), "“a ‘b “c”’”");
        assert_eq!(html(quoted, "‘a’ b"), "“‘a’ b”");
        assert_eq!(html(Format::default(), "‘a’ 'b'"), "‘a’ “b”");
    }

    #[test]
    fn plain_text_has_no_markup() {
        let text = show(OutputFormat::Plain, |b, q| b.rich("<i>a</i> < \"b²\"", q));
        assert_eq!(text, "a < “b²”");
    }

    #[test]
    fn plain_text_keeps_blocks_apart() {
        let entry = |parts: &[(Option<Display>, &str)]| {
            show(OutputFormat::Plain, |buffer, _| {
                for &(display, text) in parts {
                    let format = Format {
                        display,
                        ..Format::default()
                    };
                    buffer.open(&format, "");
                    buffer.content(text);
                    buffer.close(&format, "");
                }
            })
        };
        let [margin, inline, block, indent] = [
            Display::LeftMargin,
            Display::RightInline,
            Display::Block,
            Display::Indent,
        ]
        .map(Some);
        assert_eq!(entry(&[(margin, "[1]"), (inline, "A")]), "[1] A");
        assert_eq!(entry(&[(margin, "1. "), (inline, "A")]), "1. A");
        let blocks = [(None, "A"), (block, "B"), (indent, "C"), (None, "D")];
        assert_eq!(entry(&blocks), "A\nB\nC\nD");
        assert_eq!(entry(&[(block, "A"), (block, ""), (margin, "1")]), "A\n1");
        assert_eq!(entry(&[(margin, "1"), (block, "A")]), "1\nA");
        assert_eq!(entry(&[(margin, "1"), (inline, "")]), "1");
    }
}
