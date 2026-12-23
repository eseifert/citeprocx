//! The names of institutions in CSL-M, which can consist of several parts such
//! as a ministry and one of its departments.

use super::Walker;
use crate::csl_m::{Institution, InstitutionParts};
use crate::error::Result;
use crate::names::{NameOptions, Names};
use crate::reference::{Name, Reference};

/// The name of an institution. Other names give `None`.
fn literal<'a>(reference: &'a Reference, name: &Name) -> Option<&'a str> {
    let literal = reference.get(name.literal);
    if !literal.is_empty() {
        return Some(literal);
    }
    name.is_institution
        .then(|| reference.get(name.family))
        .filter(|family| !family.is_empty())
}

impl<'a> Walker<'a> {
    /// The name of an institution and the look that the style has for it.
    pub(super) fn institution(
        &self,
        names: &Names,
        name: &Name,
    ) -> Option<(&'a str, Option<&'a Institution>)> {
        let style = self.setup.style;
        if !style.csl_m {
            return None;
        }
        let look = names.institution;
        let look = look.and_then(|index| style.institutions.get(index as usize));
        Some((literal(self.item.reference, name)?, look))
    }

    /// The options for the join in front of an institution that comes last.
    pub(super) fn institution_options(
        &self,
        institution: &Institution,
        options: &NameOptions,
    ) -> NameOptions {
        let own = institution.and.filter(|_| self.item.sort.is_none());
        let precedes = institution.delimiter_precedes_last;
        NameOptions {
            and: own.or(options.and),
            delimiter_precedes_last: precedes.or(options.delimiter_precedes_last),
            ..*options
        }
    }

    /// Writes the parts of a name that the style wants.
    pub(super) fn write_institution(
        &mut self,
        names: &Names,
        options: &NameOptions,
        list: &[Name],
        text: &str,
        institution: Option<&Institution>,
    ) -> Result<()> {
        let parts = text.split('|').map(str::trim);
        let mut parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        self.charge(parts.len())?;
        let is_person = |name| literal(self.item.reference, name).is_none();
        if let Some(institution) = institution {
            if let Some((first, last)) = institution.shown(list.iter().any(is_person)) {
                let end = parts.len().saturating_sub(last);
                if first < end {
                    parts.drain(first..end);
                }
            }
            if institution.reverse_order {
                parts.reverse();
            }
        }
        let separator = institution.and_then(|i| i.part_separator.or(i.delimiter));
        let separator = separator.or(options.delimiter);
        let separator = separator.map_or(", ", |sym| self.setup.style.strings.get(sym));
        // Without a short form the long one takes its place.
        let look = match institution {
            None => names.family,
            Some(own) if own.parts == InstitutionParts::Short => own.short,
            Some(own) if own.long_if_short => Default::default(),
            Some(own) => own.long,
        };
        for (i, part) in parts.into_iter().enumerate() {
            if i > 0 {
                self.out.affix(separator);
            }
            self.styled(&look, part)?;
        }
        Ok(())
    }
}
