//! Finds references whose cites look the same and gives them details that tell
//! them apart.

use std::collections::BTreeMap;

use super::{Document, source_at};
use crate::error::Result;
use crate::render::detail::{Detail, year_suffix};
use crate::renderer;

impl Document<'_> {
    /// Sets the details of all references in the bibliography, whose order is
    /// also the order of the letters behind the years.
    pub(super) fn disambiguate(&mut self, order: &[u32]) -> Result<()> {
        if !self.style.citation_options.disambiguate_add_year_suffix {
            return Ok(());
        }
        self.add_short_forms(order)?;
        let mut details = Vec::new();
        for set in self.ambiguous(order) {
            for (index, place) in set.into_iter().enumerate() {
                let detail = Detail {
                    year_suffix: year_suffix(index),
                };
                details.push((place, detail));
            }
        }
        for source in self.sources.iter_mut().flatten() {
            source.detail = Detail::default();
        }
        for (place, detail) in details {
            if let Some(Some(source)) = self.sources.get_mut(place as usize) {
                source.detail = detail;
            }
        }
        Ok(())
    }

    fn add_short_forms(&mut self, order: &[u32]) -> Result<()> {
        let has_number = self.renderer.setup.needs.citation.citation_number;
        for &place in order {
            let Some(Some(source)) = self.sources.get_mut(place as usize) else {
                continue;
            };
            if source.short_form.is_some() && !has_number {
                continue;
            }
            let cite = renderer::Cite {
                detail: None,
                ..source.cite()
            };
            let text = self.renderer.short_form(&cite);
            let text = text.map_err(|e| e.within("reference", source.reference.id()))?;
            source.short_form = Some(text.into());
        }
        Ok(())
    }

    /// The sets of references with the same short form.
    fn ambiguous(&self, order: &[u32]) -> Vec<Vec<u32>> {
        let mut sets: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for &place in order {
            let source = source_at(&self.sources, place);
            let text = source.and_then(|source| source.short_form.as_deref());
            if let Some(text) = text.filter(|text| !text.is_empty()) {
                sets.entry(text).or_default().push(place);
            }
        }
        sets.into_values().filter(|set| set.len() > 1).collect()
    }
}

#[cfg(test)]
mod tests;
