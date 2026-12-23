//! Fields that the data has in several languages.

use super::Walker;
use crate::multilingual::Purpose;
use crate::vocab::Variable;

impl<'a> Walker<'a> {
    /// The text of a variable by which references are sorted.
    pub(super) fn sorted_text(&self, variable: Variable) -> &'a str {
        let reference = self.item.reference;
        let texts = reference.versions_of(variable);
        let wanted = self.setup.wanted.as_ref().filter(|_| !texts.is_empty());
        let found = wanted.and_then(|wanted| wanted.find(reference, texts, Purpose::Sorting));
        match found {
            Some(found) if !self.item.text(variable).is_empty() => reference.get(found.value),
            _ => self.item.text(variable),
        }
    }
}
