//! The output of rendering before it is written in some format.
//!
//! All text stands in one string. A flat list of marks says where formatting
//! starts and ends and where pieces from different sources meet. An element
//! that turns out to be empty is removed by cutting both back to an earlier
//! place, so rendering needs no tree and hardly ever allocates.

mod join;
pub mod rich;
pub mod write;

pub use join::join;

use std::ops::Range;

use crate::address::Identifier;
use crate::format::{
    Display, FontStyle, FontVariant, FontWeight, Format, TextDecoration, VerticalAlign,
};
use crate::text_case::Changes;

/// One property of the look of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Display(Display),
    Align(VerticalAlign),
    Decoration(TextDecoration),
    Weight(FontWeight),
    Variant(FontVariant),
    Style(FontStyle),
}

/// Quotation marks. Which character they become depends on the elements around
/// them that have quotation marks as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quote {
    /// Around an element of the style.
    Element,
    /// In the text of a reference.
    Text {
        /// The input has the inner marks of the language, or straight ones of
        /// the kind that comes second in its text.
        inner: bool,
        /// The same for text that stands in an element with quotation marks.
        nested_inner: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// The start of a piece of text. Punctuation that this piece shares with
    /// the one before it is merged.
    Seam {
        /// The piece is an affix or a delimiter.
        affix: bool,
    },
    Open(Look),
    /// Markup in a reference. Within text that already has this look it does
    /// the opposite, so that the text still stands out.
    Toggle(Look),
    /// Markup in a reference that asks for no formatting at all.
    Plain,
    /// Text whose case must stay as it is.
    KeepCase,
    /// An address, which keeps its periods. If it is part of a link, it also
    /// keeps the case of its letters.
    Address(Option<Identifier>),
    /// A link. Its target follows from the address within it.
    Link,
    /// Comes with the number of the language.
    Quote(Quote, u8),
    /// The end of the last mark that is still open, except a quote.
    Close,
    /// The same for markup in a reference.
    CloseMarkup,
    CloseQuote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Position in the text.
    pub at: u32,
    pub kind: MarkKind,
}

#[derive(Debug, Default)]
pub struct Buffer {
    pub text: String,
    /// Sorted by position.
    pub marks: Vec<Mark>,
    /// The number of the language whose quotation marks new text gets.
    pub language: u8,
    scratch: rich::Scratch,
    /// Memory for changes of the case.
    pub changes: Changes,
}

/// A state of the buffer to which it can be cut back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub text: usize,
    pub marks: usize,
}

impl Buffer {
    pub fn clear(&mut self) {
        self.text.clear();
        self.marks.clear();
        self.language = 0;
    }

    pub fn place(&self) -> Place {
        Place {
            text: self.text.len(),
            marks: self.marks.len(),
        }
    }

    pub fn cut(&mut self, to: Place) {
        self.text.truncate(to.text);
        self.marks.truncate(to.marks);
    }

    /// Removes everything behind `from` except for this part, in which
    /// everything that is opened is closed again. Returns its new place.
    pub fn keep(&mut self, from: Place, part: Range<Place>) -> Range<Place> {
        let (start, end) = (part.start, part.end);
        let is_behind = from.text <= start.text && from.marks <= start.marks;
        if !is_behind
            || self.text.get(start.text..end.text).is_none()
            || end.marks > self.marks.len()
        {
            self.cut(from);
            return from..from;
        }
        self.cut(end);
        self.text.replace_range(from.text..start.text, "");
        self.marks.drain(from.marks..start.marks);
        for mark in self.marks.iter_mut().skip(from.marks) {
            mark.at = mark.at.saturating_sub(start.text as u32) + from.text as u32;
        }
        from..self.place()
    }

    /// Adds a part of another buffer.
    pub fn append(&mut self, other: &Buffer, part: Range<Place>) {
        let (start, end) = (part.start, part.end);
        let at = self.text.len() as u32;
        let marks = other.marks.get(start.marks..end.marks);
        self.marks
            .extend(marks.unwrap_or_default().iter().map(|mark| Mark {
                at: at + mark.at.saturating_sub(start.text as u32),
                kind: mark.kind,
            }));
        let text = other.text.get(start.text..end.text);
        self.text.push_str(text.unwrap_or_default());
    }

    /// Replaces a part in which everything that is opened is closed again.
    pub fn replace(&mut self, part: Range<Place>, text: &str) {
        let (start, end) = (part.start, part.end);
        if self.text.get(start.text..end.text).is_none() || end.marks > self.marks.len() {
            return;
        }
        self.text.replace_range(start.text..end.text, text);
        for mark in self.marks.iter_mut().skip(end.marks) {
            mark.at = mark.at.saturating_sub(end.text as u32) + (start.text + text.len()) as u32;
        }
        let seam = Mark {
            at: start.text as u32,
            kind: MarkKind::Seam { affix: false },
        };
        self.marks.splice(start.marks..end.marks, [seam]);
    }

    pub fn has_text_since(&self, place: Place) -> bool {
        self.text.len() > place.text
    }

    /// Whether there is more than prefixes, suffixes and delimiters.
    pub fn has_content_since(&self, place: Place) -> bool {
        let mut marks = self.marks.iter().skip(place.marks);
        marks.any(|mark| mark.kind == MarkKind::Seam { affix: false })
    }

    /// Removes the periods behind `from`, except in addresses and between
    /// digits, where they do not stand for an abbreviation.
    pub fn strip_periods(&mut self, from: Place) {
        let mut addresses = Vec::new();
        let mut address = None;
        for mark in self.marks.iter().skip(from.marks) {
            match mark.kind {
                // No other marks stand within it.
                MarkKind::Address(_) => address = Some(mark.at as usize),
                MarkKind::CloseMarkup => {
                    let start = address.take();
                    addresses.extend(start.map(|start| start..mark.at as usize));
                }
                _ => {}
            }
        }
        let mut addresses = addresses.into_iter().peekable();
        let old = self.text.split_off(from.text);
        let ends_in_digit = |text: &str| text.ends_with(|c: char| c.is_ascii_digit());
        let mut marks = self.marks.iter_mut().skip(from.marks).peekable();
        let (mut at, mut removed) = (from.text, 0);
        let mut behind = old.as_str();
        for part in old.split_inclusive('.') {
            behind = behind.get(part.len()..).unwrap_or_default();
            let mut kept = part.strip_suffix('.').unwrap_or(part);
            let period = at + kept.len();
            while addresses.next_if(|address| address.end <= period).is_some() {}
            let is_in_address = addresses.peek().is_some_and(|a| a.contains(&period));
            if is_in_address
                || ends_in_digit(kept) && behind.starts_with(|c: char| c.is_ascii_digit())
            {
                kept = part;
            }
            self.text.push_str(kept);
            // A mark behind the period belongs to the next part.
            while let Some(mark) = marks.next_if(|m| m.at as usize <= at + kept.len()) {
                mark.at -= removed;
            }
            at += part.len();
            removed += (part.len() - kept.len()) as u32;
        }
        marks.for_each(|mark| mark.at -= removed);
    }

    /// Puts the text from `start` to `end` in the left margin and the text
    /// behind it next to it, unless the style lays out blocks on its own.
    pub fn align_second_field(&mut self, start: Place, end: Place) {
        let is_block = |mark: &Mark| matches!(mark.kind, MarkKind::Open(Look::Display(_)));
        if self.marks.iter().any(is_block) {
            return;
        }
        let ends = self.place();
        let end = self.behind_punctuation(end);
        for (from, to, display) in [
            // From back to front, so that the places stay valid.
            (end, ends, Display::RightInline),
            (start, end, Display::LeftMargin),
        ] {
            if from.text < to.text && from.marks <= to.marks && to.marks <= self.marks.len() {
                let mark = |place: Place, kind| Mark {
                    at: place.text as u32,
                    kind,
                };
                self.marks.insert(to.marks, mark(to, MarkKind::Close));
                let open = MarkKind::Open(Look::Display(display));
                self.marks.insert(from.marks, mark(from, open));
            }
        }
    }

    /// Adds an address or an identifier. If it is linked, call `link` for the
    /// same place behind the end of its element.
    pub fn address(&mut self, text: &str, linked: Option<Identifier>) {
        self.mark(MarkKind::Address(linked));
        self.content(text);
        self.mark(MarkKind::CloseMarkup);
    }

    /// Makes a link of the address at `place`, together with the last `before`
    /// bytes of the prefix of its element.
    pub fn link(&mut self, place: Place, before: usize) {
        // Behind the prefix, the element opens its looks and quotation marks.
        let opened = self.marks.iter().take(place.marks).rev();
        let opened = opened.take_while(|mark| !matches!(mark.kind, MarkKind::Seam { .. }));
        let around = if before == 0 { 0 } else { opened.count() };
        // The address itself has three marks.
        let (start, end) = (place.marks - around, place.marks + 3 + around);
        let last = end.checked_sub(1).and_then(|last| self.marks.get(last));
        let Some(&Mark { at, .. }) = last else { return };
        let close = MarkKind::CloseMarkup;
        self.marks.insert(end, Mark { at, kind: close });
        let at = place.text.saturating_sub(before) as u32;
        let link = MarkKind::Link;
        self.marks.insert(start, Mark { at, kind: link });
    }

    /// The target of the link that opens with the mark at `index`.
    pub fn add_target(&self, index: usize, out: &mut String) {
        let mut marks = self.marks.iter().skip(index);
        while let Some(mark) = marks.next() {
            if let MarkKind::Address(Some(identifier)) = mark.kind {
                let end = marks.next().map_or(self.text.len(), |end| end.at as usize);
                let text = self.text.get(mark.at as usize..end);
                return identifier.target(text.unwrap_or_default(), out);
            }
        }
    }

    /// The first part that stands in the left margin, if there is one.
    pub fn left_margin(&self) -> Option<Range<Place>> {
        let margin = MarkKind::Open(Look::Display(Display::LeftMargin));
        let start = self.marks.iter().position(|mark| mark.kind == margin)?;
        let mut depth = 0;
        let mut marks = self.marks.iter().enumerate().skip(start);
        let (last, end) = marks.find(|(_, mark)| {
            match mark.kind {
                MarkKind::Seam { .. } => {}
                MarkKind::Close | MarkKind::CloseMarkup | MarkKind::CloseQuote => depth -= 1,
                _ => depth += 1,
            }
            depth == 0
        })?;
        let start = Place {
            text: self.marks.get(start)?.at as usize,
            marks: start,
        };
        let end = Place {
            text: end.at as usize,
            marks: last + 1,
        };
        Some(start..end)
    }

    /// The place behind the punctuation mark with which an affix starts here.
    fn behind_punctuation(&self, place: Place) -> Place {
        let seam = Mark {
            at: place.text as u32,
            kind: MarkKind::Seam { affix: true },
        };
        let text = self.text.get(place.text..).unwrap_or_default();
        if self.marks.get(place.marks) != Some(&seam)
            || !text.starts_with(['.', ',', ';', ':', '!', '?'])
        {
            return place;
        }
        Place {
            text: place.text + 1,
            marks: place.marks + 1,
        }
    }

    /// Adds the suffix of the layout. If the text ends with a block, it belongs
    /// to this block instead of starting a new line.
    pub fn layout_suffix(&mut self, suffix: &str) {
        let mut depth = 0;
        let last = self.marks.iter().rev().find(|mark| {
            match mark.kind {
                MarkKind::Close | MarkKind::CloseMarkup => depth += 1,
                MarkKind::Seam { .. } | MarkKind::Quote(..) | MarkKind::CloseQuote => {}
                _ => depth -= 1,
            }
            depth <= 0
        });
        let is_block = |mark: &Mark| matches!(mark.kind, MarkKind::Open(Look::Display(_)));
        let continues = last.is_some_and(is_block)
            && self
                .marks
                .pop_if(|mark| mark.kind == MarkKind::Close)
                .is_some();
        self.affix(suffix);
        if continues {
            self.mark(MarkKind::Close);
        }
    }

    /// Whether a closing quotation mark stands at the end.
    pub fn ends_with_quote(&self) -> bool {
        let at_end = |mark: &&Mark| mark.at as usize == self.text.len();
        let mut last = self.marks.iter().rev().take_while(at_end);
        last.any(|mark| mark.kind == MarkKind::CloseQuote)
    }

    /// Removes spaces at the end.
    pub fn trim_end(&mut self) {
        let length = self.text.trim_end_matches(' ').len();
        self.text.truncate(length);
        for mark in self.marks.iter_mut().rev() {
            if mark.at as usize <= length {
                break;
            }
            mark.at = length as u32;
        }
    }

    /// Removes spaces at the start.
    pub fn trim_start(&mut self) {
        let count = self.text.len() - self.text.trim_start_matches(' ').len();
        if count > 0 {
            self.text.replace_range(..count, "");
            for mark in &mut self.marks {
                mark.at = mark.at.saturating_sub(count as u32);
            }
        }
    }

    pub fn mark(&mut self, kind: MarkKind) {
        // The limit on the size of the output is far below 4 GiB.
        let at = self.text.len() as u32;
        self.marks.push(Mark { at, kind });
    }

    /// Adds a prefix, suffix or delimiter of a style. It is plain text.
    pub fn affix(&mut self, text: &str) {
        if !text.is_empty() {
            self.mark(MarkKind::Seam { affix: true });
            self.text.push_str(text);
        }
    }

    /// Adds text as it is.
    pub fn content(&mut self, text: &str) {
        if !text.is_empty() {
            self.mark(MarkKind::Seam { affix: false });
            self.text.push_str(text);
        }
    }

    /// Opens everything that an element asks for, the outermost first, and
    /// adds its prefix. Blocks contain the affixes of their element, all other
    /// looks do not.
    pub fn open(&mut self, format: &Format, prefix: &str) {
        if format.is_plain() {
            self.affix(prefix);
            return;
        }
        if let Some(display) = format.display {
            self.mark(MarkKind::Open(Look::Display(display)));
        }
        self.affix(prefix);
        if format.quotes {
            self.mark(MarkKind::Quote(Quote::Element, self.language));
        }
        for look in looks(format).into_iter().flatten() {
            self.mark(MarkKind::Open(look));
        }
    }

    /// Ends what `open` began and adds the suffix.
    pub fn close(&mut self, format: &Format, suffix: &str) {
        if format.is_plain() {
            self.affix(suffix);
            return;
        }
        for _ in looks(format).into_iter().flatten() {
            self.mark(MarkKind::Close);
        }
        if format.quotes {
            self.mark(MarkKind::CloseQuote);
        }
        self.affix(suffix);
        if format.display.is_some() {
            self.mark(MarkKind::Close);
        }
    }
}

fn looks(format: &Format) -> [Option<Look>; 5] {
    [
        format.vertical_align.map(Look::Align),
        format.text_decoration.map(Look::Decoration),
        format.font_weight.map(Look::Weight),
        format.font_variant.map(Look::Variant),
        format.font_style.map(Look::Style),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_a_part() {
        let mut buffer = Buffer::default();
        buffer.content("a");
        let start = buffer.place();
        buffer.mark(MarkKind::KeepCase);
        buffer.content("long");
        buffer.mark(MarkKind::Close);
        let end = buffer.place();
        buffer.content("b");
        buffer.replace(start..end, "é");
        assert_eq!(buffer.text, "aéb");
        let marks: Vec<u32> = buffer.marks.iter().map(|m| m.at).collect();
        assert_eq!(marks, [0, 1, 3]);
    }

    #[test]
    fn strips_periods() {
        let mut buffer = Buffer::default();
        buffer.content("a.");
        let from = buffer.place();
        for text in [".é.", "b", "..", ".c"] {
            buffer.content(text);
        }
        buffer.strip_periods(from);
        assert_eq!(buffer.text, "a.ébc");
        let marks: Vec<u32> = buffer.marks.iter().map(|m| m.at).collect();
        assert_eq!(marks, [0, 2, 4, 5, 5]);
    }
}
