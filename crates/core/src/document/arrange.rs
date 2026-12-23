//! Numbers the references of a document.

use super::{Document, Placed, Source, source_at};
use crate::renderer;

impl Source {
    fn cite(&self) -> renderer::Cite<'_> {
        renderer::Cite {
            number: self.number,
            ..renderer::Cite::new(&self.reference)
        }
    }
}

impl Document<'_> {
    /// Finds the references that belong to the bibliography, numbers them and
    /// returns them in order.
    pub(super) fn arrange(&mut self) -> Vec<u32> {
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
        order
    }
}

pub(super) fn cites<'s>(
    sources: &'s [Option<Source>],
    placed: &'s Placed,
) -> Vec<renderer::Cite<'s>> {
    let all = placed.citation.cites.iter().zip(&placed.sources);
    all.filter_map(|(cite, &place)| {
        Some(renderer::Cite {
            locator: &cite.locator,
            label: &cite.label,
            prefix: &cite.prefix,
            suffix: &cite.suffix,
            ..source_at(sources, place)?.cite()
        })
    })
    .collect()
}
