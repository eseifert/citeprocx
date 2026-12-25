//! Compares cites with those that stand before them.

use std::collections::HashMap;

use super::container::InContainer;
use crate::condition::Position;
use crate::number::labels;
use crate::renderer::{Cite, split_names_mut};
use crate::vocab::Term;

/// Where a cite stands in relation to earlier ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub position: Position,
    /// An earlier cite stands within the distance that the style sets.
    pub is_near: bool,
    /// The note with the first cite of the reference, or zero.
    pub first_note: u32,
    pub in_container: InContainer,
    /// CSL-M: the reference has other cites. Only set if the style asks for it.
    pub has_others: bool,
}

impl Standing {
    pub const FIRST: Self = Standing {
        position: Position::First,
        is_near: false,
        first_note: 0,
        in_container: InContainer {
            is_one_of_many: false,
            follows: false,
            first_note: 0,
        },
        has_others: false,
    };

    /// A cite in the style's shortest form that still names the reference.
    pub const REPEATED: Self = Standing {
        position: Position::Subsequent,
        is_near: true,
        ..Standing::FIRST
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
    /// CSL-M: the note with the first cite from each container.
    containers: HashMap<u32, u32>,
    before: Option<Before<'s>>,
}

/// What cites are compared by. A whole cite is much larger.
#[derive(Clone, Copy, Debug)]
pub struct Cited<'s> {
    pub work: u32,
    pub label: Term,
    pub locator: &'s str,
    pub locator_extra: &'s str,
    pub section: &'s str,
}

impl<'s> Cited<'s> {
    fn new(cite: &Cite<'s>) -> Self {
        Cited {
            work: cite.work,
            label: cite.label,
            locator: cite.locator,
            locator_extra: cite.locator_extra,
            section: cite.section,
        }
    }
}

/// The last citation.
#[derive(Clone, Copy, Debug)]
struct Before<'s> {
    note: u32,
    /// Its cite, if it has only one.
    only: Option<Cited<'s>>,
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
            containers: HashMap::new(),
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
        let (names, cites) = split_names_mut(cites);
        for cite in names {
            cite.standing.position = self.position_of_names(cite.work);
        }
        let Some(first) = cites.first() else {
            return;
        };
        let only = (cites.len() == 1).then(|| Cited::new(first));
        let near = self.near;
        let stream = self.stream(note);
        // The cite that stands directly in front of the next one.
        let mut last = stream.next(note, only);
        // The first cite of the series that ends with the last one.
        let mut start = last;
        for cite in cites {
            let in_container = cite.standing.in_container;
            cite.standing = stream.standing(note, near, [last, start], &Cited::new(cite));
            if let Some(container) = cite.container {
                let known = stream.containers.insert(container, note);
                // The first one stays.
                known.map(|first| stream.containers.insert(container, first));
                cite.standing.in_container = InContainer {
                    follows: known.is_some(),
                    first_note: known.unwrap_or(0),
                    ..in_container
                };
            }
            last = Some(Cited::new(cite));
            if !cite.near.follows {
                start = last;
            }
        }
    }

    /// The position of the next citation, if it is a single cite and nothing
    /// depends on its container.
    pub fn assign_only(&mut self, note: u32, cite: Cited<'s>) -> Standing {
        let near = self.near;
        let stream = self.stream(note);
        let last = stream.next(note, Some(cite));
        stream.standing(note, near, [last, None], &cite)
    }

    /// Names in the text are no cite for an "ibid.", but they can be short if
    /// the reference was cited before.
    fn position_of_names(&self, work: u32) -> Position {
        let mut streams = [&self.text, &self.notes].into_iter();
        let is_known = streams.any(|s| s.seen.get(work as usize).is_some_and(Option::is_some));
        if is_known {
            Position::Subsequent
        } else {
            Position::First
        }
    }

    fn stream(&mut self, note: u32) -> &mut Stream<'s> {
        if note == 0 {
            &mut self.text
        } else {
            &mut self.notes
        }
    }
}

impl<'s> Stream<'s> {
    /// Goes to the next citation, whose cite is `only` if it has a single one.
    /// Returns the cite of the last citation if it stands directly in front.
    fn next(&mut self, note: u32, only: Option<Cited<'s>>) -> Option<Cited<'s>> {
        let mut is_alone = true;
        let last = self.before.and_then(|before| {
            is_alone = before.note != note;
            let follows =
                !is_alone || (before.is_alone && note.checked_sub(before.note) <= Some(1));
            before.only.filter(|_| follows && note >= before.note)
        });
        self.before = Some(Before {
            note,
            only,
            is_alone,
        });
        last
    }

    /// Where a cite stands, except for its container.
    fn standing(
        &mut self,
        note: u32,
        near: u32,
        before: [Option<Cited>; 2],
        cite: &Cited,
    ) -> Standing {
        match self.seen.get_mut(cite.work as usize) {
            Some(Some(seen)) => {
                let distance = note.checked_sub(seen.last);
                seen.last = note;
                Standing {
                    position: repeat(before, cite),
                    is_near: distance.is_some_and(|distance| distance <= near),
                    // The variable stands for a note before this one.
                    first_note: if seen.first == note { 0 } else { seen.first },
                    ..Standing::FIRST
                }
            }
            Some(seen) => {
                *seen = Some(Seen {
                    first: note,
                    last: note,
                });
                Standing::FIRST
            }
            None => Standing::FIRST,
        }
    }
}

/// The position of a cite whose reference was cited before.
fn repeat(before: [Option<Cited>; 2], cite: &Cited) -> Position {
    let mut before = before.into_iter().flatten();
    let Some(last) = before.find(|last| last.work == cite.work) else {
        return Position::Subsequent;
    };
    if last.locator_extra != cite.locator_extra {
        // "Ibid." would hide that the version is another one.
        Position::Subsequent
    } else if [last.section, last.locator] == [cite.section, cite.locator]
        && last.label == cite.label
    {
        Position::Ibid
    } else if cite.locator.is_empty() && cite.section.is_empty() {
        // A reader could not tell that the locator no longer applies.
        if last.locator.is_empty() && last.section.is_empty() {
            Position::Ibid
        } else {
            Position::Subsequent
        }
    } else {
        Position::IbidWithLocator
    }
}

/// Takes the label off a locator such as "vol. 3".
pub(super) fn split_locator<'l>(locator: &'l str, label: &str, csl_m: bool) -> (Term, &'l str) {
    let (own, rest) = labels::split_first(locator, csl_m);
    let given = || Term::locator(label.trim()).unwrap_or(Term::Page);
    (own.unwrap_or_else(given), rest)
}

#[cfg(test)]
mod tests;
