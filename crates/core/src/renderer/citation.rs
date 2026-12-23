//! Puts cites together to a citation: groups those with the same names,
//! collapses groups and ranges of numbers, and adds the delimiters.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{Cite, Part, Renderer};
use crate::error::Result;
use crate::options::Collapse;
use crate::output::{Buffer, Place};
use crate::style::Layout;

/// A cite whose text stands in the list of rendered cites.
#[derive(Clone, Copy, Debug)]
struct Piece<'c, 'a> {
    cite: &'c Cite<'a>,
    /// With the affixes of the user, and without them.
    all: (Place, Place),
    own: (Place, Place),
    names: (Place, Place),
    /// Equal for cites that belong together.
    group: usize,
}

/// How a cite is joined to the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Joint {
    /// Another group begins. The one before is collapsed or not.
    Group { after_collapsed: bool },
    /// The names are the same.
    Member,
    /// The end of a range of numbers.
    Range,
}

impl<'a> Renderer<'a> {
    /// Renders one citation. The result is empty if the style has nothing to
    /// show for any of the references.
    pub fn citation(&mut self, cites: &[Cite]) -> Result<String> {
        let style = self.setup.style;
        let Some(layout) = style.citation.layouts.last() else {
            return Ok(String::new());
        };
        self.cites.clear();
        let mut pieces = Vec::with_capacity(cites.len());
        for cite in cites {
            let is_first = pieces.is_empty();
            pieces.extend(self.piece(cite, layout, is_first, false)?);
        }
        if pieces.is_empty() {
            return Ok(String::new());
        }
        self.group(&mut pieces);

        self.start(layout);
        let collapse = style.citation_options.collapse;
        let mut before: Option<Piece> = None;
        // Whether the current group has cites without names.
        let mut is_collapsed = false;
        let mut rest = pieces.as_slice();
        while let [piece, behind @ ..] = rest {
            rest = behind;
            let mut piece = *piece;
            let is_member = before.is_some_and(|before| before.group == piece.group);
            let joint = if is_member {
                Joint::Member
            } else {
                Joint::Group {
                    after_collapsed: std::mem::take(&mut is_collapsed),
                }
            };
            if is_member && collapse.is_some_and(Collapse::is_by_year) {
                is_collapsed = true;
                match self.piece(piece.cite, layout, false, true)? {
                    Some(shorter) => {
                        piece = Piece {
                            group: piece.group,
                            ..shorter
                        }
                    }
                    // Nothing is left that the reader does not know already.
                    None => continue,
                }
            }
            self.add(before.as_ref(), joint, &piece, layout);
            before = Some(piece);
            if collapse == Some(Collapse::CitationNumber) {
                let more = self.range(&piece, rest);
                if let Some(last) = more.checked_sub(1).and_then(|last| rest.get(last)) {
                    self.add(before.as_ref(), Joint::Range, last, layout);
                    before = Some(*last);
                    rest = rest.get(more..).unwrap_or_default();
                }
            }
        }
        Ok(self.finish(layout, true))
    }

    /// Renders one cite with the affixes of the user. The result is `None` if
    /// there is no text.
    fn piece<'c, 'r>(
        &mut self,
        cite: &'c Cite<'r>,
        layout: &Layout,
        is_first: bool,
        without_names: bool,
    ) -> Result<Option<Piece<'c, 'r>>> {
        // The output functions of the renderer write to its buffer.
        std::mem::swap(&mut self.cites, &mut self.buffer);
        let result = self.write_piece(cite, layout, is_first, without_names);
        std::mem::swap(&mut self.cites, &mut self.buffer);
        result
    }

    fn write_piece<'c, 'r>(
        &mut self,
        cite: &'c Cite<'r>,
        layout: &Layout,
        is_first: bool,
        without_names: bool,
    ) -> Result<Option<Piece<'c, 'r>>> {
        let start = self.buffer.place();
        self.affix(cite.prefix)?;
        if needs_space_behind(cite.prefix) {
            self.buffer.affix(" ");
        }
        let prefix = cite.prefix.trim_end();
        let starts_sentence = if prefix.is_empty() {
            is_first
        } else {
            // A single word is more likely an abbreviation such as "cf.".
            prefix.ends_with(['.', '!', '?']) && prefix.contains(' ')
        };
        let own = self.buffer.place();
        let part = Part::Cite {
            capitalize: starts_sentence && self.setup.style.uses_notes(),
            without_names,
        };
        self.item(cite, layout, part)?;
        let end = self.buffer.place();
        let names = self.memory.names();
        if needs_space_before(cite.suffix) {
            self.buffer.affix(" ");
        }
        self.affix(cite.suffix)?;
        // An affix alone says nothing if only the names were left out.
        let from = if without_names { own } else { start };
        if !self.buffer.has_text_since(from) {
            self.buffer.cut(start);
            return Ok(None);
        }
        Ok(Some(Piece {
            cite,
            all: (start, self.buffer.place()),
            own: (own, end),
            names: (names.start, names.end),
            group: 0,
        }))
    }

    /// Finds the cites with the same names. In the text they are moved behind
    /// the first one of them.
    fn group(&self, pieces: &mut [Piece]) {
        let style = self.setup.style;
        let options = &style.citation_options;
        let is_wanted = options.cite_group_delimiter.is_some()
            || options.collapse.is_some_and(Collapse::is_by_year);
        let mut known = BTreeMap::new();
        for (index, piece) in pieces.iter_mut().enumerate() {
            let names = text(&self.cites, piece.names);
            piece.group = if is_wanted && !names.is_empty() {
                *known.entry(names).or_insert(index)
            } else {
                index
            };
        }
        if is_wanted && !style.uses_notes() {
            pieces.sort_by_key(|piece| piece.group);
        }
    }

    /// Adds a cite with the delimiter in front of it.
    fn add(&mut self, before: Option<&Piece>, joint: Joint, piece: &Piece, layout: &Layout) {
        let style = self.setup.style;
        let options = &style.citation_options;
        let after_collapse = options.after_collapse_delimiter;
        if let Some(before) = before {
            let has_locator = !before.cite.locator.is_empty();
            let delimiter = match joint {
                Joint::Range => "–",
                Joint::Member => {
                    let after_locator = after_collapse.filter(|_| has_locator);
                    match after_locator.or(options.cite_group_delimiter) {
                        Some(delimiter) => style.strings.get(delimiter),
                        None if style.uses_notes() => style.strings.get(layout.delimiter),
                        None => ", ",
                    }
                }
                Joint::Group { after_collapsed } => {
                    let special = after_collapse.filter(|_| after_collapsed);
                    style.strings.get(special.unwrap_or(layout.delimiter))
                }
            };
            self.buffer
                .affix(delimiter_between(before.cite, piece.cite, delimiter));
        }
        self.buffer.append(&self.cites, piece.all.0..piece.all.1);
    }

    /// The number of cites in `rest` that form a range of citation numbers
    /// with `first`. Only the number may differ, and two numbers are no range.
    fn range(&self, first: &Piece, rest: &[Piece]) -> usize {
        let around = |piece: &Piece| {
            let number = piece.cite.number.to_string();
            text(&self.cites, piece.own).split_once(number.as_str())
        };
        let is_plain = |cite: &Cite| cite.locator.is_empty() && cite.suffix.is_empty();
        let expected = around(first);
        if expected.is_none() || !is_plain(first.cite) {
            return 0;
        }
        let continues = |(number, piece): &(u32, &Piece)| {
            let cite = piece.cite;
            cite.number == *number
                && is_plain(cite)
                && cite.prefix.is_empty()
                && around(piece) == expected
        };
        let numbers = first.cite.number.saturating_add(1)..;
        let count = numbers.zip(rest).take_while(continues).count();
        if count < 2 { 0 } else { count }
    }
}

fn text(buffer: &Buffer, (start, end): (Place, Place)) -> &str {
    let range: Range<usize> = start.text..end.text;
    buffer.text.get(range).unwrap_or_default()
}

/// Users continue a sentence with affixes such as ", and ". Then the delimiter
/// of the style would be one too many.
fn delimiter_between<'a>(before: &Cite, cite: &Cite, delimiter: &'a str) -> &'a str {
    if cite.prefix.starts_with([',', ';', ':', '.', '!', '?']) {
        ""
    } else if before.suffix.ends_with([',', ';']) {
        " "
    } else {
        delimiter
    }
}

fn needs_space_behind(prefix: &str) -> bool {
    let last = prefix.chars().next_back();
    last.is_some_and(|c| c.is_alphanumeric() || ".,:;!?)]>”’\"'".contains(c))
}

fn needs_space_before(suffix: &str) -> bool {
    let first = suffix.chars().next();
    first.is_some_and(|c| c.is_alphanumeric() || "([<“‘\"".contains(c))
}

#[cfg(test)]
mod tests;
