//! The names of institutions in CSL-M, which can consist of several parts such
//! as a ministry and one of its departments.

use super::{BYTES_PER_STEP, Walker};
use crate::abbreviations::{Category, Command, split};
use crate::csl_m::{Institution, InstitutionParts};
use crate::error::Result;
use crate::names::{Affixed, NameOptions, Names};
use crate::reference::{Name, Reference};
use crate::vocab::{ItemType, Variable};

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

fn split_parts(text: &str) -> impl Iterator<Item = &str> {
    text.split('|')
        .map(str::trim)
        .filter(|part| !part.is_empty())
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
        let separator = institution.and_then(|i| i.part_separator.or(i.delimiter));
        let separator = separator.or(options.delimiter);
        let separator = separator.map_or(", ", |sym| self.setup.style.strings.get(sym));
        let Some(own) = institution else {
            let look = names.family.bare();
            return self.institution_parts(split_parts(text), (&look, false), separator);
        };
        let whole = |category| self.abbreviation(category, text);
        let short = match own.parts {
            InstitutionParts::Long if !own.is_short => None,
            InstitutionParts::Long => {
                let entire = whole(Category::InstitutionEntire);
                entire.or_else(|| whole(Category::InstitutionPart))
            }
            // Only parts can be left out.
            _ if own.stop_first > 0 && own.use_last.is_some() => None,
            _ => whole(Category::InstitutionPart),
        };
        let mut parts: Vec<&str> = split_parts(text).collect();
        self.charge(parts.len())?;
        // Without a short form the long one takes its place.
        let look = match own.parts {
            InstitutionParts::Short => {
                if short.is_none() {
                    let part = |part| self.abbreviation(Category::InstitutionPart, part);
                    let part = |long| split_parts(part(long).unwrap_or(long));
                    parts = parts.into_iter().flat_map(part).collect();
                }
                &own.short
            }
            _ if own.long_if_short && short.is_none() => &Affixed::default(),
            _ => &own.long,
        };
        let is_person = |name| literal(self.item.reference, name).is_none();
        if let Some((first, last)) = own.shown(list.iter().any(is_person)) {
            let start = own.stop_first.min(parts.len());
            let end = parts.len().saturating_sub(last);
            if last > 0 && end < start {
                // The rest is too short for `last`.
                parts.drain(first.min(start)..start);
            } else if first < end {
                parts.drain(first..end);
            }
        }
        if own.reverse_order {
            parts.reverse();
        }
        let long = parts.into_iter();
        // Parts without a short form stand in for it.
        let is_short = own.parts == InstitutionParts::Short;
        let Some(short) = short.map(split_parts) else {
            return self.institution_parts(long, (look, is_short), separator);
        };
        match own.parts {
            InstitutionParts::Short => self.institution_parts(short, (&own.short, true), separator),
            InstitutionParts::Long => self.institution_parts(short, (&own.long, true), separator),
            InstitutionParts::ShortLong => {
                self.institution_parts(short, (&own.short, true), separator)?;
                self.out.affix(" ");
                self.institution_parts(long, (look, is_short), separator)
            }
            InstitutionParts::LongShort => {
                self.institution_parts(long, (look, is_short), separator)?;
                self.out.affix(" ");
                self.institution_parts(short, (&own.short, true), separator)
            }
        }
    }

    fn institution_parts<'p>(
        &mut self,
        parts: impl Iterator<Item = &'p str>,
        (look, is_short): (&Affixed, bool),
        separator: &str,
    ) -> Result<()> {
        let mut is_first = true;
        for part in parts {
            let (command, part) = match self.setup.abbreviations {
                Some(_) => split(part),
                None => (Command::default(), part),
            };
            self.leave_out(command.superfluous);
            let rest = if is_short {
                self.without_repeated(part)?
            } else {
                None
            };
            let part = rest.as_deref().unwrap_or(part);
            if !part.is_empty() && !std::mem::take(&mut is_first) {
                self.out.affix(separator);
            }
            self.styled(look, part)?;
        }
        Ok(())
    }

    /// The part without the text that the short form of another variable has
    /// made superfluous, if it contains it. Long forms stay as they are.
    fn without_repeated(&mut self, part: &str) -> Result<Option<String>> {
        if self.repeated_here.is_empty() {
            return Ok(None);
        }
        self.charge(part.len() / BYTES_PER_STEP)?;
        let split = part.split_once(self.repeated_here);
        Ok(split.map(|(before, behind)| {
            let (before, behind) = (before.trim_end(), behind.trim_start());
            let space = if before.is_empty() || behind.is_empty() {
                ""
            } else {
                " "
            };
            [before, space, behind].concat()
        }))
    }

    /// The short form that stands for the authors and the title of a classic.
    pub(super) fn classic(&mut self, authors: &[Name]) -> Result<Option<&'a str>> {
        let reference = self.item.reference;
        if self.setup.abbreviations.is_none() || reference.item_type != Some(ItemType::Classic) {
            return Ok(None);
        }
        let mut key = String::new();
        for name in authors {
            let family = literal(reference, name).unwrap_or(reference.get(name.family));
            let given = reference.get(name.given);
            for text in [given, " ", family, ", "] {
                if text != " " || !given.is_empty() {
                    key.push_str(text);
                }
            }
        }
        key.push_str(self.read(Variable::Title));
        self.charge(key.len() / BYTES_PER_STEP)?;
        Ok(self.abbreviation(Category::Classic, &key))
    }
}
