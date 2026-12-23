//! Numbers that stand for texts.

use std::collections::BTreeMap;

/// Equal texts have equal numbers. Every edit compares the cites and the names
/// of the whole document, which is much faster with numbers.
#[derive(Debug, Default)]
pub struct Texts {
    /// A search tree gives hostile input no way to cause collisions.
    ids: BTreeMap<Box<str>, u32>,
    /// The size of all texts, and what it was after they were rendered anew.
    bytes: usize,
    needed: usize,
}

/// The size of texts that may be out of use.
const MOST_UNUSED_BYTES: usize = 4 << 20;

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
        self.bytes += text.len();
        self.ids.insert(text.into(), id);
        id
    }

    /// All numbers are smaller than this.
    pub fn count(&self) -> usize {
        self.ids.len() + 1
    }

    /// Whether many of the texts must be out of use, because the document has
    /// not become longer to the same extent. If it has, the only cost is that
    /// they are rendered once more.
    pub fn are_too_long(&self) -> bool {
        self.bytes > 2 * self.needed + MOST_UNUSED_BYTES
    }

    /// Notes that all texts are in use.
    pub fn set_needed(&mut self) {
        self.needed = self.bytes;
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn clear(&mut self) {
        self.ids.clear();
        self.bytes = 0;
    }
}
