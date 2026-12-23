//! Numbers that stand for texts.

use std::collections::BTreeMap;

/// Equal texts have equal numbers. Every edit compares the cites and the names
/// of the whole document, which is much faster with numbers.
#[derive(Debug, Default)]
pub struct Texts {
    /// A search tree gives hostile input no way to cause collisions.
    ids: BTreeMap<Box<str>, u32>,
}

impl Texts {
    pub const EMPTY: u32 = 0;

    pub fn id(&mut self, text: &str) -> u32 {
        if text.is_empty() {
            return Self::EMPTY;
        }
        if let Some(&id) = self.ids.get(text) {
            return id;
        }
        // Four billion texts do not fit into memory.
        let id = self.count() as u32;
        self.ids.insert(text.into(), id);
        id
    }

    /// All numbers are smaller than this.
    pub fn count(&self) -> usize {
        self.ids.len() + 1
    }

    pub fn clear(&mut self) {
        self.ids.clear();
    }
}
