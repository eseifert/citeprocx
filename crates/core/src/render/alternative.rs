//! CSL-M: `cs:alternative`, which adds a translation or a reprint to a cite.

use std::ops::Range;

use super::{FrameKind, Item, Memory, Walker};
use crate::document::Standing;
use crate::error::Result;
use crate::strings::Sym;
use crate::style::{Layout, Node};

impl<'a> Walker<'a> {
    /// The layout for the alternative of the reference, if it has one, and the
    /// number of its language.
    fn alternative_layout(&self) -> Option<(&'a Layout, u8)> {
        let (setup, item) = (self.setup, self.item);
        // It belongs to the same work, so it tells no works apart.
        if item.is_compared || item.sort.is_some() {
            return None;
        }
        let section = if item.in_bibliography {
            setup.style.bibliography.as_ref()?
        } else {
            &setup.style.citation
        };
        setup.layout(section, item.reference.alternative()?)
    }

    pub(super) fn alternative(&mut self, index: u32, node: &Node, children: Range<u32>) {
        if self.in_alternative {
            return;
        }
        if let Some((_, language)) = self.alternative_layout() {
            self.in_alternative = true;
            // The outer frame has the look and the inner one the children.
            self.group(index, node, 0..0, Sym::default());
            self.transparent(FrameKind::Alternative, index, children);
            self.speak(language);
        }
    }

    /// Renders the alternative with the layout for its own language.
    pub(super) fn alternative_text(&mut self, node: &Node) -> Result<()> {
        let layout = self.alternative_layout().filter(|_| self.in_alternative);
        let (Some((layout, language)), Some(reference)) =
            (layout, self.item.reference.alternative())
        else {
            return Ok(());
        };
        let item = Item {
            citation_number: self.item.citation_number,
            in_bibliography: self.item.in_bibliography,
            standing: self.item.standing.map(|_| Standing::FIRST),
            language,
            ..Item::new(reference)
        };
        let piece = self.begin(node);
        let before = self.out.language;
        let mut memory = Memory::default();
        // An alternative has no alternative itself, so this happens only once.
        let mut walker = Walker::new(self.setup, &item, &mut memory, self.out);
        walker.in_alternative = true;
        walker.work = self.work.clone();
        walker.run(layout.nodes.clone())?;
        self.work = walker.work;
        self.out.language = before;
        let has_text = self.end(node, piece);
        if let Some(frame) = self.memory.frames.last_mut() {
            frame.called = true;
            frame.valued |= has_text;
            frame.known |= has_text;
        }
        Ok(())
    }
}
