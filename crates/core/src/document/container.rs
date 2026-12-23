//! CSL-M: references that have their container in common, such as chapters of
//! one book or sections of one statute.

use std::collections::HashMap;

use super::{Document, source_at};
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

/// What must be the same for two references from one container.
#[derive(PartialEq, Eq, Hash)]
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
        let (name, texts, dates) = if is_law(item_type) {
            let title = text(Variable::Title);
            let texts = [
                container,
                title,
                text(Variable::Jurisdiction),
                text(Variable::Volume),
                text(Variable::Genre),
            ];
            let dates = [Variable::Issued, Variable::OriginalDate].map(date);
            (title, texts, dates)
        } else if tracked.contains(item_type) {
            let (publisher, edition) = (text(Variable::Publisher), text(Variable::Edition));
            (
                container,
                [container, publisher, edition, "", ""],
                [None; 2],
            )
        } else {
            return None;
        };
        (!name.is_empty()).then_some(Key {
            item_type,
            texts,
            dates,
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
        let mut containers: HashMap<Key, (u32, u32)> = HashMap::new();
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
            let shares = item_type.is_some_and(is_law) || is(options.consolidate_containers);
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
