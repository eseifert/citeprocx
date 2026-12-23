//! `cs:names`.

use super::Walker;
use crate::error::Result;
use crate::names::SortOrder;
use crate::names::{Affixed, And, DelimiterPrecedes, NameForm, NameOptions, Names};
use crate::options::DemoteParticle;
use crate::person::{Initials, Person, is_east_asian};
use crate::reference::{Field, Name};
use crate::style::Node;
use crate::vocab::{Term, TermForm};

/// How many names are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shown {
    first: usize,
    /// The list is cut off, so "et al." follows.
    is_cut: bool,
    /// The last name follows behind an ellipsis instead.
    last: bool,
}

impl Shown {
    fn new(count: usize, options: &NameOptions) -> Self {
        let get = |option: Option<u16>| option.map_or(0, usize::from);
        let (min, first) = (get(options.et_al_min), get(options.et_al_use_first));
        if min == 0 || options.et_al_use_first.is_none() || count < min || count <= first {
            return Shown {
                first: count,
                is_cut: false,
                last: false,
            };
        }
        Shown {
            first,
            is_cut: true,
            // An ellipsis must stand for at least one name.
            last: options.et_al_use_last == Some(true) && count >= first + 2,
        }
    }
}

impl<'a> Walker<'a> {
    /// Renders `cs:names`. Labels and substitutes follow.
    pub(super) fn names(&mut self, node: &Node, names: u32) -> Result<()> {
        let style = self.setup.style;
        let Some(names) = style.names.get(names as usize) else {
            return Ok(());
        };
        let options = &names.options[usize::from(self.item.in_bibliography)];
        let piece = self.begin(node);
        self.lists(names, options)?;
        self.end(node, piece);
        Ok(())
    }

    /// Renders all variables of a `cs:names`.
    fn lists(&mut self, names: &Names, options: &NameOptions) -> Result<()> {
        let style = self.setup.style;
        let reference = self.item.reference;
        let first = names.first_variable as usize;
        let variables = style.name_variables.get(first..);
        let variables = variables.and_then(|v| v.get(..names.variable_count as usize));
        let start = self.out.place();
        let delimiter = options.names_delimiter.unwrap_or_default();
        for &variable in variables.unwrap_or_default() {
            let list = match reference.field(variable) {
                Some(&Field::Names { first, count }) => reference.names(first, count),
                _ => &[],
            };
            if !self.call(variable, !list.is_empty()) {
                continue;
            }
            let before = self.out.place();
            if self.out.has_text_since(start) {
                self.out.affix(style.strings.get(delimiter));
            }
            let piece = self.out.place();
            let look = &names.name;
            self.out.open(&look.format, style.strings.get(look.prefix));
            let content = self.out.place();
            self.all_names(names, options, list)?;
            self.change(&look.format, content);
            self.out.close(&look.format, style.strings.get(look.suffix));
            if !self.out.has_text_since(piece) {
                self.out.cut(before);
            }
        }
        Ok(())
    }

    /// Adds text with a look of its own. Empty text leaves nothing behind.
    fn styled(&mut self, look: &Affixed, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let strings = &self.setup.style.strings;
        self.out.open(&look.format, strings.get(look.prefix));
        let content = self.out.place();
        self.text(text)?;
        self.change(&look.format, content);
        self.out.close(&look.format, strings.get(look.suffix));
        Ok(())
    }

    fn all_names(&mut self, names: &Names, options: &NameOptions, list: &[Name]) -> Result<()> {
        let setup = self.setup;
        let delimiter = options
            .delimiter
            .map_or(", ", |d| setup.style.strings.get(d));
        let shown = Shown::new(list.len(), options);
        let mut last_inverted = false;
        for (i, name) in list.iter().take(shown.first).enumerate() {
            self.charge(1)?;
            if i > 0 {
                if i + 1 == list.len() {
                    self.delimit_last(options, delimiter, list.len(), last_inverted);
                } else {
                    self.out.affix(delimiter);
                }
            }
            last_inverted = self.name(names, options, name, i)?;
        }
        if !shown.is_cut || shown.first == 0 {
            return Ok(());
        }
        if let (true, Some(name)) = (shown.last, list.last()) {
            self.out.affix(delimiter);
            self.out.content("… ");
            self.name(names, options, name, list.len() - 1)?;
            return Ok(());
        }
        let term = setup.locale.term(names.et_al.term, TermForm::Long, false);
        if term.is_empty() {
            return Ok(());
        }
        let has_delimiter = match options.delimiter_precedes_et_al {
            Some(DelimiterPrecedes::Always) => true,
            Some(DelimiterPrecedes::Never) => false,
            Some(DelimiterPrecedes::AfterInvertedName) => last_inverted,
            None | Some(DelimiterPrecedes::Contextual) => shown.first > 1,
        };
        let space = if term.starts_with(is_east_asian) {
            ""
        } else {
            " "
        };
        self.out
            .affix(if has_delimiter { delimiter } else { space });
        let look = Affixed {
            format: names.et_al.format,
            ..Affixed::default()
        };
        self.styled(&look, term)
    }

    /// Writes what stands in front of the last name of a list.
    fn delimit_last(
        &mut self,
        options: &NameOptions,
        delimiter: &str,
        count: usize,
        last_inverted: bool,
    ) {
        let term = |form| self.setup.locale.term(Term::And, form, false);
        let and = match options.and {
            Some(And::Text) => term(TermForm::Long),
            Some(And::Symbol) => match term(TermForm::Symbol) {
                "" => "&",
                symbol => symbol,
            },
            None | Some(And::None) => "",
        };
        if and.is_empty() {
            self.out.affix(delimiter);
            return;
        }
        let has_delimiter = match options.delimiter_precedes_last {
            Some(DelimiterPrecedes::Always) => true,
            Some(DelimiterPrecedes::Never) => false,
            Some(DelimiterPrecedes::AfterInvertedName) => last_inverted,
            None | Some(DelimiterPrecedes::Contextual) => count > 2,
        };
        // East Asian languages put no space around the word. A Hebrew locale
        // ends it with the space that it wants.
        let space = if and.ends_with(|c| is_east_asian(c) || c.is_whitespace()) {
            ""
        } else {
            " "
        };
        self.out
            .affix(if has_delimiter { delimiter } else { space });
        self.out.content(and);
        self.out.affix(space);
    }

    /// Renders one name. Returns whether the family name was put first.
    fn name(
        &mut self,
        names: &Names,
        options: &NameOptions,
        name: &Name,
        position: usize,
    ) -> Result<bool> {
        let setup = self.setup;
        let person = Person::new(self.item.reference, name);
        let strings = &setup.style.strings;
        let is_short = options.form == Some(NameForm::Short);
        if person.is_east_asian() || person.family_first {
            self.styled(&names.family, person.family)?;
            if !is_short && !person.given.is_empty() {
                if !person.is_east_asian() {
                    self.out.affix(" ");
                }
                self.styled(&names.given, person.given)?;
            }
            return Ok(false);
        }
        if is_short {
            self.name_parts(
                &names.family,
                &[
                    (person.non_dropping, &names.family),
                    (person.family, &names.family),
                ],
            )?;
            return Ok(false);
        }
        let mut given = std::mem::take(&mut self.memory.given);
        given.clear();
        match options.initialize_with {
            Some(with) => Initials {
                with: strings.get(with),
                shorten: options.initialize != Some(false),
                hyphen: setup.style.options.initialize_with_hyphen,
            }
            .write(person.given, &mut given),
            None => given.push_str(person.given),
        }
        let inverted = match options.sort_order {
            Some(SortOrder::All) => true,
            Some(SortOrder::First) => position == 0,
            None => false,
        };
        let result = if inverted {
            self.inverted(names, options, &person, &given)
        } else {
            self.in_order(names, &person, &given)
        };
        self.memory.given = given;
        result?;
        Ok(inverted && !person.given.is_empty())
    }

    /// Writes a name such as "Vincent van Gogh III".
    fn in_order(&mut self, names: &Names, person: &Person, given: &str) -> Result<()> {
        let plain = Affixed::default();
        if !given.is_empty() {
            self.name_parts(&names.given, &[(given, &names.given)])?;
            self.out.affix(" ");
        }
        let suffix = person.suffix;
        let (own, behind) = if person.comma_suffix {
            ("", suffix)
        } else {
            (suffix, "")
        };
        self.name_parts(
            &names.family,
            &[
                (person.dropping, &names.given),
                (person.non_dropping, &names.family),
                (person.family, &names.family),
                (own, &plain),
            ],
        )?;
        if !behind.is_empty() {
            self.out.affix(", ");
            self.text(behind)?;
        }
        Ok(())
    }

    /// Writes a name such as "Gogh, Vincent van, III".
    fn inverted(
        &mut self,
        names: &Names,
        options: &NameOptions,
        person: &Person,
        given: &str,
    ) -> Result<()> {
        let style = self.setup.style;
        let separator = options
            .sort_separator
            .map_or(", ", |s| style.strings.get(s));
        let demote = style.options.demote_non_dropping_particle == DemoteParticle::DisplayAndSort;
        let particle = person.non_dropping;
        let (before, behind) = if demote {
            ("", particle)
        } else {
            (particle, "")
        };
        self.name_parts(
            &names.family,
            &[(before, &names.family), (person.family, &names.family)],
        )?;
        if !(given.is_empty() && person.dropping.is_empty() && behind.is_empty()) {
            self.out.affix(separator);
            self.name_parts(
                &names.given,
                &[
                    (given, &names.given),
                    (person.dropping, &names.given),
                    (behind, &names.family),
                ],
            )?;
        }
        if !person.suffix.is_empty() {
            self.out.affix(separator);
            self.text(person.suffix)?;
        }
        Ok(())
    }

    /// Writes parts of a name with the affixes of `around` and the formats
    /// that stand next to them.
    fn name_parts(&mut self, around: &Affixed, parts: &[(&str, &Affixed)]) -> Result<()> {
        let strings = &self.setup.style.strings;
        self.out.affix(strings.get(around.prefix));
        let mut before = "";
        for (text, look) in parts.iter().filter(|(text, _)| !text.is_empty()) {
            // "d'" and "al-" stand directly in front of the next part.
            if !before.is_empty() && !before.ends_with(['\'', '’', '-']) {
                self.out.affix(" ");
            }
            before = text;
            let look = Affixed {
                format: look.format,
                ..Affixed::default()
            };
            self.styled(&look, text)?;
        }
        self.out.affix(strings.get(around.suffix));
        Ok(())
    }
}
