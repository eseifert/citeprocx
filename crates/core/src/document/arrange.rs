//! Numbers and sorts the references of a document.

use std::mem;

use super::position::split_locator;
use super::{Document, Placed, Source, source_at};
use crate::error::Result;
use crate::render::sort::{Keys, Sorter};
use crate::renderer::{self, Renderer};
use crate::style::{Section, Style};

impl Source {
    pub(super) fn cite(&self) -> renderer::Cite<'_> {
        renderer::Cite {
            number: self.number,
            detail: Some(&self.detail),
            ..renderer::Cite::new(&self.reference)
        }
    }

    /// Renders sort keys that are missing. `index` tells whether they are for
    /// citations (0) or for the bibliography (1).
    fn add_keys(&mut self, renderer: &mut Renderer, section: &Section, index: usize) -> Result<()> {
        if section.sort.is_empty() || self.keys.get(index).is_none_or(Option::is_some) {
            return Ok(());
        }
        let keys = renderer.keys(section, &self.cite(), index == 1);
        let keys = keys.map_err(|e| e.within("reference", self.reference.id()))?;
        if let Some(known) = self.keys.get_mut(index) {
            *known = Some(keys);
        }
        Ok(())
    }
}

impl Document<'_> {
    /// Finds the references that belong to the bibliography, numbers them and
    /// returns them in order.
    pub(super) fn arrange(&mut self) -> Result<Vec<u32>> {
        for source in self.sources.iter_mut().flatten() {
            source.number = 0;
        }
        let mut order = Vec::with_capacity(self.order.len());
        let cited = self.citations.iter().flat_map(|c| &c.sources);
        for &place in cited.chain(&self.uncited) {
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
            for &place in &order {
                if let Some(Some(source)) = self.sources.get_mut(place as usize) {
                    if self.renderer.setup.needs.bibliography_keys.citation_number {
                        source.keys[1] = None;
                    }
                    source.add_keys(&mut self.renderer, section, 1)?;
                }
            }
            // Most edits leave the order as it was, and it takes few
            // comparisons to sort a list that is almost sorted already.
            let mut is_new = vec![false; self.sources.len()];
            let set = |is_new: &mut Vec<bool>, place: u32, value| {
                is_new
                    .get_mut(place as usize)
                    .map(|known| mem::replace(known, value))
            };
            for &place in &order {
                set(&mut is_new, place, true);
            }
            let mut sorted: Vec<u32> = self.order.clone();
            sorted.retain(|&place| set(&mut is_new, place, false) == Some(true));
            order.retain(|&place| set(&mut is_new, place, false) == Some(true));
            sorted.append(&mut order);
            order = sorted;

            let (sources, sorter) = (&self.sources, &self.sorter);
            let key = |place: u32| {
                let source = source_at(sources, place)?;
                Some((source.keys[1].as_ref()?, source.number))
            };
            order.sort_by(|&a, &b| match (key(a), key(b)) {
                // The number is the position of the first citation.
                (Some(a), Some(b)) => {
                    let by_keys = sorter.compare(&section.sort, a, b);
                    by_keys.then(a.1.cmp(&b.1))
                }
                _ => std::cmp::Ordering::Equal,
            });
        }
        for (number, &place) in (1..).zip(&order) {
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
                &mut self.renderer,
                &self.style.citation,
                placed,
            )?;
        }
        Ok(order)
    }
}

/// Renders the sort keys that a citation needs. One with a single cite needs
/// none, and most citations are of this kind.
pub(super) fn add_cite_keys(
    sources: &mut [Option<Source>],
    renderer: &mut Renderer,
    section: &Section,
    placed: &Placed,
) -> Result<()> {
    if let [_, _, ..] = placed.sources[..] {
        for &place in &placed.sources {
            if let Some(Some(source)) = sources.get_mut(place as usize) {
                source.add_keys(renderer, section, 0)?;
            }
        }
    }
    Ok(())
}

/// The cites of a citation in the order of the style.
pub(super) fn cites<'s>(
    style: &Style,
    sources: &'s [Option<Source>],
    sorter: &Sorter,
    placed: &'s Placed,
) -> Vec<renderer::Cite<'s>> {
    let all = placed.citation.cites.iter().zip(&placed.sources);
    let mut cites: Vec<(renderer::Cite, Option<&Keys>)> = all
        .filter_map(|(cite, &place)| {
            let source = source_at(sources, place)?;
            let (label, locator) = split_locator(&cite.locator, &cite.label);
            let all = renderer::Cite {
                source: place,
                locator,
                label,
                prefix: &cite.prefix,
                suffix: &cite.suffix,
                ..source.cite()
            };
            Some((all, source.keys[0].as_ref()))
        })
        .collect();
    let sort = &style.citation.sort;
    cites.sort_by(|a, b| match (a.1, b.1) {
        (Some(a_keys), Some(b_keys)) => {
            sorter.compare(sort, (a_keys, a.0.number), (b_keys, b.0.number))
        }
        _ => std::cmp::Ordering::Equal,
    });
    cites.into_iter().map(|(cite, _)| cite).collect()
}
