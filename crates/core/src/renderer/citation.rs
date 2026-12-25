//! Puts cites together to a citation: groups those with the same names,
//! collapses groups and ranges of numbers, and adds the delimiters.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{Cite, Part, Renderer};
use crate::document::Authors;
use crate::error::Result;
use crate::options::Collapse;
use crate::output::{Buffer, Place};
use crate::render::detail::suffix_number;
use crate::sorting::sort_by_key;
use crate::strings::Sym;
use crate::style::Layout;

/// A cite whose text stands in the list of rendered cites.
#[derive(Clone, Copy, Debug)]
struct Piece<'c, 'a> {
    cite: &'c Cite<'a>,
    /// The layout for the language of the reference.
    layout: &'c Layout,
    /// With the affixes of the user, and without them.
    all: (Place, Place),
    own: (Place, Place),
    names: (Place, Place),
    year_suffix: (Place, Place),
    /// CSL-M: replaces the delimiter behind the cite in front.
    delimiter: Option<Sym>,
    /// The number of the cite in the order of the citation.
    index: usize,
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
        self.cites.clear();
        self.buffer.clear();
        let count = cites.partition_point(|cite| cite.authors == Authors::Only);
        let (names, cites) = cites.split_at(count);
        self.names(names)?;
        let behind_names = self.buffer.place();
        let has_names = self.buffer.has_text_since(Place::default());
        let mut pieces = Vec::with_capacity(cites.len());
        for (index, cite) in cites.iter().enumerate() {
            let is_first = pieces.is_empty() && !has_names;
            // Cites belong together because of their names, also hidden ones.
            let piece = self.piece(cite, is_first, Authors::Shown)?;
            pieces.extend(piece.map(|piece| Piece { index, ..piece }));
        }
        self.group(&mut pieces);

        if has_names {
            self.buffer.affix(" ");
        }
        let Some(layout) = style.citation.layouts.last() else {
            return Ok(String::new());
        };
        self.start(layout);
        let collapse = style.citation_options.collapse;
        let mut before: Option<Piece> = None;
        // The same cite, but always with its names.
        let mut full_before: Option<Piece> = None;
        // Whether the current group has cites without names.
        let mut is_collapsed = false;
        let mut rest = pieces.as_slice();
        while let [piece, behind @ ..] = rest {
            rest = behind;
            let full = *piece;
            if let Some(before_it) = full_before.replace(full)
                && self.shares_year(&before_it, &full)
            {
                let options = &style.citation_options;
                let delimiter = options.year_suffix_delimiter;
                let delimiter = delimiter.or(options.cite_group_delimiter);
                let delimiter = delimiter.unwrap_or(before_it.layout.delimiter);
                let delimiter = style.strings.get(delimiter);
                self.add_suffix(&full, delimiter);
                is_collapsed = true;
                before = Some(full);
                self.add_range(&mut full_before, &mut before, &mut rest);
                continue;
            }
            let mut piece = full;
            let hides = piece.cite.authors == Authors::Hidden;
            let is_member = before.is_some_and(|before| before.group == piece.group);
            let joint = if is_member {
                Joint::Member
            } else {
                Joint::Group {
                    after_collapsed: std::mem::take(&mut is_collapsed),
                }
            };
            let in_series = piece.cite.near.is_in_series();
            let collapses = is_member && !in_series && collapse.is_some_and(Collapse::is_by_year);
            if collapses || hides {
                is_collapsed |= collapses;
                let is_first = before.is_none() && !has_names;
                match self.piece(piece.cite, is_first, Authors::Hidden)? {
                    Some(shorter) => {
                        piece = Piece {
                            group: piece.group,
                            index: piece.index,
                            ..shorter
                        }
                    }
                    // Nothing is left that the reader does not know already.
                    None => continue,
                }
            }
            self.add(before.as_ref(), joint, &piece);
            before = Some(piece);
            self.add_range(&mut full_before, &mut before, &mut rest);
        }
        match before {
            Some(last) => self.finish(layout, last.layout.suffix, true),
            None => {
                self.buffer.cut(behind_names);
                self.write();
            }
        }
        // The caller keeps the text, so it gets no more memory than it needs.
        Ok(self.written.as_str().to_owned())
    }

    /// Writes the names of cites that show nothing else.
    fn names(&mut self, cites: &[Cite]) -> Result<()> {
        for cite in cites {
            let Some(piece) = self.piece(cite, false, Authors::Only)? else {
                continue;
            };
            if self.buffer.has_text_since(Place::default()) {
                let delimiter = self.setup.style.strings.get(piece.layout.delimiter);
                self.buffer.affix(delimiter);
            }
            self.buffer.append(&self.cites, piece.all.0..piece.all.1);
        }
        Ok(())
    }

    /// Adds the end of a range that begins with the last cite, if there is one.
    fn add_range<'c, 'r>(
        &mut self,
        full_before: &mut Option<Piece<'c, 'r>>,
        before: &mut Option<Piece<'c, 'r>>,
        rest: &mut &[Piece<'c, 'r>],
    ) {
        let Some(first) = *full_before else {
            return;
        };
        let collapse = self.setup.style.citation_options.collapse;
        let is_numeric = collapse == Some(Collapse::CitationNumber);
        let count = match collapse {
            Some(Collapse::CitationNumber) => self.numbers(&first, rest),
            Some(Collapse::YearSuffixRanged) => self.suffixes(&first, rest),
            _ => 0,
        };
        // Two cites are no range.
        let Some(&last) = count.checked_sub(1).and_then(|last| rest.get(last)) else {
            return;
        };
        if count < 2 {
            return;
        }
        if is_numeric {
            self.add(before.as_ref(), Joint::Range, &last);
        } else {
            self.add_suffix(&last, "–");
        }
        *full_before = Some(last);
        *before = Some(last);
        *rest = rest.get(count..).unwrap_or_default();
    }

    /// Renders one cite with the affixes of the user. The result is `None` if
    /// there is no text.
    fn piece<'c, 'r>(
        &mut self,
        cite: &'c Cite<'r>,
        is_first: bool,
        authors: Authors,
    ) -> Result<Option<Piece<'c, 'r>>>
    where
        'a: 'c,
    {
        // The output functions of the renderer write to its buffer.
        std::mem::swap(&mut self.cites, &mut self.buffer);
        let result = self.write_piece(cite, is_first, authors);
        std::mem::swap(&mut self.cites, &mut self.buffer);
        result
    }

    fn write_piece<'c, 'r>(
        &mut self,
        cite: &'c Cite<'r>,
        is_first: bool,
        authors: Authors,
    ) -> Result<Option<Piece<'c, 'r>>>
    where
        'a: 'c,
    {
        let section = &self.setup.style.citation;
        let Some((layout, language)) = self.setup.layout(section, cite.reference) else {
            return Ok(None);
        };
        let start = self.buffer.place();
        self.affix(cite.prefix)?;
        if needs_space_behind(cite.prefix) {
            self.buffer.affix(" ");
        }
        let prefix = cite.prefix.trim_end();
        let prefix = prefix.trim_end_matches(['"', '”', '’', '»', '“', ')']);
        let starts_sentence = if prefix.is_empty() {
            is_first
        } else {
            // A single word is more likely an abbreviation such as "cf.".
            prefix.ends_with(['.', '!', '?']) && prefix.contains(' ')
        };
        let own = self.buffer.place();
        let part = Part::Cite {
            capitalize: starts_sentence && self.setup.style.uses_notes(),
            authors,
        };
        self.memory.start_cite(&cite.near);
        self.item(cite, (layout, language), part)?;
        let mut names = self.memory.names();
        if authors == Authors::Only {
            names = self.buffer.keep(own, names);
        }
        let end = self.buffer.place();
        let year_suffix = self.memory.year_suffix.clone();
        if needs_space_before(cite.suffix) {
            self.buffer.affix(" ");
        }
        let mut suffix = cite.suffix;
        if suffix.starts_with(['?', '!']) && self.buffer.ends_with_quote() {
            // This is a question of the user and no part of the title. Without
            // a seam, the sign does not move into the quotation marks.
            let (sign, rest) = suffix.split_at(1);
            self.buffer.text.push_str(sign);
            suffix = rest;
        }
        self.affix(suffix)?;
        // An affix alone says nothing if only the names were left out.
        let from = if authors == Authors::Shown {
            start
        } else {
            own
        };
        if !self.buffer.has_text_since(from) {
            self.buffer.cut(start);
            return Ok(None);
        }
        Ok(Some(Piece {
            cite,
            layout,
            all: (start, self.buffer.place()),
            own: (own, end),
            names: (names.start, names.end),
            year_suffix: (year_suffix.start, year_suffix.end),
            delimiter: self.memory.series.delimiter,
            index: 0,
            group: 0,
        }))
    }

    /// Finds the cites with the same names. In the text they are moved behind
    /// the first one of them.
    fn group(&self, pieces: &mut [Piece]) {
        let style = self.setup.style;
        let is_wanted = pieces.len() > 1 && style.groups_cites();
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
            sort_by_key(pieces, |piece| piece.group);
        }
    }

    /// Adds a cite with the delimiter in front of it.
    fn add(&mut self, before: Option<&Piece>, joint: Joint, piece: &Piece) {
        let style = self.setup.style;
        let options = &style.citation_options;
        let after_collapse = options.after_collapse_delimiter;
        if let Some(before) = before {
            let has_locator = self.shows_locator(before.cite);
            let delimiter = match joint {
                Joint::Range => "–",
                Joint::Member => {
                    let after_locator = after_collapse.filter(|_| has_locator);
                    match after_locator.or(options.cite_group_delimiter) {
                        Some(delimiter) => style.strings.get(delimiter),
                        None if style.uses_notes() => style.strings.get(before.layout.delimiter),
                        None => ", ",
                    }
                }
                Joint::Group { after_collapsed } => {
                    let special = after_collapse.filter(|_| after_collapsed);
                    style
                        .strings
                        .get(special.unwrap_or(before.layout.delimiter))
                }
            };
            // It only counts where nothing has come between the two.
            let own = piece.delimiter.filter(|_| before.index + 1 == piece.index);
            let delimiter = own.map_or(delimiter, |own| style.strings.get(own));
            self.buffer
                .affix(delimiter_between(before.cite, piece.cite, delimiter));
        }
        self.buffer.append(&self.cites, piece.all.0..piece.all.1);
    }

    /// Adds only the year suffix of a cite.
    fn add_suffix(&mut self, piece: &Piece, delimiter: &str) {
        self.buffer.affix(delimiter);
        let (start, end) = piece.year_suffix;
        self.buffer.append(&self.cites, start..end);
    }

    /// Whether two cites only differ in the letters behind the year, so that
    /// the second one does not need to show more than these.
    fn shares_year(&self, before: &Piece, piece: &Piece) -> bool {
        let collapse = self.setup.style.citation_options.collapse;
        if !matches!(
            collapse,
            Some(Collapse::YearSuffix | Collapse::YearSuffixRanged)
        ) {
            return false;
        }
        let year = |piece: &Piece| {
            let (start, end) = piece.year_suffix;
            let year = text(&self.cites, (piece.own.0, start));
            // Letters with something around them would look strange alone.
            let letters = piece.cite.detail.map_or("", |detail| &detail.year_suffix);
            let is_plain = !self.shows_locator(piece.cite)
                && year.ends_with(|c: char| c.is_ascii_digit())
                && text(&self.cites, (start, end)) == letters
                && text(&self.cites, (end, piece.own.1)).is_empty();
            (is_plain && !letters.is_empty()).then_some(year)
        };
        let has_affixes = !before.cite.suffix.is_empty()
            || !piece.cite.prefix.is_empty()
            || !piece.cite.suffix.is_empty();
        !has_affixes && year(before).is_some_and(|before| Some(before) == year(piece))
    }

    /// The number of cites in `rest` whose year suffixes continue the one of
    /// `first` without a gap.
    fn suffixes(&self, first: &Piece, rest: &[Piece]) -> usize {
        let number = |piece: &Piece| suffix_number(&piece.cite.detail?.year_suffix);
        let Some(start) = number(first) else {
            return 0;
        };
        let continues = |(expected, piece): &(usize, &Piece)| {
            number(piece) == Some(*expected) && self.shares_year(first, piece)
        };
        let numbers = start.saturating_add(1)..;
        numbers.zip(rest).take_while(continues).count()
    }

    /// Whether a cite has a locator that the style makes use of. Many numeric
    /// styles have no place for it.
    fn shows_locator(&self, cite: &Cite) -> bool {
        let style = self.setup.style;
        cite.has_locator() && (style.csl_m || self.setup.needs.citation.locator)
    }

    /// The number of cites in `rest` whose citation numbers continue the one
    /// of `first` without a gap. Only the number may differ.
    fn numbers(&self, first: &Piece, rest: &[Piece]) -> usize {
        let around = |piece: &Piece| {
            let number = piece.cite.number.to_string();
            text(&self.cites, piece.own).split_once(number.as_str())
        };
        let is_plain = |cite: &Cite| !self.shows_locator(cite) && cite.suffix.is_empty();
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
        numbers.zip(rest).take_while(continues).count()
    }
}

fn text(buffer: &Buffer, (start, end): (Place, Place)) -> &str {
    let range: Range<usize> = start.text..end.text;
    buffer.text.get(range).unwrap_or_default()
}

/// Users continue a sentence with affixes such as ", and ", or they end it and
/// begin the next one. Then the delimiter of the style would be one too many.
fn delimiter_between<'a>(before: &Cite, cite: &Cite, delimiter: &'a str) -> &'a str {
    if cite.prefix.starts_with([',', ';', ':', '.', '!', '?']) {
        ""
    } else if before.suffix.ends_with([',', ';'])
        || (before.suffix.ends_with('.')
            && cite.prefix.starts_with(char::is_uppercase)
            && matches!(delimiter.trim_end(), "," | ";"))
    {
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
