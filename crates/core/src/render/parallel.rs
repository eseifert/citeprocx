//! CSL-M: groups that a cite leaves out because the cite next to it shows the
//! same.
//!
//! Lawyers cite one decision from several reports at once, as in "Smith v.
//! Noakes, 222 U.S. 200, 333 L.Ed. 300 (1965)". The references of such a series
//! name each other. Without a series, a group can still be left out if it
//! repeats the cite in front.

use super::{BYTES_PER_STEP, Memory, Walker};
use crate::csl_m::Extra;
use crate::error::Result;
use crate::reference::Reference;
use crate::strings::Sym;
use crate::vocab::Variable;

/// The cites next to the current one in the same citation.
#[derive(Clone, Copy, Debug, Default)]
pub struct Near<'a> {
    pub before: Option<&'a Reference>,
    /// The cite in front belongs to the same series.
    pub follows: bool,
    /// The next cite of the same series.
    pub after: Option<&'a Reference>,
}

impl Near<'_> {
    pub fn is_in_series(&self) -> bool {
        self.follows || self.after.is_some()
    }
}

/// What the cites of a series pass on, and what stands between them.
#[derive(Debug, Default)]
pub struct Series {
    /// These variables are compared with the cite in front from now on, even if
    /// the style wants the last cite to show them.
    moved: Vec<Variable>,
    /// Replaces the delimiter in front of the cite.
    pub delimiter: Option<Sym>,
}

impl Memory {
    /// Prepares for a cite of a citation.
    pub fn start_cite(&mut self, near: &Near) {
        self.series.delimiter = None;
        if !near.follows {
            self.series.moved.clear();
        }
    }
}

impl Walker<'_> {
    /// Whether the cite does not show this group.
    pub(super) fn is_left_out(&mut self, node: u32) -> Result<bool> {
        let near = self.item.near;
        if near.before.is_none() && near.after.is_none() {
            return Ok(false);
        }
        let style = self.setup.style;
        let in_series = near.is_in_series();
        let is_first = |(_, extra): &(u32, Extra)| matches!(extra, Extra::ParallelFirst(_));
        let has_first = style.extras(node).iter().any(is_first);
        let (mut is_left_out, mut always, mut if_left_out) = (false, None, None);
        for (_, extra) in style.extras(node) {
            match *extra {
                Extra::ParallelFirst(list) if near.follows => {
                    is_left_out |= self.repeats(list, near.before, near.before)?;
                }
                // Otherwise no cite would show it.
                Extra::ParallelLast(list) if in_series && !has_first => {
                    let before = near.before.filter(|_| near.follows);
                    is_left_out |= self.repeats(list, near.after, before)?;
                }
                Extra::NoRepeat(list) if !in_series => {
                    is_left_out |= self.repeats(list, near.before, near.before)?;
                }
                Extra::ParallelDelimiterOverride(delimiter) => always = Some(delimiter),
                Extra::ParallelDelimiterOverrideOnSuppress(delimiter) => {
                    if_left_out = Some(delimiter);
                }
                _ => {}
            }
        }
        // The attributes of one group can stand in any order.
        for (_, extra) in style.extras(node) {
            if let (Extra::ParallelLastToFirst(list), true) = (extra, in_series) {
                for variable in variables(style.strings.get(*list)) {
                    self.charge(1 + self.memory.series.moved.len() / BYTES_PER_STEP)?;
                    if !self.memory.series.moved.contains(&variable) {
                        self.memory.series.moved.push(variable);
                    }
                }
            }
        }
        if is_left_out && if_left_out.is_some() {
            self.memory.series.delimiter = if_left_out;
        } else if is_left_out || near.follows {
            let delimiter = &mut self.memory.series.delimiter;
            *delimiter = delimiter.or(always);
        }
        Ok(is_left_out)
    }

    /// Whether all variables of a list have the same value in another
    /// reference, and at least one has a value. Moved variables are compared
    /// with `before`.
    fn repeats(
        &mut self,
        list: Sym,
        other: Option<&Reference>,
        before: Option<&Reference>,
    ) -> Result<bool> {
        let reference = self.item.reference;
        let mut has_value = false;
        for variable in variables(self.setup.style.strings.get(list)) {
            self.charge(1 + reference.size() / BYTES_PER_STEP)?;
            let is_moved = self.memory.series.moved.contains(&variable);
            let Some(other) = (if is_moved { before } else { other }) else {
                return Ok(false);
            };
            match reference.has_same(other, variable) {
                Some(true) => has_value = true,
                Some(false) => return Ok(false),
                None => {}
            }
        }
        Ok(has_value)
    }
}

fn variables(list: &str) -> impl Iterator<Item = Variable> {
    list.split_ascii_whitespace().filter_map(Variable::parse)
}
