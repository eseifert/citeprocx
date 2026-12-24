//! CSL-M: references that have their container in common, such as chapters of
//! one book or sections of one statute.

use std::collections::{BTreeMap, HashMap};

use super::{Document, Source, source_at};
use crate::csl_m::Options;
use crate::date::Date;
use crate::reference::Reference;
use crate::vocab::{ItemType, ItemTypes, Variable};

/// A reference among the others from its container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InContainer {
    /// Others are from the same container.
    pub is_one_of_many: bool,
    /// Another one stands before it.
    pub follows: bool,
    /// The note with the first cite from the container. Zero if the cite is the
    /// first one itself.
    pub first_note: u32,
}

impl Source {
    /// The section of a law, if the document has a CSL-M style.
    pub(super) fn section(&self) -> &str {
        self.law
            .map_or("", |_| self.reference.plain(Variable::Section).trim())
    }
}

/// What must be the same for two references from one container.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key<'r> {
    item_type: ItemType,
    texts: [&'r str; 5],
    dates: [Option<(Date, &'r str)>; 2],
}

/// The sections of a law always share an entry.
fn is_law(item_type: ItemType) -> bool {
    use ItemType::{Bill, Gazette, Legislation, Regulation, Treaty};
    matches!(
        item_type,
        Bill | Gazette | Legislation | Regulation | Treaty
    )
}

impl<'r> Key<'r> {
    fn new(reference: &'r Reference, tracked: ItemTypes) -> Option<Self> {
        let item_type = reference.item_type?;
        let text = |variable| reference.plain(variable);
        let date = |variable| {
            let field = reference.date(variable)?;
            Some((field.date, reference.get(field.literal)))
        };
        let container = text(Variable::ContainerTitle);
        if is_law(item_type) {
            let texts = [
                container,
                text(Variable::Title),
                text(Variable::Jurisdiction),
                text(Variable::Volume),
                text(Variable::Genre),
            ];
            return Some(Key {
                item_type,
                texts,
                dates: [Variable::Issued, Variable::OriginalDate].map(date),
            });
        }
        let (publisher, edition) = (text(Variable::Publisher), text(Variable::Edition));
        (tracked.contains(item_type) && !container.is_empty()).then_some(Key {
            item_type,
            texts: [container, publisher, edition, "", ""],
            dates: [None; 2],
        })
    }
}

impl Options {
    /// The types whose containers the style can ask for.
    pub fn tracked(&self) -> ItemTypes {
        self.track_containers.with(self.consolidate_containers)
    }
}

impl Document<'_> {
    /// Notes which references are from the same container. Returns the place of
    /// the one whose entry they share, or `None` for an entry of their own.
    pub(super) fn find_containers(&mut self, order: &[u32]) -> Vec<Option<u32>> {
        let options = &self.style.csl_m_options;
        let tracked = options.tracked();
        // The data chooses the keys, and WebAssembly has no random numbers with
        // which a hash map could protect itself against chosen collisions.
        let mut containers: BTreeMap<Key, (u32, u32)> = BTreeMap::new();
        let mut found = Vec::with_capacity(order.len());
        for &place in order {
            let reference = source_at(&self.sources, place).map(|source| &source.reference);
            let key = reference.and_then(|reference| Key::new(reference, tracked));
            found.push(key.map(|key| {
                let (first, count) = containers.entry(key).or_insert((place, 0));
                *count += 1;
                *first
            }));
        }
        let counts: HashMap<u32, u32> = containers.into_values().collect();
        let mut shared = Vec::with_capacity(order.len());
        for (&place, first) in order.iter().zip(found) {
            let Some(Some(source)) = self.sources.get_mut(place as usize) else {
                shared.push(None);
                continue;
            };
            let item_type = source.reference.item_type;
            let is = |types: ItemTypes| item_type.is_some_and(|t| types.contains(t));
            let is_law = item_type.is_some_and(is_law);
            source.law = first.filter(|_| is_law);
            // Laws without a title have entries of their own.
            let first =
                first.filter(|_| !is_law || !source.reference.plain(Variable::Title).is_empty());
            let shares = is_law || is(options.consolidate_containers);
            shared.push(first.filter(|&first| first != place && shares));
            source.container = first.filter(|_| is(tracked));
            let in_container = source.container.map(|first| InContainer {
                is_one_of_many: counts.get(&first).is_some_and(|&count| count > 1),
                follows: first != place,
                first_note: 0,
            });
            source.in_container = in_container.unwrap_or_default();
        }
        shared
    }
}
