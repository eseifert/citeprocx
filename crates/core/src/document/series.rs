//! CSL-M: references that share an entry of the bibliography because they were
//! cited as a series, such as reports of one decision in several journals.

use std::collections::{HashMap, HashSet};

use super::arrange::{Entries, add_near};
use super::{Document, EntryInput, Source, source_at};
use crate::renderer;

/// The other members of each series, by the place of the first one.
#[derive(Debug, Default)]
pub struct AllSeries {
    now: HashMap<u32, Vec<u32>>,
    /// What the entries were made from.
    made_from: HashMap<u32, Vec<(u32, EntryInput)>>,
}

impl AllSeries {
    pub fn others(&self, first: u32) -> &[u32] {
        self.now.get(&first).map_or(&[], Vec::as_slice)
    }

    pub fn is_made_from(&self, first: u32, others: &[(u32, EntryInput)]) -> bool {
        let known = self.made_from.get(&first);
        known.map_or(&[][..], Vec::as_slice) == others
    }

    pub fn set_made_from(&mut self, first: u32, others: Vec<(u32, EntryInput)>) {
        if others.is_empty() {
            self.made_from.remove(&first);
        } else {
            self.made_from.insert(first, others);
        }
    }
}

impl Document<'_> {
    /// Moves references to the entry of the first one of their series. What
    /// counts is the first series that a reference belongs to. The first one
    /// of a series always keeps its own entry.
    pub(super) fn find_series(&mut self, entries: &mut Entries) {
        self.series.now.clear();
        if !self.renderer.setup.needs.series {
            return;
        }
        let listed: HashSet<u32> = entries.listed.iter().copied().collect();
        let mut moved = HashSet::new();
        let mut cites = Vec::new();
        for placed in self.citations.iter().filter(|c| c.cites.len() > 1) {
            cites.clear();
            cites.extend(placed.cites.iter().filter_map(|known| {
                Some(renderer::Cite {
                    source: known.source,
                    ..source_at(&self.sources, known.source)?.cite()
                })
            }));
            add_near(&mut cites);
            let mut first = None;
            for cite in &cites {
                let place = cite.source;
                if !cite.near.follows {
                    first = Some(place).filter(|p| listed.contains(p) && !moved.contains(p));
                } else if let Some(first) = first
                    && listed.contains(&place)
                    && !self.series.now.contains_key(&place)
                    && moved.insert(place)
                {
                    self.series.now.entry(first).or_default().push(place);
                    entries.shared.push((place, first));
                }
            }
        }
        entries.listed.retain(|place| !moved.contains(place));
    }
}

/// The cites for all members of a series.
pub(super) fn cites<'s>(
    sources: &'s [Option<Source>],
    first: u32,
    others: &[u32],
) -> Vec<renderer::Cite<'s>> {
    let places = [first].into_iter().chain(others.iter().copied());
    let mut cites: Vec<_> = places
        .filter_map(|place| {
            Some(renderer::Cite {
                source: place,
                ..source_at(sources, place)?.cite()
            })
        })
        .collect();
    add_near(&mut cites);
    cites
}
