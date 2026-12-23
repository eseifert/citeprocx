//! Fields that the data has in several languages.

use std::borrow::Cow;

use super::Walker;
use crate::condition::Position;
use crate::error::Result;
use crate::format::{Display, FontStyle, FontWeight, Format};
use crate::multilingual::{Purpose, Version};
use crate::strings::Sym;
use crate::style::Node;
use crate::vocab::Variable;

/// One version of a field.
struct Shown<'t> {
    text: Cow<'t, str>,
    /// Empty if the data does not say it.
    language: &'t str,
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
            None => Purpose::Main(versions.main),
        };
        let main = find(shorts, purpose).or_else(|| find(texts, purpose));
        if self.has_single_version() || variable == Variable::TitleShort {
            self.version(node, main.as_ref().unwrap_or(&original), &[])?;
            return Ok(true);
        }
        let additional = |version| find(texts, Purpose::Additional(version));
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

    /// Writes the main version of a field and the others behind it.
    fn version(
        &mut self,
        node: &Node,
        main: &Shown,
        others: &[Option<(Shown, &[String; 2])>],
    ) -> Result<()> {
        let rules = self.case_rules;
        self.case_rules = self.item.case_rules_of(main.language, self.setup);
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
}
