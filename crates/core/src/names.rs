//! Name options, which styles inherit from the style down to `cs:name`.

use crate::date_format::add;
use crate::error::Result;
use crate::format::{Format, count, flag, word};
use crate::strings::{Interner, Sym};
use crate::style::Plural;
use crate::vocab::{Term, TermForm, words};
use crate::xml::Attribute;

words! {
And {
    Text = "text",
    Symbol = "symbol",
    /// CSL-M: no word at all, for `cs:institution`.
    None = "none",
}
}

words! {
/// When the name delimiter stands before the last name or "et al.".
DelimiterPrecedes {
    Contextual = "contextual",
    Always = "always",
    Never = "never",
    AfterInvertedName = "after-inverted-name",
}
}

words! {
NameForm {
    Long = "long",
    Short = "short",
    Count = "count",
}
}

words! {
/// Which names are written as "Doe, Jane".
SortOrder {
    First = "first",
    All = "all",
}
}

/// The options of one level. `None` means that the level says nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NameOptions {
    pub and: Option<And>,
    pub delimiter: Option<Sym>,
    pub delimiter_precedes_et_al: Option<DelimiterPrecedes>,
    pub delimiter_precedes_last: Option<DelimiterPrecedes>,
    pub et_al_min: Option<u16>,
    pub et_al_use_first: Option<u16>,
    pub et_al_subsequent_min: Option<u16>,
    pub et_al_subsequent_use_first: Option<u16>,
    pub et_al_use_last: Option<bool>,
    pub form: Option<NameForm>,
    pub initialize: Option<bool>,
    pub initialize_with: Option<Sym>,
    pub sort_order: Option<SortOrder>,
    pub sort_separator: Option<Sym>,
    /// The delimiter between name variables, set on `cs:names`.
    pub names_delimiter: Option<Sym>,
    /// CSL-M: render nothing for this many names or more.
    pub suppress_min: Option<u16>,
    /// CSL-M: render nothing for this many names or fewer.
    pub suppress_max: Option<u16>,
}

impl NameOptions {
    /// CSL-M: whether names are left out because there are so many or so few.
    pub fn suppresses(&self, count: usize) -> bool {
        // Styles use 0 for something else, which has no effect in citeproc-js.
        let get = |option: Option<u16>| option.map(usize::from).filter(|limit| *limit > 0);
        get(self.suppress_min).is_some_and(|min| count >= min)
            || get(self.suppress_max).is_some_and(|max| count <= max)
    }

    /// Reads one attribute of `cs:name`. Returns whether it was an option.
    pub fn read_own<'a>(
        &mut self,
        a: &mut Attribute<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<bool> {
        match a.name {
            "form" => self.form = Some(word(a, NameForm::parse)?),
            "delimiter" => self.delimiter = Some(add(a, strings)),
            _ => return self.read_shared(a, strings),
        }
        Ok(true)
    }

    /// Reads one attribute of an outer element, where the options that would
    /// be ambiguous have longer names.
    pub fn read_inherited<'a>(
        &mut self,
        a: &mut Attribute<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<bool> {
        match a.name {
            "name-form" => self.form = Some(word(a, NameForm::parse)?),
            "name-delimiter" => self.delimiter = Some(add(a, strings)),
            "names-delimiter" => self.names_delimiter = Some(add(a, strings)),
            _ => return self.read_shared(a, strings),
        }
        Ok(true)
    }

    fn read_shared<'a>(
        &mut self,
        a: &mut Attribute<'a>,
        strings: &mut Interner<'a>,
    ) -> Result<bool> {
        match a.name {
            "and" => self.and = Some(word(a, And::parse)?),
            "delimiter-precedes-et-al" => {
                self.delimiter_precedes_et_al = Some(word(a, DelimiterPrecedes::parse)?)
            }
            "delimiter-precedes-last" => {
                self.delimiter_precedes_last = Some(word(a, DelimiterPrecedes::parse)?)
            }
            "et-al-min" => self.et_al_min = Some(count(a)?),
            "et-al-use-first" => self.et_al_use_first = Some(count(a)?),
            "et-al-subsequent-min" => self.et_al_subsequent_min = Some(count(a)?),
            "et-al-subsequent-use-first" => self.et_al_subsequent_use_first = Some(count(a)?),
            "et-al-use-last" => self.et_al_use_last = Some(flag(a)?),
            "initialize" => self.initialize = Some(flag(a)?),
            "initialize-with" => self.initialize_with = Some(add(a, strings)),
            "name-as-sort-order" => self.sort_order = Some(word(a, SortOrder::parse)?),
            "sort-separator" => self.sort_separator = Some(add(a, strings)),
            "suppress-min" => self.suppress_min = Some(count(a)?),
            "suppress-max" => self.suppress_max = Some(count(a)?),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Fills the gaps from the next outer level.
    pub fn or(self, outer: &Self) -> Self {
        NameOptions {
            and: self.and.or(outer.and),
            delimiter: self.delimiter.or(outer.delimiter),
            delimiter_precedes_et_al: self
                .delimiter_precedes_et_al
                .or(outer.delimiter_precedes_et_al),
            delimiter_precedes_last: self
                .delimiter_precedes_last
                .or(outer.delimiter_precedes_last),
            et_al_min: self.et_al_min.or(outer.et_al_min),
            et_al_use_first: self.et_al_use_first.or(outer.et_al_use_first),
            et_al_subsequent_min: self.et_al_subsequent_min.or(outer.et_al_subsequent_min),
            et_al_subsequent_use_first: self
                .et_al_subsequent_use_first
                .or(outer.et_al_subsequent_use_first),
            et_al_use_last: self.et_al_use_last.or(outer.et_al_use_last),
            form: self.form.or(outer.form),
            initialize: self.initialize.or(outer.initialize),
            initialize_with: self.initialize_with.or(outer.initialize_with),
            sort_order: self.sort_order.or(outer.sort_order),
            sort_separator: self.sort_separator.or(outer.sort_separator),
            names_delimiter: self.names_delimiter.or(outer.names_delimiter),
            suppress_min: self.suppress_min.or(outer.suppress_min),
            suppress_max: self.suppress_max.or(outer.suppress_max),
        }
    }
}

/// The look of one part of `cs:names`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Affixed {
    pub format: Format,
    pub prefix: Sym,
    pub suffix: Sym,
}

impl Affixed {
    /// The format alone.
    pub fn bare(&self) -> Self {
        Self {
            format: self.format,
            ..Self::default()
        }
    }

    /// Reads one attribute. Returns whether it was one of these.
    pub fn read<'a>(&mut self, a: &mut Attribute<'a>, strings: &mut Interner<'a>) -> Result<bool> {
        match a.name {
            "prefix" => self.prefix = add(a, strings),
            "suffix" => self.suffix = add(a, strings),
            _ => return self.format.read(a),
        }
        Ok(true)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NameLabel {
    pub form: TermForm,
    pub plural: Plural,
    pub look: Affixed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EtAl {
    pub term: Term,
    pub format: Format,
}

/// `cs:names` without its substitutes, which are nodes of their own.
#[derive(Clone, Copy, Debug)]
pub struct Names {
    /// Index of the first variable and their number.
    pub first_variable: u32,
    pub variable_count: u32,
    /// The options within citations and within the bibliography. While the
    /// style is read, the first entry has the options of the element itself.
    pub options: [NameOptions; 2],
    pub name: Affixed,
    pub family: Affixed,
    pub given: Affixed,
    pub et_al: EtAl,
    pub label_before: Option<NameLabel>,
    pub label_after: Option<NameLabel>,
    /// CSL-M: index of the look of institutions.
    pub institution: Option<u32>,
    /// The node of the `cs:names` whose look this one takes over.
    pub outer: Option<u32>,
}

impl Names {
    pub fn new(first_variable: u32, variable_count: u32) -> Self {
        Names {
            first_variable,
            variable_count,
            options: Default::default(),
            name: Affixed::default(),
            family: Affixed::default(),
            given: Affixed::default(),
            et_al: EtAl {
                term: Term::EtAl,
                format: Format::default(),
            },
            label_before: None,
            label_after: None,
            institution: None,
            outer: None,
        }
    }

    /// Takes over what the children of `other` say. A `cs:names` without
    /// children inside `cs:substitute` looks like the one around it, which has
    /// this node.
    pub fn inherit(&mut self, other: &Self, node: u32) {
        let [own, _] = self.options;
        let [others, _] = &other.options;
        *self = Names {
            first_variable: self.first_variable,
            variable_count: self.variable_count,
            options: [own.or(others), NameOptions::default()],
            outer: Some(node),
            ..*other
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(inherited: bool, attributes: &[(&str, &str)]) -> NameOptions {
        let mut options = NameOptions::default();
        let mut strings = Interner::default();
        for &(name, value) in attributes {
            let mut a = Attribute {
                name,
                value: value.to_owned().into(),
                offset: 0,
            };
            let known = if inherited {
                options.read_inherited(&mut a, &mut strings)
            } else {
                options.read_own(&mut a, &mut strings)
            };
            assert_eq!(known, Ok(true), "{name}");
        }
        options
    }

    #[test]
    fn inner_levels_win() {
        let own = read(
            false,
            &[("form", "short"), ("delimiter", ""), ("et-al-min", "3")],
        );
        let outer = read(
            true,
            &[
                ("name-form", "long"),
                ("name-delimiter", "/"),
                ("et-al-min", "9"),
                ("et-al-use-first", "1"),
            ],
        );
        let merged = own.or(&outer);
        assert_eq!(merged.form, Some(NameForm::Short));
        assert_eq!(merged.delimiter, Some(Sym::default()));
        assert_eq!(
            (merged.et_al_min, merged.et_al_use_first),
            (Some(3), Some(1))
        );
        assert_eq!(merged.and, None);
    }
}
