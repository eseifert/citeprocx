//! `cs:names`.

use std::collections::BTreeMap;
use std::slice;

use super::detail::{Given, NameList, NamesDetail};
use super::versions::{NameVersion, main_institution};
use super::{FirstNames, FrameKind, Walker, language, typeset};
use crate::condition::Position;
use crate::csl_m::Extra;
use crate::document::Authors;
use crate::error::Result;
use crate::lang::Lang;
use crate::locale::Locale;
use crate::names::{
    Affixed, And, DelimiterPrecedes, NameForm, NameLabel, NameOptions, Names, SortOrder,
};
use crate::options::{DemoteParticle, SortBy};
use crate::person::{Initials, Person, is_east_asian};
use crate::reference::{Field, Name, Reference};
use crate::strings::Sym;
use crate::style::{Node, Plural};
use crate::vocab::{Term, TermForm, Variable};

/// The names of one variable.
#[derive(Clone, Copy)]
struct List<'a> {
    variable: Variable,
    /// The number of the first name among all names of the reference.
    first: u32,
    names: &'a [Name],
    /// The term for the label.
    term: Option<Term>,
}

/// CSL-M: how names from one language look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LanguageOrder {
    family_first: bool,
    /// `form="short"` has no effect.
    never_short: bool,
}

/// CSL-M: the languages in the options of all locales. What they say about
/// names is true in any text, whatever its own language is.
#[derive(Debug, Default)]
pub struct NameOrders(BTreeMap<String, LanguageOrder>);

impl NameOrders {
    pub fn new<'l>(locales: impl Iterator<Item = &'l Locale>) -> Self {
        let mut orders = Self::default();
        for locale in locales {
            let [sort_order, never_short] = locale.languages_of_names();
            for language in sort_order.split_ascii_whitespace() {
                orders.entry(language).family_first = true;
            }
            for language in never_short.split_ascii_whitespace() {
                orders.entry(language).never_short = true;
            }
        }
        orders
    }

    fn entry(&mut self, language: &str) -> &mut LanguageOrder {
        // The language is the first part of its code.
        let language = language.split('-').next().unwrap_or_default();
        self.0.entry(language.to_ascii_lowercase()).or_default()
    }

    fn of(&self, language: &str) -> LanguageOrder {
        self.0.get(language).copied().unwrap_or_default()
    }
}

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
    fn new(count: usize, options: &NameOptions, detail: Option<&NamesDetail>) -> Self {
        let get = |option: Option<u16>| option.map_or(0, usize::from);
        let (min, first) = (get(options.et_al_min), get(options.et_al_use_first));
        let first = first.max(detail.map_or(0, |detail| detail.shown));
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

    fn count(self) -> usize {
        self.first + usize::from(self.last)
    }
}

fn same_names(reference: &Reference, a: &[Name], b: &[Name]) -> bool {
    let person = |name| Person::new(reference, name);
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| person(a) == person(b))
}

impl<'a> Walker<'a> {
    /// Renders the element with this index. If there are no names, its
    /// substitutes follow.
    pub(super) fn names(&mut self, index: u32, node: &Node, names: u32) -> Result<()> {
        let style = self.setup.style;
        let Some(names) = style.names.get(names as usize) else {
            return Ok(());
        };
        let options = &self.name_options(&names.options);
        // Names that stand in for others also get the look of these.
        let outer = names.outer.and_then(|o| style.nodes.get(o as usize));
        // Affixes such as ": " only separate the names from the rest.
        let bare = |node: &Node| Node {
            prefix: Sym::default(),
            suffix: Sym::default(),
            ..*node
        };
        let (own, outer) = if self.item.authors == Authors::Only {
            (bare(node), outer.map(bare))
        } else {
            (*node, outer.copied())
        };
        let (node, outer) = (&own, outer.as_ref());

        self.begin_names(names);
        let mut piece = self.begin(outer.unwrap_or(node));
        if outer.is_some() {
            self.out.open(&node.format, style.strings.get(node.prefix));
            piece.content = self.out.place();
        }
        let matched = self.matched_names(index, names);
        if matched != Some(false) {
            self.lists(names, options)?;
        }
        if matched == Some(true) {
            self.leave_out("editor,translator");
        }
        if self.out.has_text_since(piece.content) {
            for node in [Some(node), outer].into_iter().flatten() {
                self.change(&node.format, piece.content);
                self.out.close(&node.format, style.strings.get(node.suffix));
            }
            self.end_names(true);
            return Ok(());
        }
        self.out.cut(piece.start);
        if index + 1 < node.end && !self.leaves_out(names, options) {
            // The only child is `cs:substitute`.
            self.transparent(FrameKind::Substitute, index, index + 2..node.end);
        } else {
            self.end_names(true);
        }
        Ok(())
    }

    /// Notes where the first `cs:names` begins.
    fn begin_names(&mut self, names: &Names) {
        if !matches!(self.memory.first_names, FirstNames::None) {
            return;
        }
        let start = self.out.place();
        if self.item.substitute.is_some() && self.names_court_within_entry(names) {
            self.memory.first_names = FirstNames::Done {
                content: start,
                end: start,
            };
            return;
        }
        let content = self.behind_delimiter();
        self.memory.first_names = FirstNames::Open {
            depth: self.memory.frames.len(),
            start,
            content,
        };
    }

    /// CSL-M: whether these names are the court behind the title of a case.
    /// Only at the start of an entry, a court stands for the author.
    fn names_court_within_entry(&self, names: &Names) -> bool {
        self.setup.style.csl_m
            && self.variables(names).contains(&Variable::Authority)
            // A number in front does not count.
            && self.out.text.contains(char::is_alphabetic)
    }

    /// Notes where the first `cs:names` ends, if that is the element that was
    /// just rendered and not one of its substitutes. A term that stands in for
    /// them, such as "Anonymous", says nothing about who wrote the work.
    pub(super) fn end_names(&mut self, comes_from_data: bool) {
        let FirstNames::Open {
            depth,
            start,
            content,
        } = self.memory.first_names
        else {
            return;
        };
        if depth != self.memory.frames.len() {
            return;
        }
        if self.item.authors == Authors::Hidden {
            self.out.cut(start);
        }
        if let Some(substitute) = &self.item.substitute
            && comes_from_data
            && self.out.has_text_since(content)
        {
            self.substitute_names(substitute, content);
        }
        let end = self.out.place();
        self.memory.first_names = FirstNames::Done { content, end };
        if self.item.authors == Authors::Only {
            // This ends the cite.
            self.memory.frames.clear();
        }
    }

    /// The options for this item, out of those for citations and those for the
    /// bibliography.
    pub(super) fn name_options(&self, options: &[NameOptions; 2]) -> NameOptions {
        let mut options = options[usize::from(self.item.in_bibliography)];
        let standing = self.item.standing;
        if standing.is_some_and(|standing| standing.position != Position::First) {
            options.et_al_min = options.et_al_subsequent_min.or(options.et_al_min);
            let first = options.et_al_subsequent_use_first;
            options.et_al_use_first = first.or(options.et_al_use_first);
        }
        if let Some(key) = self.item.sort {
            options.et_al_min = key.names_min.or(options.et_al_min);
            options.et_al_use_first = key.names_use_first.or(options.et_al_use_first);
            options.et_al_use_last = key.names_use_last.or(options.et_al_use_last);
            options.sort_order = Some(SortOrder::All);
            // The word would stand between names that belong together.
            options.and = None;
        }
        options
    }

    /// The names that must be shown to tell this cite from others.
    fn names_detail(&self, variable: Variable) -> Option<&'a NamesDetail> {
        self.item.detail?.names(variable)
    }

    fn shown(&self, options: &NameOptions, list: &List) -> Shown {
        // Sort keys leave out what the options hide.
        let detail = self.item.own_detail();
        let detail = detail.and_then(|detail| detail.names(list.variable));
        Shown::new(list.names.len(), options, detail)
    }

    /// The two variables, if these are all of them and every label has a term
    /// for both together.
    fn editor_and_translator(
        &self,
        names: &Names,
        variables: &[Variable],
    ) -> Option<[Variable; 2]> {
        let (
            &[
                a @ (Variable::Editor | Variable::Translator),
                b @ (Variable::Editor | Variable::Translator),
            ],
            true,
        ) = (variables, variables.first() != variables.last())
        else {
            return None;
        };
        let mut labels = [&names.label_before, &names.label_after]
            .into_iter()
            .flatten();
        let form = self.current_labels().form;
        let has_terms = labels.all(|label| {
            let form = form.unwrap_or(label.form);
            let term = self.locale.term(Term::Editortranslator, form, false);
            !term.is_empty()
        });
        has_terms.then_some([a, b])
    }

    /// CSL-M: whether the editors are also the translators, if the element
    /// with this index requires that.
    fn matched_names(&mut self, index: u32, names: &Names) -> Option<bool> {
        let extras = self.setup.style.extras(index);
        if !extras
            .iter()
            .any(|(_, extra)| *extra == Extra::RequireMatch)
        {
            return None;
        }
        let pair = self.editor_and_translator(names, self.variables(names))?;
        let reference = self.item.reference;
        let [a, b] = pair.map(|variable| match reference.field(variable) {
            Some(&Field::Names { first, count }) => reference.names(first, count),
            _ => &[],
        });
        let is_match = !a.is_empty() && same_names(reference, a, b);
        if !is_match {
            // The names stay available, but the element asked for them.
            self.call(Variable::Editor, false);
        }
        Some(is_match)
    }

    fn variables(&self, names: &Names) -> &'a [Variable] {
        let first = names.first_variable as usize;
        let variables = self.setup.style.name_variables.get(first..);
        let variables = variables.and_then(|v| v.get(..names.variable_count as usize));
        variables.unwrap_or_default()
    }

    /// CSL-M: whether there are names, but so many or so few that the style
    /// does not want to see them. Nothing should stand in for these.
    fn leaves_out(&self, names: &Names, options: &NameOptions) -> bool {
        let field = |&variable| self.item.reference.field(variable);
        let mut fields = self.variables(names).iter().filter_map(field);
        self.setup.style.csl_m
            && fields.any(|field| match *field {
                Field::Names { count, .. } => options.suppresses(count as usize),
                _ => false,
            })
    }

    /// Renders all variables of a `cs:names`.
    fn lists(&mut self, names: &Names, options: &NameOptions) -> Result<()> {
        self.name_variables(names, options, self.variables(names))
    }

    pub(super) fn name_variables(
        &mut self,
        names: &Names,
        options: &NameOptions,
        variables: &[Variable],
    ) -> Result<()> {
        let (setup, item) = (self.setup, self.item);
        let style = setup.style;
        let reference = item.reference;
        let list = |variable: Variable| List {
            variable,
            first: match reference.field(variable) {
                Some(&Field::Names { first, .. }) => first,
                // No name has this number.
                _ => u32::MAX,
            },
            names: match reference.field(variable) {
                Some(&Field::Names { first, count }) => reference.names(first, count),
                _ => &[],
            },
            term: variable.term(),
        };
        // CSL-M: a plain text is the name of an institution.
        let single = |variable: Variable| match reference.field(variable) {
            Some(&Field::Text(literal)) if style.csl_m => Some(Name {
                literal: main_institution(setup, item, variable).unwrap_or(literal),
                ..Name::default()
            }),
            _ => None,
        };
        let start = self.out.place();
        let delimiter = style
            .strings
            .get(options.names_delimiter.unwrap_or_default());
        // Without a term for both, a label could only name one of them.
        if let Some([a, b]) = self.editor_and_translator(names, variables) {
            let term = Term::Editortranslator;
            let (a, b) = (list(a), list(b));
            if same_names(reference, a.names, b.names) && self.call(a.variable, !a.names.is_empty())
            {
                self.call(b.variable, true);
                let both = List {
                    term: Some(term),
                    ..a
                };
                return self.list(names, options, &both);
            }
        }
        let is_shown =
            |names: &[Name]| !names.is_empty() && !(style.csl_m && options.suppresses(names.len()));
        if options.form == Some(NameForm::Count) {
            self.memory.counts_names = true;
            let mut count = 0;
            for &variable in variables {
                let mut list = list(variable);
                let single = single(variable);
                list.names = single.as_ref().map_or(list.names, slice::from_ref);
                if self.call(variable, is_shown(list.names)) {
                    count += self.shown(options, &list).count();
                }
            }
            if count > 0 {
                self.out.content(&count.to_string());
            }
            return Ok(());
        }
        for &variable in variables {
            let mut list = list(variable);
            let single = single(variable);
            list.names = single.as_ref().map_or(list.names, slice::from_ref);
            if !self.call(variable, is_shown(list.names)) {
                continue;
            }
            let before = self.out.place();
            if self.out.has_text_since(start) {
                self.out.affix(delimiter);
            }
            let content = self.out.place();
            if variable == Variable::Author
                && let Some(short) = self.classic(list.names)?
            {
                self.text(short)?;
                self.leave_out("title,title-short");
                continue;
            }
            let mut repeated = self.repeated.iter();
            self.repeated_here = repeated
                .find(|repeated| repeated.0 == variable)
                .map_or("", |repeated| repeated.1);
            self.list(names, options, &list)?;
            if !self.out.has_text_since(content) {
                self.out.cut(before);
            }
        }
        Ok(())
    }

    /// Renders the names of one variable with their label.
    fn list(&mut self, names: &Names, options: &NameOptions, list: &List) -> Result<()> {
        if options.form == Some(NameForm::Count) {
            let count = self.shown(options, list).count();
            self.out.content(&count.to_string());
            return Ok(());
        }
        self.name_label(names.label_before.as_ref(), list)?;
        let content = self.out.place();
        self.all_names(names, options, list)?;
        if self.records_names() {
            let first = self.memory.name_list.take();
            let start = first.map_or(content, |first| first.start);
            self.memory.name_list = Some(start..self.out.place());
        }
        self.name_label(names.label_after.as_ref(), list)
    }

    fn name_label(&mut self, label: Option<&NameLabel>, list: &List) -> Result<()> {
        let (Some(label), Some(term), None) = (label, list.term, self.item.sort) else {
            return Ok(());
        };
        let plural = match label.plural {
            Plural::Always => true,
            Plural::Never => false,
            Plural::Contextual => list.names.len() > 1,
        };
        let form = self.current_labels().form.unwrap_or(label.form);
        let text = self.locale.term(term, form, plural);
        self.in_own_case(|own| own.styled(&label.look, text))
    }

    /// Adds text with a look of its own. Empty text leaves nothing behind.
    pub(super) fn styled(&mut self, look: &Affixed, text: &str) -> Result<()> {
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

    fn all_names(&mut self, names: &Names, options: &NameOptions, list: &List) -> Result<()> {
        let setup = self.setup;
        let detail = self.names_detail(list.variable);
        let shown = self.shown(options, list);
        let is_new = |known: &NameList| known.variable != list.variable;
        if self.item.is_compared && self.memory.lists.iter().all(is_new) {
            self.memory.lists.push(NameList {
                variable: list.variable,
                count: list.names.len(),
                shown: shown.first,
                is_short: options.form == Some(NameForm::Short),
                has_initials: options.initialize_with.is_some()
                    && options.initialize != Some(false),
            });
        }
        let given = |index| detail.map_or(Given::Unchanged, |detail| detail.given.get(index));
        self.memory.list_of_names = Some((list.variable, list.first));
        let list = list.names;
        let delimiter = options
            .delimiter
            .map_or(", ", |d| setup.style.strings.get(d));
        let mut last_inverted = false;
        for (i, name) in list.iter().take(shown.first).enumerate() {
            self.charge(1)?;
            if i > 0 {
                let own = self.institution(names, name).and_then(|(_, own)| own);
                let special = own.and_then(|own| own.delimiter);
                let delimiter = special.map_or(delimiter, |d| setup.style.strings.get(d));
                if let Some(own) = own.filter(|_| i + 1 == list.len()) {
                    let options = &self.institution_options(own, options);
                    self.delimit_last(options, delimiter, list.len(), last_inverted);
                } else if i + 1 == list.len() {
                    self.delimit_last(options, delimiter, list.len(), last_inverted);
                } else {
                    self.out.affix(delimiter);
                }
            }
            last_inverted = self.name(names, options, (list, name, i), given(i))?;
        }
        if !shown.is_cut || shown.first == 0 {
            return Ok(());
        }
        if let (true, Some(name)) = (shown.last, list.last()) {
            self.out.affix(delimiter);
            self.out.content("… ");
            let last = list.len() - 1;
            self.name(names, options, (list, name, last), given(last))?;
            return Ok(());
        }
        let term = self.locale.term(names.et_al.term, TermForm::Long, false);
        if let Some(key) = self.item.sort {
            if key.by == SortBy::Names {
                // One person comes before the same one "et al.". Unicode sorts
                // this character behind all others.
                self.out.content(" \u{ffff}");
            }
            return Ok(());
        }
        if term.is_empty() {
            return Ok(());
        }
        let has_delimiter = match options.delimiter_precedes_et_al {
            Some(DelimiterPrecedes::Always) => true,
            Some(DelimiterPrecedes::Never) => false,
            Some(DelimiterPrecedes::AfterInvertedName) => last_inverted,
            None | Some(DelimiterPrecedes::Contextual) => shown.first > 1,
        };
        // Some styles write the space or comma into the term itself.
        let is_joined = |c| is_east_asian(c) || matches!(c, ' ' | '\u{a0}' | ',');
        let space = if term.starts_with(is_joined) { "" } else { " " };
        self.out
            .affix(if has_delimiter { delimiter } else { space });
        let look = Affixed {
            format: names.et_al.format,
            ..Affixed::default()
        };
        self.styled(&look, term)
    }

    /// Writes what stands in front of the last name of a list.
    pub(super) fn delimit_last(
        &mut self,
        options: &NameOptions,
        delimiter: &str,
        count: usize,
        last_inverted: bool,
    ) {
        let term = |form| self.locale.term(Term::And, form, false);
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
        // East Asian languages put no space around the word or the sign, and
        // CSL-M no comma in front of it either. There it treats signs such as
        // "/" in the same way.
        let is_mark = |c| matches!(c, '\u{3001}'..='\u{3003}' | '\u{ff01}'..='\u{ff0f}');
        let is_sign = |c: char| !c.is_alphanumeric() && c != '&';
        let is_tight = and.ends_with(|c| is_east_asian(c) || is_mark(c))
            || self.setup.style.csl_m && and.starts_with(is_sign);
        let has_delimiter = match options.delimiter_precedes_last {
            Some(DelimiterPrecedes::Always) => true,
            Some(DelimiterPrecedes::Never) => false,
            Some(DelimiterPrecedes::AfterInvertedName) => last_inverted,
            None | Some(DelimiterPrecedes::Contextual) => {
                count > 2 && !(is_tight && self.setup.style.csl_m)
            }
        };
        // A Hebrew locale ends the word with the space that it wants.
        let space = if is_tight || and.ends_with(char::is_whitespace) {
            ""
        } else {
            " "
        };
        self.out
            .affix(if has_delimiter { delimiter } else { space });
        self.out.content(&typeset(and));
        self.out.affix(space);
    }

    /// Renders one name. Returns whether the family name was put first.
    fn name(
        &mut self,
        names: &Names,
        options: &NameOptions,
        (list, name, position): (&[Name], &Name, usize),
        given: Given,
    ) -> Result<bool> {
        let options = &match given {
            Given::Unchanged => *options,
            Given::Initials | Given::Full => NameOptions {
                form: Some(NameForm::Long),
                ..*options
            },
        };
        let version = self.version_for_sorting(position);
        let version = version.unwrap_or_else(|| self.shown_version(name, position));
        let name = &version.name;
        // `cs:name` describes each name and not what stands between them.
        let institution = self.institution(names, name);
        let look = match institution {
            Some((_, Some(_))) => &Affixed::default(),
            _ => &names.name,
        };
        let strings = &self.setup.style.strings;
        self.out.open(&look.format, strings.get(look.prefix));
        let content = self.out.place();
        let is_inverted = if let Some((text, own)) = institution {
            self.write_institution(names, options, list, text, own)?;
            false
        } else {
            self.write_name(names, options, &version, position, given)?
        };
        if self.item.reference.has_variants() && !self.has_single_version() {
            self.other_versions(names, options, (list, name, position), given)?;
        }
        self.change(&look.format, content);
        if self.records_names() {
            let person = Person::new(self.item.reference, name);
            self.record_name(content, &person.parts());
        }
        self.out.close(&look.format, strings.get(look.suffix));
        Ok(is_inverted)
    }

    pub(super) fn write_name(
        &mut self,
        names: &Names,
        options: &NameOptions,
        version: &NameVersion,
        position: usize,
        shown: Given,
    ) -> Result<bool> {
        let setup = self.setup;
        let mut person = Person::new(self.item.reference, &version.name);
        let strings = &setup.style.strings;
        let mut is_short = options.form == Some(NameForm::Short);
        let mut initialize_with = options.initialize_with;
        if setup.style.csl_m {
            let order = self.order_of_language(version);
            person.family_first |= order.family_first;
            is_short &= !order.never_short;
            if version.is_variant && order.family_first {
                // "Kitano T." would hide which part is the family name.
                initialize_with = None;
            }
        }
        if person.is_east_asian() {
            self.styled(&names.family, person.family)?;
            if !is_short {
                self.styled(&names.given, person.given)?;
            }
            return Ok(false);
        }
        // Affixes separate the parts of a name, but these names have only one.
        if person.is_given {
            self.styled(&names.given.bare(), person.family)?;
            return Ok(false);
        }
        if person.is_literal {
            self.styled(&names.family.bare(), person.family)?;
            return Ok(false);
        }
        if is_short {
            let is_demoted = self.item.sort.is_some() && self.demotes_particle();
            let particle = if is_demoted { "" } else { person.non_dropping };
            let space = self.space_behind_particle();
            self.name_parts(
                &names.family,
                &[
                    ("", particle, &names.family),
                    (space, person.family, &names.family),
                ],
            )?;
            return Ok(false);
        }
        if let Some(with) = initialize_with {
            // The initials are put together before they count as output.
            let capitals = person.given.chars().filter(|c| c.is_uppercase()).count();
            self.check_size(capitals.saturating_mul(strings.get(with).len()))?;
        }
        let mut given = std::mem::take(&mut self.memory.given);
        given.clear();
        let shorten = options.initialize != Some(false);
        match initialize_with {
            // A name that is shown in full stays as it was entered.
            Some(with) if !shorten || shown != Given::Full => Initials {
                with: strings.get(with),
                shorten,
                hyphen: setup.style.options.initialize_with_hyphen,
            }
            .write(person.given, &mut given),
            _ => given.push_str(person.given),
        }
        let inverted = match options.sort_order {
            Some(SortOrder::All) => true,
            Some(SortOrder::First) => position == 0,
            None => false,
        };
        let result = if person.family_first {
            self.family_first(names, &person, &given)
        } else if inverted {
            self.inverted(names, options, &person, &given)
        } else {
            self.in_order(names, options, &person, &given)
        };
        self.memory.given = given;
        result?;
        Ok(inverted && !person.family_first && !person.given.is_empty())
    }

    /// CSL-M: what the language of a name says about its order.
    #[inline(never)]
    fn order_of_language(&self, version: &NameVersion) -> LanguageOrder {
        let lang = match version.language {
            Some(own) => Lang::parse(own),
            None => language(self.item.reference),
        };
        lang.map_or_else(LanguageOrder::default, |lang| {
            self.setup.name_orders.of(lang.language())
        })
    }

    /// Writes a name such as "Miyamoto Musashi".
    fn family_first(&mut self, names: &Names, person: &Person, given: &str) -> Result<()> {
        let space = self.space_behind_particle();
        self.name_parts(
            &names.family,
            &[
                ("", person.non_dropping, &names.family),
                (space, person.family, &names.family),
            ],
        )?;
        if !given.is_empty() {
            self.out.affix(" ");
            self.name_parts(&names.given, &[("", given, &names.given)])?;
        }
        Ok(())
    }

    /// Writes a name such as "Vincent van Gogh III".
    fn in_order(
        &mut self,
        names: &Names,
        options: &NameOptions,
        person: &Person,
        given: &str,
    ) -> Result<()> {
        let suffix_look = self.suffix_look(options);
        if !given.is_empty() {
            self.name_parts(&names.given, &[("", given, &names.given)])?;
            self.out.affix(" ");
        }
        let suffix = person.suffix;
        let (own, behind) = if person.comma_suffix {
            ("", suffix)
        } else {
            (suffix, "")
        };
        let space = self.space_behind_particle();
        self.name_parts(
            &names.family,
            &[
                ("", person.dropping, &names.given),
                (space, person.non_dropping, &names.family),
                (space, person.family, &names.family),
                (" ", own, &suffix_look),
            ],
        )?;
        if !behind.is_empty() {
            self.out.affix(", ");
            self.styled(&suffix_look, behind)?;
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
        let particle = person.non_dropping;
        let (before, behind) = if self.demotes_particle() {
            ("", particle)
        } else {
            (particle, "")
        };
        let space = self.space_behind_particle();
        self.name_parts(
            &names.family,
            &[
                ("", before, &names.family),
                (space, person.family, &names.family),
            ],
        )?;
        if !(given.is_empty() && person.dropping.is_empty() && behind.is_empty()) {
            self.out.affix(separator);
            self.name_parts(
                &names.given,
                &[
                    ("", given, &names.given),
                    (" ", person.dropping, &names.given),
                    (" ", behind, &names.family),
                ],
            )?;
        }
        if !person.suffix.is_empty() {
            self.out.affix(separator);
            self.styled(&self.suffix_look(options), person.suffix)?;
        }
        Ok(())
    }

    /// "Jr." loses its period in a style that writes initials without them.
    fn suffix_look(&self, options: &NameOptions) -> Affixed {
        let strings = &self.setup.style.strings;
        let with = options.initialize_with.map(|with| strings.get(with));
        let mut look = Affixed::default();
        look.format.strip_periods = with.is_some_and(|with| !with.contains('.'));
        look
    }

    /// Whether "van Gogh" stands under G.
    fn demotes_particle(&self) -> bool {
        match self.setup.style.options.demote_non_dropping_particle {
            DemoteParticle::Never => false,
            DemoteParticle::SortOnly => self.item.sort.is_some(),
            DemoteParticle::DisplayAndSort => true,
        }
    }

    /// What stands between a particle and the family name.
    fn space_behind_particle(&self) -> &'static str {
        if self.item.sort.is_none() && self.locale.binds_particles() {
            "\u{a0}"
        } else {
            " "
        }
    }

    /// Writes parts of a name with the affixes of `around`. Each part has the
    /// space in front of it and its format.
    fn name_parts(&mut self, around: &Affixed, parts: &[(&str, &str, &Affixed)]) -> Result<()> {
        let strings = &self.setup.style.strings;
        self.out.affix(strings.get(around.prefix));
        let mut before = "";
        for (space, text, look) in parts.iter().filter(|(_, text, _)| !text.is_empty()) {
            // "d'" and "al-" stand directly in front of the next part, but are
            // words of their own in the order of names.
            let touches = before.ends_with(['\'', '’', '-']) && self.item.sort.is_none();
            if !before.is_empty() && !touches {
                self.out.affix(space);
            }
            before = text;
            self.styled(&look.bare(), text)?;
        }
        self.out.affix(strings.get(around.suffix));
        Ok(())
    }
}
