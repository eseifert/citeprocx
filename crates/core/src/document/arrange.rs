//! Numbers and sorts the references of a document.

use std::cmp::Ordering;

use super::{Document, Placed, Room, Source, source_at};
use crate::error::Result;
use crate::options::SortKey;
use crate::render::sort::Sorter;
use crate::renderer::{self, Renderer};
use crate::style::Section;
use crate::vocab::Variable;

impl Source {
    pub(super) fn cite(&self) -> renderer::Cite<'_> {
        renderer::Cite {
            number: self.number,
            detail: self.detail.as_deref(),
            ..renderer::Cite::new(&self.reference)
        }
    }

    /// Renders sort keys that are missing. `index` tells whether they are for
    /// citations (0) or for the bibliography (1).
    fn add_keys(
        &mut self,
        (renderer, section): (&mut Renderer, &Section),
        index: usize,
        room: &mut Room,
    ) -> Result<()> {
        if section.sort.is_empty() || self.keys.get(index).is_none_or(Option::is_some) {
            return Ok(());
        }
        let keys = renderer.keys(section, &self.cite(), index == 1);
        let keys = keys.map_err(|e| e.within("reference", self.reference.id()))?;
        room.add(keys.len())?;
        if let Some(known) = self.keys.get_mut(index) {
            *known = Some(Box::new(keys));
        }
        Ok(())
    }
}

impl Document<'_> {
    /// Finds the references that are cited or listed, numbers them and returns
    /// them in the order of the bibliography. The second list has those with an
    /// entry, unless all have one.
    pub(super) fn arrange(&mut self, room: &mut Room) -> Result<(Vec<u32>, Option<Vec<u32>>)> {
        for source in self.sources.iter_mut().flatten() {
            source.number = 0;
            room.add(source.keys.iter().flatten().map(|keys| keys.len()).sum())?;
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
        if let Some(section) = &self.style.bibliography
            && !section.sort.is_empty()
        {
            let has_number = self.renderer.setup.needs.bibliography_keys.citation_number;
            for source in self.sources.iter_mut().flatten() {
                if source.number == 0 {
                    source.rank = None;
                } else if has_number {
                    source.keys[1] = None;
                    source.rank = None;
                }
            }
            for &place in &order {
                if let Some(Some(source)) = self.sources.get_mut(place as usize) {
                    source.add_keys((&mut self.renderer, section), 1, room)?;
                }
            }
            self.sort(&mut order, &section.sort);
        }
        let entries = self.entries(&order);
        // The others come last, so that the numbers of the entries have no gaps.
        let (listed, others) = match &entries {
            Some((listed, others)) => (listed, others.as_slice()),
            None => (&order, [].as_slice()),
        };
        for (number, &place) in (1..).zip(listed.iter().chain(others)) {
            if let Some(Some(source)) = self.sources.get_mut(place as usize) {
                source.number = number;
                if self.renderer.setup.needs.citation_keys.citation_number {
                    source.keys[0] = None;
                }
            }
        }
        for placed in &self.citations {
            add_cite_keys(
                &mut self.sources,
                (&mut self.renderer, &self.style.citation),
                placed,
                room,
            )?;
        }
        Ok((order, entries.map(|(entries, _)| entries)))
    }

    /// CSL-M: splits the references into those with an entry in the
    /// bibliography and those without.
    fn entries(&self, order: &[u32]) -> Option<(Vec<u32>, Vec<u32>)> {
        let options = &self.style.csl_m_options;
        if options.exclude_types.is_empty() && options.exclude_with_fields.is_empty() {
            return None;
        }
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
        Some(order.iter().copied().partition(has_entry))
    }
}

impl Document<'_> {
    /// Sorts the bibliography. Comparing texts by the rules of a language is
    /// slow, so it is only done for references that have no rank yet.
    fn sort(&mut self, order: &mut Vec<u32>, by: &[SortKey]) {
        let (sources, sorter) = (&self.sources, &self.sorter);
        let source = |place: u32| source_at(sources, place);
        let rank = |place: u32| source(place).and_then(|source| source.rank);
        let number = |place: u32| source(place).map_or(0, |source| source.number);
        let by_keys = |a: u32, b: u32| match (rank(a), rank(b)) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => {
                let keys = |place| Some((source(place)?.keys[1].as_deref()?, number(place)));
                let both = keys(a).zip(keys(b));
                both.map_or(Ordering::Equal, |(a, b)| sorter.compare(by, a, b))
            }
        };
        // The number is the position of the first citation.
        let compare = |a: u32, b: u32| by_keys(a, b).then(number(a).cmp(&number(b)));

        // The rank and the position of the first citation, as one number.
        let mut known: Vec<u64> = Vec::with_capacity(order.len());
        let mut new = Vec::new();
        for (index, &place) in (0..).zip(&*order) {
            match rank(place) {
                Some(rank) => known.push(u64::from(rank) << 32 | index),
                None => new.push(place),
            }
        }
        known.sort_unstable();
        let place = |key: u64| order.get(key as u32 as usize).copied();
        let known: Vec<u32> = known.into_iter().filter_map(place).collect();
        new.sort_by(|&a, &b| compare(a, b));

        order.clear();
        let mut rest = known.as_slice();
        for place in new {
            let count = rest.partition_point(|&other| compare(other, place).is_lt());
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
            if before.is_some_and(|before| by_keys(before, place).is_ne()) {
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
                source.add_keys((renderer, section), 0, room)?;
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
        Some(renderer::Cite {
            source: known.source,
            locator,
            label: known.label,
            locator_extra,
            prefix,
            suffix,
            ..source_at(sources, known.source)?.cite()
        })
    }));
    if out.len() > 1 && !section.sort.is_empty() {
        let keys = |cite: &renderer::Cite| {
            let keys = source_at(sources, cite.source)?.keys[0].as_deref()?;
            Some((keys, cite.number))
        };
        out.sort_by(|a, b| {
            let both = keys(a).zip(keys(b));
            both.map_or(Ordering::Equal, |(a, b)| {
                sorter.compare(&section.sort, a, b)
            })
        });
    }
    if needs_near {
        add_near(out);
    }
}

/// CSL-M: finds the cites that belong to a series. The first one names the
/// others. If a reference comes again, another series begins.
fn add_near(cites: &mut [renderer::Cite]) {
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
