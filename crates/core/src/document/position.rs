//! Compares cites with those that stand before them.

use crate::condition::Position;
use crate::renderer::Cite;
use crate::vocab::Term;

/// Where a cite stands in relation to earlier ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub position: Position,
    /// An earlier cite stands within the distance that the style sets.
    pub is_near: bool,
    /// The note with the first cite of the reference, or zero.
    pub first_note: u32,
}

impl Standing {
    pub const FIRST: Self = Standing {
        position: Position::First,
        is_near: false,
        first_note: 0,
    };

    /// A cite in the style's shortest form that still names the reference.
    pub const REPEATED: Self = Standing {
        position: Position::Subsequent,
        is_near: true,
        first_note: 0,
    };
}

/// The notes with the first and the last cite of a reference so far.
#[derive(Clone, Copy, Debug)]
struct Seen {
    first: u32,
    last: u32,
}

/// The citations of the text or of the notes. Each of these two has positions
/// of its own, because readers do not look into the notes for an "ibid." in
/// the text.
#[derive(Debug)]
struct Stream<'s> {
    seen: Vec<Option<Seen>>,
    before: Option<Before<'s>>,
}

/// The last citation.
#[derive(Clone, Copy, Debug)]
struct Before<'s> {
    note: u32,
    /// Its cite, if it has only one.
    only: Option<Cite<'s>>,
    /// Its note has no other citation.
    is_alone: bool,
}

/// Walks through a document from start to end.
#[derive(Debug)]
pub struct Tracker<'s> {
    near: u32,
    text: Stream<'s>,
    notes: Stream<'s>,
}

impl<'s> Tracker<'s> {
    /// `count` is the number of places for references.
    pub fn new(count: usize, near_note_distance: u16) -> Self {
        let stream = || Stream {
            seen: vec![None; count],
            before: None,
        };
        Tracker {
            near: near_note_distance.into(),
            text: stream(),
            notes: stream(),
        }
    }

    /// Sets the positions of the cites of the next citation.
    pub fn assign(&mut self, note: u32, cites: &mut [Cite<'s>]) {
        let stream = if note == 0 {
            &mut self.text
        } else {
            &mut self.notes
        };
        let Some(first) = cites.first() else {
            return;
        };
        let mut is_alone = true;
        // The cite that stands directly in front of the next one.
        let mut last = stream.before.and_then(|before| {
            is_alone = before.note != note;
            let follows =
                !is_alone || (before.is_alone && note.checked_sub(before.note) <= Some(1));
            before.only.filter(|_| follows && note >= before.note)
        });
        let only = (cites.len() == 1).then_some(*first);
        for cite in cites {
            let Some(seen) = stream.seen.get_mut(cite.source as usize) else {
                continue;
            };
            cite.standing = match seen {
                None => {
                    *seen = Some(Seen {
                        first: note,
                        last: note,
                    });
                    Standing::FIRST
                }
                Some(seen) => {
                    let distance = note.checked_sub(seen.last);
                    seen.last = note;
                    Standing {
                        position: repeat(last.as_ref(), cite),
                        is_near: distance.is_some_and(|distance| distance <= self.near),
                        first_note: seen.first,
                    }
                }
            };
            last = Some(*cite);
        }
        stream.before = Some(Before {
            note,
            only,
            is_alone,
        });
    }
}

/// The position of a cite whose reference was cited before.
fn repeat(last: Option<&Cite>, cite: &Cite) -> Position {
    let Some(last) = last.filter(|last| last.source == cite.source) else {
        return Position::Subsequent;
    };
    if last.locator == cite.locator && last.label == cite.label {
        Position::Ibid
    } else if cite.locator.is_empty() {
        // A reader could not tell that the locator no longer applies.
        if last.locator.is_empty() {
            Position::Ibid
        } else {
            Position::Subsequent
        }
    } else {
        Position::IbidWithLocator
    }
}

/// Takes the label off a locator such as "vol. 3".
pub(super) fn split_locator<'l>(locator: &'l str, label: &str) -> (Term, &'l str) {
    let locator = locator.trim();
    let default = || Term::locator(label.trim()).unwrap_or(Term::Page);
    let Some((label, rest)) = locator.split_once(". ") else {
        return (default(), locator);
    };
    let term = match label {
        "app" => Term::Appendix,
        "art" => Term::ArticleLocator,
        "bk" => Term::Book,
        "ch" => Term::Chapter,
        "col" => Term::Column,
        "fig" => Term::Figure,
        "fol" => Term::Folio,
        "l" => Term::Line,
        "n" => Term::Note,
        "no" => Term::Issue,
        "op" => Term::Opus,
        "p" | "pp" => Term::Page,
        "para" => Term::Paragraph,
        "pt" => Term::Part,
        "r" => Term::Rule,
        "sec" => Term::Section,
        "supp" => Term::Supplement,
        "sv" => Term::SubVerbo,
        "tbl" => Term::Table,
        "tit" => Term::TitleLocator,
        "vol" => Term::Volume,
        "vrs" => Term::Verse,
        _ => return (default(), locator),
    };
    (term, rest.trim_start())
}

#[cfg(test)]
mod tests;
