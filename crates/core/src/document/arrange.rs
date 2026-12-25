//! Numbers and sorts the references of a document.

use std::cmp::Ordering;

use super::{Authors, Document, Placed, Room, Source, Standing, source_at};
use crate::error::Result;
use crate::options::{SortBy, SortKey};
use crate::render::sort::Sorter;
use crate::renderer::{self, Renderer};
use crate::sorting::{sort_by, sort_by_key, sort_numbers};
use crate::style::Section;
use crate::vocab::Variable;

impl Source {
    /// The standing of a cite about whose place nothing is known.
    pub(super) fn standing(&self) -> Standing {
        Standing {
            in_container: self.in_container,
            ..Standing::FIRST
        }
    }

    pub(super) fn cite(&self) -> renderer::Cite<'_> {
        renderer::Cite {
            number: self.number,
            detail: self.detail.as_deref(),
            standing: self.standing(),
            container: self.container,
            section: self.section(),
            ..renderer::Cite::new(&self.reference)
        }
    }

    /// Renders the first sort keys as far as they are missing. `index` tells
    /// whether they are for citations (0) or for the bibliography (1).
    fn add_keys(
        &mut self,
        (renderer, section): (&mut Renderer, &Section),
        (index, count): (usize, usize),
        room: &mut Room,
    ) -> Result<()> {
        let known = self.keys.get(index).and_then(Option::as_ref);
        if known.map_or(0, |keys| keys.count()) >= count {
            return Ok(());
        }
        let mut keys = self.keys.get_mut(index).and_then(Option::take);
        let own = keys.get_or_insert_default();
        let size = own.len();
        let added = renderer.add_keys(own, count, (section, index == 1), &self.cite());
        added.map_err(|e| e.within("reference", self.reference.id()))?;
        room.add(own.len() - size)?;
        if let Some(slot) = self.keys.get_mut(index) {
            *slot = keys;
        }
        Ok(())
    }
}

/// CSL-M: how references are divided among the entries of the bibliography.
#[derive(Default)]
pub(super) struct Entries {
    pub listed: Vec<u32>,
    /// References that share the entry of another one, which comes second.
    pub shared: Vec<(u32, u32)>,
    excluded: Vec<u32>,
}

impl Document<'_> {
    /// Finds the references that are cited or listed, in the order in which
    /// they appear, and numbers them.
    pub(super) fn find_cited(&mut self) -> Vec<u32> {
        for source in self.sources.iter_mut().flatten() {
            source.number = 0;
        }
        let mut order = Vec::with_capacity(self.order.len());
        let cited = self.citations.iter().flat_map(|c| &c.cites);
        for &place in cited.map(|cite| &cite.source).chain(&self.uncited) {
            if let Some(Some(source)) = self.sources.get_mut(place as usize)
                && source.number == 0
            {
                order.push(place);
                source.number = order.len() as u32;
            }
        }
        order
    }

    /// Sorts the references by the bibliography and numbers them again.
    /// Returns those with an entry, unless all have one.
    pub(super) fn arrange(
        &mut self,
        order: &mut Vec<u32>,
        room: &mut Room,
    ) -> Result<Option<Vec<u32>>> {
        for source in self.sources.iter().flatten() {
            room.add(source.keys.iter().flatten().map(|keys| keys.len()).sum())?;
        }
        if let Some(section) = &self.style.bibliography
            && !section.sort.is_empty()
        {
            let has_number = self.renderer.setup.needs.bibliography_keys.citation_number;
            // Compared without a text, so the keys stay valid but not the ranks.
            let is_number = |key: &SortKey| key.by == SortBy::Variable(Variable::CitationNumber);
            let is_by_number = has_number || section.sort.iter().any(is_number);
            for source in self.sources.iter_mut().flatten() {
                if source.number == 0 || is_by_number {
                    source.rank = None;
                }
                if source.number != 0 && has_number {
                    source.keys[1] = None;
                }
            }
            self.sort(order, section, room)?;
        }
        let entries = self.style.csl_m.then(|| self.entries(order));
        match &entries {
            Some(entries) => {
                // The numbers of the entries should have no gaps.
                let numbered = entries.listed.iter().chain(&entries.excluded);
                (1..)
                    .zip(numbered)
                    .for_each(|(n, &p)| self.set_number(p, n));
                for &(place, first) in &entries.shared {
                    let first = source_at(&self.sources, first);
                    let number = first.map_or(0, |source| source.number);
                    self.set_number(place, number);
                }
            }
            None => (1..).zip(&*order).for_each(|(n, &p)| self.set_number(p, n)),
        }
        for placed in &self.citations {
            add_cite_keys(
                &mut self.sources,
                (&mut self.renderer, &self.style.citation),
                placed,
                room,
            )?;
        }
        Ok(entries.map(|entries| entries.listed))
    }

    fn set_number(&mut self, place: u32, number: u32) {
        if let Some(Some(source)) = self.sources.get_mut(place as usize) {
            source.number = number;
            if self.renderer.setup.needs.citation_keys.citation_number {
                source.keys[0] = None;
            }
        }
    }

    /// CSL-M: finds the references with an entry in the bibliography.
    fn entries(&mut self, order: &[u32]) -> Entries {
        let options = &self.style.csl_m_options;
        let fields = self.style.strings.get(options.exclude_with_fields);
        let fields = fields.split_ascii_whitespace().filter_map(Variable::parse);
        let fields: Vec<Variable> = fields.collect();
        let has_entry = |&place: &u32| {
            source_at(&self.sources, place).is_some_and(|Source { reference, .. }| {
                let item_type = reference.item_type;
                !item_type.is_some_and(|t| options.exclude_types.contains(t))
                    && !fields.iter().any(|&v| reference.field(v).is_some())
            })
        };
        let (mut all, excluded): (Vec<u32>, Vec<u32>) = order.iter().copied().partition(has_entry);
        let candidates = all.len();
        // They still count for the containers.
        all.extend_from_slice(&excluded);
        let firsts = self.find_containers(&all);
        let mut entries = Entries {
            excluded,
            ..Entries::default()
        };
        for (&place, first) in all.iter().zip(firsts).take(candidates) {
            match first {
                Some(first) => entries.shared.push((place, first)),
                None => entries.listed.push(place),
            }
        }
        self.find_series(&mut entries);
        entries
    }
}

impl Document<'_> {
    /// Sorts the bibliography. Rendering keys and comparing them by the rules of
    /// a language are slow. So a key is only rendered where all keys before it
    /// are equal, and references that have a rank from the last time are not
    /// compared again.
    fn sort(&mut self, order: &mut Vec<u32>, section: &Section, room: &mut Room) -> Result<()> {
        // The rank and the position of the first citation, as one number.
        let mut known: Vec<u64> = Vec::with_capacity(order.len());
        let mut new = Vec::new();
        for (index, &place) in (0..).zip(&*order) {
            match self.rank(place) {
                Some(rank) => known.push(u64::from(rank) << 32 | index),
                None => new.push(place),
            }
        }
        known.sort_unstable();
        let place = |key: u64| order.get(key as u32 as usize).copied();
        let known: Vec<u32> = known.into_iter().filter_map(place).collect();
        self.sort_new(&mut new, section, room)?;

        order.clear();
        let mut rest = known.as_slice();
        for place in new {
            let mut result = Ok(());
            let count = rest.partition_point(|&other| {
                match self.compare((other, place), section, room) {
                    // The number is the position of the first citation.
                    Ok(Ordering::Equal) => self.number(other) < self.number(place),
                    Ok(order) => order.is_lt(),
                    Err(e) => {
                        result = Err(e);
                        false
                    }
                }
            });
            result?;
            let (before, behind) = rest.split_at_checked(count).unwrap_or_default();
            order.extend_from_slice(before);
            order.push(place);
            rest = behind;
        }
        order.extend_from_slice(rest);

        let mut ranks = Vec::with_capacity(order.len());
        let mut rank = 0;
        let mut before = None;
        for &place in &*order {
            if let Some(before) = before
                && self.compare((before, place), section, room)?.is_ne()
            {
                rank += 1;
            }
            ranks.push(rank);
            before = Some(place);
        }
        for (&place, rank) in order.iter().zip(ranks) {
            if let Some(Some(source)) = self.sources.get_mut(place as usize) {
                source.rank = Some(rank);
            }
        }
        Ok(())
    }

    /// Sorts references without a rank, which are in the order of their first
    /// citations, by one key after the other.
    fn sort_new(&mut self, new: &mut [u32], section: &Section, room: &mut Room) -> Result<()> {
        // References that are equal in so many keys.
        let mut open = vec![(0..new.len(), 0)];
        while let Some((range, index)) = open.pop() {
            let Some(equal) = new.get_mut(range.clone()).filter(|equal| equal.len() > 1) else {
                continue;
            };
            if index >= section.sort.len() {
                continue;
            }
            for &place in &*equal {
                self.add_keys(place, index + 1, section, room)?;
            }
            let compare = |a: u32, b: u32| self.compare_by(a, b, section, index);
            sort_numbers(equal, &compare);
            let mut start = range.start;
            for part in equal.chunk_by(|&a, &b| compare(a, b).is_eq()) {
                let end = start + part.len();
                if part.len() > 1 {
                    open.push((start..end, index + 1));
                }
                start = end;
            }
        }
        Ok(())
    }

    /// Compares two references by their ranks or else by their keys.
    fn compare(
        &mut self,
        (a, b): (u32, u32),
        section: &Section,
        room: &mut Room,
    ) -> Result<Ordering> {
        if let (Some(a), Some(b)) = (self.rank(a), self.rank(b)) {
            return Ok(a.cmp(&b));
        }
        for index in 0..section.sort.len() {
            self.add_keys(a, index + 1, section, room)?;
            self.add_keys(b, index + 1, section, room)?;
            let order = self.compare_by(a, b, section, index);
            if order.is_ne() {
                return Ok(order);
            }
        }
        Ok(Ordering::Equal)
    }

    /// Compares two references by the key with this index.
    fn compare_by(&self, a: u32, b: u32, section: &Section, index: usize) -> Ordering {
        let keys = |place| {
            let source = source_at(&self.sources, place)?;
            Some((source.keys[1].as_deref()?, source.number))
        };
        let both = keys(a).zip(keys(b));
        both.map_or(Ordering::Equal, |(a, b)| {
            self.sorter.compare_by(&section.sort, index, a, b)
        })
    }

    fn add_keys(
        &mut self,
        place: u32,
        count: usize,
        section: &Section,
        room: &mut Room,
    ) -> Result<()> {
        match self.sources.get_mut(place as usize) {
            Some(Some(source)) => source.add_keys((&mut self.renderer, section), (1, count), room),
            _ => Ok(()),
        }
    }

    fn rank(&self, place: u32) -> Option<u32> {
        source_at(&self.sources, place)?.rank
    }

    fn number(&self, place: u32) -> u32 {
        source_at(&self.sources, place).map_or(0, |source| source.number)
    }
}

/// Renders the sort keys that a citation needs. One with a single cite needs
/// none, and most citations are of this kind.
pub(super) fn add_cite_keys(
    sources: &mut [Option<Source>],
    (renderer, section): (&mut Renderer, &Section),
    placed: &Placed,
    room: &mut Room,
) -> Result<()> {
    if let [_, _, ..] = placed.cites[..] {
        for cite in &placed.cites {
            if let Some(Some(source)) = sources.get_mut(cite.source as usize) {
                source.add_keys((renderer, section), (0, section.sort.len()), room)?;
            }
        }
    }
    Ok(())
}

/// Puts the cites of a citation into `out`, in the order of the style.
pub(super) fn cites<'s>(
    (section, needs_near): (&Section, bool),
    sources: &'s [Option<Source>],
    sorter: &Sorter,
    placed: &'s Placed,
    out: &mut Vec<renderer::Cite<'s>>,
) {
    out.clear();
    out.extend(placed.cites.iter().filter_map(|known| {
        let [locator, locator_extra, prefix, suffix] = known.texts();
        let source = source_at(sources, known.source)?;
        Some(renderer::Cite {
            source: known.source,
            work: source.law.unwrap_or(known.source),
            locator,
            label: known.label,
            locator_extra,
            prefix,
            suffix,
            authors: known.authors(),
            ..source.cite()
        })
    }));
    if out.len() > 1 && !section.sort.is_empty() {
        let keys = |cite: &renderer::Cite| {
            let keys = source_at(sources, cite.source)?.keys[0].as_deref()?;
            Some((keys, cite.number))
        };
        sort_by(out, |a, b| {
            let both = keys(a).zip(keys(b));
            both.map_or(Ordering::Equal, |(a, b)| {
                sorter.compare(&section.sort, a, b)
            })
        });
    }
    if out.iter().any(|cite| cite.authors == Authors::Only) {
        // Names stand outside of the affixes of the style, so they come first.
        // The cites without names belong to them.
        sort_by_key(out, |cite| match cite.authors {
            Authors::Only => 0,
            Authors::Hidden => 1,
            Authors::Shown => 2,
        });
    }
    if needs_near {
        let (_, others) = renderer::split_names_mut(out);
        add_near(others);
    }
}

/// CSL-M: finds the cites that belong to a series. The first one names the
/// others. If a reference comes again, another series begins.
pub(super) fn add_near(cites: &mut [renderer::Cite]) {
    let mut first: Option<renderer::Cite> = None;
    let mut before: Option<&mut renderer::Cite> = None;
    for cite in cites {
        if let Some(before) = before {
            let belongs = |first: &renderer::Cite| {
                ![first.source, before.source].contains(&cite.source)
                    && first.reference.names_as_related(cite.reference)
            };
            cite.near.before = Some(before.reference);
            cite.near.follows = first.as_ref().is_some_and(belongs);
            before.near.after = cite.near.follows.then_some(cite.reference);
        }
        if !cite.near.follows {
            first = Some(*cite);
        }
        before = Some(cite);
    }
}
