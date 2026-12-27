//! Renders references without any others around them.

use std::collections::BTreeMap;

use super::{Citation, Cite, Document, Placed, Room, Source, ambiguity, series};
use crate::error::{Result, quote};
use crate::reference::Reference;

/// A reference as it looks without any others. See [`Document::render_each`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rendered {
    /// A citation of the reference, without a locator.
    pub citation: String,
    /// The entry of the bibliography, or empty if the style has none.
    pub text: String,
    /// What stands in the left margin of the entry. See
    /// [`Entry::label`](crate::Entry::label).
    pub label: String,
}

/// Everything in a document that depends on its references.
#[derive(Default)]
struct Contents {
    sources: Vec<Option<Source>>,
    gaps: Vec<u32>,
    series: series::AllSeries,
    texts: ambiguity::Texts,
    forms: Vec<Vec<ambiguity::Form>>,
    ids: BTreeMap<Box<str>, u32>,
    citations: Vec<Placed>,
    uncited: Vec<u32>,
    order: Vec<u32>,
}

impl Document<'_> {
    /// Renders each reference as if it were the only one in a document that
    /// cites it once, for example for the results of a search.
    ///
    /// Only the style and the settings of this document count. It does not get
    /// the references, and those that it has make no difference. So each one
    /// has the number 1, and nothing tells works of the same authors apart.
    ///
    /// A reference that exceeds a limit gets an error in its place, and the
    /// others are rendered. [`Limits::average_render_steps`] is for all of them
    /// together, so when they have used it up, the rest gets errors. The whole
    /// call only fails if the texts exceed [`Limits::document_bytes`].
    ///
    /// [`Limits::average_render_steps`]: crate::Limits::average_render_steps
    /// [`Limits::document_bytes`]: crate::Limits::document_bytes
    pub fn render_each(
        &mut self,
        references: impl IntoIterator<Item = Reference>,
    ) -> Result<Vec<Result<Rendered>>> {
        let references: Vec<Reference> = references.into_iter().collect();
        self.renderer.allow(2 * references.len());
        let mut room = Room::new(&self.renderer.setup.limits);
        let own = self.exchange(Contents::default());
        let all = references.into_iter().map(|reference| {
            self.exchange(Contents::default());
            let id = reference.id().to_owned();
            let rendered = self.render_only(reference).map_err(|error| {
                let is_named = error.to_string().starts_with(&named(&id));
                if is_named {
                    error
                } else {
                    error.within("reference", &id)
                }
            });
            room.add(match &rendered {
                Ok(Rendered {
                    citation,
                    text,
                    label,
                }) => citation.len() + text.len() + label.len(),
                Err(error) => error.message().len(),
            })?;
            Ok(rendered)
        });
        let all = all.collect();
        self.exchange(own);
        all
    }

    /// Renders the first reference of a document that has nothing else.
    fn render_only(&mut self, reference: Reference) -> Result<Rendered> {
        let cites = vec![Cite::new(reference.id())];
        self.add_references([reference]);
        self.push_citation(Citation { cites, note: 0 })?;
        self.refresh()?;
        let entry = self.bibliography().next();
        let (text, label) = entry.map_or(("", ""), |entry| (entry.text, entry.label));
        Ok(Rendered {
            citation: self.citation(0).unwrap_or_default().to_owned(),
            text: text.to_owned(),
            label: label.to_owned(),
        })
    }

    fn exchange(&mut self, contents: Contents) -> Contents {
        use std::mem::replace;
        Contents {
            sources: replace(&mut self.sources, contents.sources),
            gaps: replace(&mut self.gaps, contents.gaps),
            series: replace(&mut self.series, contents.series),
            texts: replace(&mut self.texts, contents.texts),
            forms: replace(&mut self.forms, contents.forms),
            ids: replace(&mut self.ids, contents.ids),
            citations: replace(&mut self.citations, contents.citations),
            uncited: replace(&mut self.uncited, contents.uncited),
            order: replace(&mut self.order, contents.order),
        }
    }
}

fn named(id: &str) -> String {
    format!("reference {}", quote(id))
}
