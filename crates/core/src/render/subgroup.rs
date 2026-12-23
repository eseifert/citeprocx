//! CSL-M: several publishers with a place for each of them.

use std::ops::Range;

use super::{BYTES_PER_STEP, FrameKind, Walker};
use crate::csl_m::Extra;
use crate::error::Result;
use crate::names::NameOptions;
use crate::strings::Sym;
use crate::style::{Kind, Node};
use crate::vocab::Variable;

impl Walker<'_> {
    /// Renders a group with a `subgroup-delimiter` for publishers such as
    /// "Knopf; Faber" in "New York; London". Returns whether it was one.
    pub(super) fn subgroups(
        &mut self,
        index: u32,
        node: &Node,
        children: &Range<u32>,
    ) -> Result<bool> {
        let style = self.setup.style;
        let (mut delimiter, mut options) = (None, NameOptions::default());
        for (_, extra) in style.extras(index) {
            match *extra {
                Extra::SubgroupDelimiter(sym) => delimiter = Some(style.strings.get(sym)),
                Extra::SubgroupDelimiterPrecedesLast(rule) => {
                    options.delimiter_precedes_last = Some(rule);
                }
                Extra::SubgroupAnd(and) => options.and = Some(and),
                _ => {}
            }
        }
        let children = children.start as usize..children.end as usize;
        let (Some(delimiter), Some([a, b])) = (delimiter, style.nodes.get(children)) else {
            return Ok(false);
        };
        let of = |node: &Node| match node.kind {
            Kind::Variable { variable, .. } => Some(variable),
            _ => None,
        };
        let (Some(first), Some(second)) = (of(a), of(b)) else {
            return Ok(false);
        };
        if !matches!(
            (first, second),
            (Variable::Publisher, Variable::PublisherPlace)
                | (Variable::PublisherPlace, Variable::Publisher)
        ) || [first, second].iter().any(|v| self.memory.used.contains(v))
        {
            return Ok(false);
        }
        let texts = [self.value(first), self.value(second)];
        self.charge(texts.iter().map(|text| text.len()).sum::<usize>() / BYTES_PER_STEP)?;
        let [count, other] = texts.map(|text| text.split(';').count());
        if count < 2 || count != other {
            return Ok(false);
        }
        let inner = match node.kind {
            Kind::Group { delimiter } => delimiter,
            _ => Sym::default(),
        };
        // The frame has no children, so it ends right after this.
        self.group(index, node, 0..0, inner);
        self.call(first, true);
        self.call(second, true);
        let pairs = texts[0].split(';').zip(texts[1].split(';'));
        for (number, (first, second)) in pairs.enumerate() {
            if number + 1 == count {
                self.delimit_last(&options, delimiter, count, false);
            } else if number > 0 {
                self.out.affix(delimiter);
            }
            let place = self.out.place();
            if let Some(frame) = self.memory.frames.last_mut()
                && frame.kind == FrameKind::Group
            {
                // The delimiter of the group stands within the pair.
                frame.first = place;
            }
            self.leaf(a, first.trim())?;
            self.leaf(b, second.trim())?;
        }
        Ok(true)
    }
}
