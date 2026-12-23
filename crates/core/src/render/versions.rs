//! Fields that the data has in several languages.

use std::borrow::Cow;

use super::detail::Given;
use super::{Item, Setup, Walker};
use crate::condition::Position;
use crate::error::Result;
use crate::format::{Display, FontStyle, FontWeight, Format};
use crate::multilingual::{Purpose, Version};
use crate::names::{NameOptions, Names};
use crate::person::{Person, is_east_asian};
use crate::reference::{Field, Name, Span};
use crate::strings::Sym;
use crate::style::Node;
use crate::vocab::Variable;

/// One version of a field.
struct Shown<'t> {
    text: Cow<'t, str>,
    /// Empty if the data does not say it.
    language: &'t str,
}

/// One version of a name.
pub(super) struct NameVersion<'a> {
    pub name: Name,
    /// Unset if the data does not say it.
    pub language: Option<&'a str>,
    /// It is a transliteration or a translation.
    pub is_variant: bool,
}

/// How the versions behind the main one differ from the text around them.
const PLAIN: Format = Format {
    font_style: Some(FontStyle::Normal),
    font_weight: Some(FontWeight::Normal),
    font_variant: None,
    text_decoration: None,
    vertical_align: None,
    text_case: None,
    display: None,
    quotes: false,
    strip_periods: false,
};

/// CSL-M: the main version of a text that stands for an institution.
pub(super) fn main_institution(setup: &Setup, item: &Item, variable: Variable) -> Option<Span> {
    let wanted = setup.wanted.as_ref().filter(|_| item.sort.is_none())?;
    let purpose = Purpose::Version(wanted.of_name(true).main);
    let texts = item.reference.versions_of(variable);
    Some(wanted.find(item.reference, texts, purpose)?.value)
}

impl<'a> Walker<'a> {
    /// Whether only the main version of a field is shown. A style that tells
    /// repeated cites from the first one wants them to be short.
    pub(super) fn has_single_version(&self) -> bool {
        let is_repeated = |position| position != Position::First;
        let standing = self.item.standing;
        self.item.sort.is_some()
            || self.setup.needs.citation.position
                && standing.is_some_and(|standing| is_repeated(standing.position))
    }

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

    /// Renders `cs:text` for a variable, if the data says anything about its
    /// languages. Returns whether it did.
    #[inline(never)]
    pub(super) fn versions(
        &mut self,
        index: u32,
        node: &Node,
        variable: Variable,
        short: bool,
    ) -> Result<bool> {
        let reference = self.item.reference;
        let (field, short_field) = match variable {
            Variable::TitleShort => (Variable::Title, Some(Variable::TitleShort)),
            Variable::Title if short => (variable, Some(Variable::TitleShort)),
            Variable::ContainerTitle if short => (variable, Some(Variable::ContainerTitleShort)),
            _ => (variable, None),
        };
        let texts = reference.versions_of(field);
        let shorts = short_field.map_or(&[][..], |field| reference.versions_of(field));
        let own_language = reference.language_of(field);
        if texts.is_empty() && shorts.is_empty() && own_language.is_none() {
            return Ok(false);
        }
        self.charge(texts.len() + shorts.len())?;
        let original = self.variable(variable, short);
        if original.is_empty() {
            return Ok(true);
        }
        let item_language = || self.item.text(Variable::Language).trim();
        let language = own_language.unwrap_or_else(item_language);
        let text = if field == variable && variable == Variable::Title && self.setup.style.csl_m {
            self.title_text(index, original)?
        } else {
            Cow::Borrowed(original)
        };
        let original = Shown { text, language };

        let wanted = self.setup.wanted.as_ref();
        let wanted = wanted.and_then(|wanted| Some((wanted, wanted.of_text(variable)?)));
        let Some((wanted, versions)) = wanted else {
            self.version(node, &original, &[])?;
            return Ok(true);
        };
        let find = |texts, purpose| {
            let found = wanted.find(reference, texts, purpose)?;
            Some(Shown {
                text: Cow::Borrowed(reference.get(found.value)),
                language: reference.get(found.language),
            })
        };
        let purpose = match self.item.sort {
            Some(_) => Purpose::Sorting,
            None => Purpose::Version(versions.main),
        };
        let main = find(shorts, purpose).or_else(|| find(texts, purpose));
        if self.has_single_version() || variable == Variable::TitleShort {
            self.version(node, main.as_ref().unwrap_or(&original), &[])?;
            return Ok(true);
        }
        let has_main = main.is_some() || versions.main == Version::Original;
        let additional = |version| {
            let own = || {
                let is_wanted = has_main && version == Version::Translation;
                is_wanted.then(|| find(texts, Purpose::OwnLanguage))?
            };
            find(texts, Purpose::Version(version)).or_else(own)
        };
        let others = [
            (&versions.transliteration, Version::Transliteration),
            (&versions.translation, Version::Translation),
        ];
        let others = others.map(|(affixes, version)| {
            let affixes = affixes.as_ref().filter(|_| version != versions.main)?;
            Some((additional(version)?, affixes))
        });
        let [transliteration, translation] = others;
        let (main, original) = match main {
            Some(main) => (main, versions.original.as_ref().map(|a| (original, a))),
            None => (original, None),
        };
        let others = [original, transliteration, translation];
        let others = others.map(|other| other.filter(|(other, _)| other.text != main.text));
        self.version(node, &main, &others)?;
        Ok(true)
    }

    /// CSL-M: Chinese, Japanese and Korean have no italics. An element that asks
    /// for them loses them if its text has nothing but these characters.
    pub(super) fn without_italics(&self, node: &Node, text: &str) -> Node {
        let mut node = *node;
        let is_other = |c: char| c.is_alphanumeric() && !is_east_asian(c);
        if self.setup.style.csl_m
            && matches!(
                node.format.font_style,
                Some(FontStyle::Italic | FontStyle::Oblique)
            )
            && text.contains(is_east_asian)
            && !text.contains(is_other)
        {
            node.format.font_style = None;
        }
        node
    }

    /// Writes the main version of a field and the others behind it.
    fn version(
        &mut self,
        node: &Node,
        main: &Shown,
        others: &[Option<(Shown, &[String; 2])>],
    ) -> Result<()> {
        let rules = self.case_rules;
        self.case_rules = self.item.case_rules_of(main.language, self.setup);
        let node = &self.without_italics(node, &main.text);
        let mut others = others.iter().flatten().peekable();
        if others.peek().is_none() {
            self.leaf(node, &main.text)?;
            self.case_rules = rules;
            return Ok(());
        }
        let strings = &self.setup.style.strings;
        let suffix = strings.get(node.suffix);
        // Punctuation belongs behind all versions.
        let is_last = suffix.starts_with(['.', ',', ';', ':']);
        let around = Node {
            format: Format {
                display: node.format.display,
                ..Format::default()
            },
            prefix: Sym::default(),
            suffix: if is_last { node.suffix } else { Sym::default() },
            ..*node
        };
        let own = Format {
            display: None::<Display>,
            ..node.format
        };
        let piece = self.begin(&around);
        self.out.open(&own, strings.get(node.prefix));
        let content = self.out.place();
        self.text(&main.text)?;
        if self.substitutes > 0 && self.records_names() {
            let shown = content..self.out.place();
            self.memory.shown_names.push(shown);
        }
        self.change(&own, content);
        self.out.close(&own, if is_last { "" } else { suffix });
        for (other, affixes) in others {
            let [prefix, suffix] = affixes;
            self.case_rules = self.item.case_rules_of(other.language, self.setup);
            let look = Format {
                font_style: None,
                font_weight: None,
                quotes: false,
                ..own
            };
            self.out.open(&PLAIN, "");
            self.check_size(prefix.len() + suffix.len())?;
            self.out.affix(prefix);
            self.out.open(&look, "");
            let content = self.out.place();
            self.text(&other.text)?;
            self.change(&look, content);
            self.out.close(&look, "");
            self.out.affix(suffix);
            self.out.close(&PLAIN, "");
        }
        self.end(&around, piece);
        self.case_rules = rules;
        Ok(())
    }

    /// The number that a name of the current list has among all names.
    fn name_index(&self, position: usize) -> u32 {
        // No name has the number that stands for a missing list.
        let first = self
            .memory
            .list_of_names
            .map_or(u32::MAX, |(_, first)| first);
        first.saturating_add(position as u32)
    }

    /// The name in the data, with its language.
    fn original_version(&self, name: &Name, position: usize) -> NameVersion<'a> {
        let index = self.name_index(position);
        let reference = self.item.reference;
        NameVersion {
            name: *reference.original_name(index).unwrap_or(name),
            language: reference.language_of_name(index),
            is_variant: false,
        }
    }

    /// The version that stands in the list of names.
    pub(super) fn shown_version(&self, name: &Name, position: usize) -> NameVersion<'a> {
        let reference = self.item.reference;
        let none = NameVersion {
            name: *name,
            language: None,
            is_variant: false,
        };
        if !reference.has_variants() {
            return none;
        }
        let index = self.name_index(position);
        match reference.language_of_variant(index) {
            Some(language) => NameVersion {
                language: Some(language),
                is_variant: true,
                ..none
            },
            None => NameVersion {
                language: reference.language_of_name(index),
                ..none
            },
        }
    }

    /// Finds a version of a name of the current list, or of the text that
    /// stands for a single institution.
    fn name_version(&self, position: usize, purpose: Purpose) -> Option<NameVersion<'a>> {
        let reference = self.item.reference;
        let wanted = self.setup.wanted.as_ref()?;
        let index = self.name_index(position);
        let (variable, _) = self.memory.list_of_names?;
        let (name, language) = if let Some(Field::Text(_)) = reference.field(variable) {
            let texts = reference.versions_of(variable);
            let found = wanted.find(reference, texts, purpose)?;
            let name = Name {
                literal: found.value,
                ..Name::default()
            };
            (name, found.language)
        } else {
            let names = reference.versions_of_name(index);
            let found = wanted.find(reference, names, purpose)?;
            (found.value, found.language)
        };
        Some(NameVersion {
            name,
            language: Some(reference.get(language)),
            is_variant: true,
        })
    }

    /// The version that is compared with other names, if it is not the one in
    /// the list.
    pub(super) fn version_for_sorting(&self, position: usize) -> Option<NameVersion<'a>> {
        if self.item.sort.is_none() || !self.item.reference.has_variants() {
            return None;
        }
        let original = || {
            let index = self.name_index(position);
            let name = self.item.reference.original_name(index)?;
            Some(self.original_version(name, position))
        };
        let found = self.name_version(position, Purpose::Sorting);
        found.or_else(original)
    }

    /// Writes the additional versions of a name behind the main one.
    #[inline(never)]
    pub(super) fn other_versions(
        &mut self,
        names: &Names,
        options: &NameOptions,
        (list, name, position): (&[Name], &Name, usize),
        given: Given,
    ) -> Result<()> {
        let setup = self.setup;
        let Some((wanted, (variable, _))) = setup.wanted.as_ref().zip(self.memory.list_of_names)
        else {
            return Ok(());
        };
        let reference = self.item.reference;
        let versions = wanted.of_name(name.is_literal());
        let count = reference.versions_of(variable).len()
            + reference.versions_of_name(self.name_index(position)).len();
        self.charge(count)?;
        let original = match reference.field(variable) {
            Some(&Field::Text(literal)) => NameVersion {
                name: Name {
                    literal,
                    ..Name::default()
                },
                language: None,
                is_variant: false,
            },
            _ => self.original_version(name, position),
        };
        let find = |version| self.name_version(position, Purpose::Version(version));
        let others = [
            (Some(original), &versions.original),
            (find(Version::Transliteration), &versions.transliteration),
            (find(Version::Translation), &versions.translation),
        ];
        for (version, affixes) in others {
            let (Some(version), Some([prefix, suffix])) = (version, affixes) else {
                continue;
            };
            if Person::new(reference, &version.name) == Person::new(reference, name) {
                continue;
            }
            self.check_size(prefix.len() + suffix.len())?;
            let institution = self.institution(names, &version.name);
            // A person has the look of `cs:name`, which is already open.
            let plain = if institution.is_some() {
                PLAIN
            } else {
                Format::default()
            };
            let start = self.out.place();
            self.out.open(&plain, "");
            self.out.affix(prefix);
            let content = self.out.place();
            if let Some((text, own)) = institution {
                self.write_institution(names, options, list, text, own)?;
            } else {
                self.write_name(names, options, &version, position, given)?;
            }
            if !self.out.has_text_since(content) {
                // The style wants none of the parts of the institution.
                self.out.cut(start);
                continue;
            }
            self.out.affix(suffix);
            self.out.close(&plain, "");
        }
        Ok(())
    }
}
