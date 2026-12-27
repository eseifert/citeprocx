//! Renders single cites and bibliography entries into the output buffer.
//!
//! The elements of a style are walked with a stack of frames on the heap, so
//! no input can overflow the call stack. Published styles expand to more than
//! a million elements if all branches are counted, so the work is counted
//! while it is done and not estimated from the size of the style.

mod abbreviation;
mod alternative;
mod condition;
mod date;
pub mod detail;
mod institution;
mod label;
mod names;
mod number;
pub mod parallel;
pub mod sort;
mod subgroup;
pub mod substitute;
mod title;
mod trial;
mod versions;

use std::borrow::Cow;
use std::cell::Cell;
use std::ops::Range;

use detail::{Detail, NameList};
use names::NameOrders;
use parallel::{Near, Series};
use substitute::{EntryNames, Substitute};
use trial::{Lead, Verdict};

use crate::abbreviations::{Abbreviations, split};
use crate::address::{self, Identifier};
use crate::csl_m::Extra;
use crate::date::Date;
use crate::document::{Authors, InContainer, Standing};
use crate::error::{Error, Limits, Result};
use crate::format::{Format, TextCase};
use crate::lang::{Lang, split_language};
use crate::locale::{Gender, Locale};
use crate::modules::{Module, default_jurisdiction, has_jurisdiction};
use crate::multilingual::{Multilingual, Wanted};
use crate::needs::Needs;
use crate::options::{SortBy, SortKey};
use crate::output::rich::Quotes;
use crate::output::{Buffer, Place};
use crate::reference::{Field, Reference};
use crate::strings::Sym;
use crate::style::{Kind, Layout, Node, Section, Style};
use crate::text_case::{CaseRules, SkipWords};
use crate::vocab::{Term, TermForm, Variable};

/// What the text of a style needs from a language.
#[derive(Debug)]
pub struct Localized {
    pub locale: Locale,
    pub quotes: Quotes,
    /// CSL-M: the words that stay in lower case in titles.
    skip_words: Option<SkipWords>,
}

impl Localized {
    fn new(locale: Locale) -> Self {
        let term = |term| locale.term(term, TermForm::Long, false).to_owned();
        let quotes = Quotes {
            outer: [Term::OpenQuote, Term::CloseQuote].map(term),
            inner: [Term::OpenInnerQuote, Term::CloseInnerQuote].map(term),
        };
        let skip_words = locale.skip_words().map(SkipWords::new);
        Localized {
            locale,
            quotes,
            skip_words,
        }
    }
}

/// What stays the same for all cites of a document.
#[derive(Debug)]
pub struct Setup<'a> {
    pub style: &'a Style,
    /// The language of the document.
    pub main: Localized,
    /// CSL-M: the languages of the style.
    pub others: Vec<Localized>,
    /// The short forms that the user has chosen.
    pub abbreviations: Option<Abbreviations>,
    /// The versions of fields that are shown, if the user has chosen any.
    pub multilingual: Option<Multilingual>,
    /// The same together with what the style wants.
    pub wanted: Option<Wanted>,
    /// CSL-M: the variants of modules that the style prefers.
    pub preference: Box<str>,
    pub name_orders: NameOrders,
    /// Addresses and identifiers become links.
    pub links: bool,
    pub limits: Limits,
    pub needs: Needs,
}

impl<'a> Setup<'a> {
    /// `merge` puts the locale of a language together.
    pub fn new(
        style: &'a Style,
        lang: &Lang,
        merge: impl Fn(&Lang) -> Locale,
        limits: Limits,
    ) -> Self {
        let localized = |lang: &Lang| Localized::new(merge(lang));
        let main = localized(lang);
        Setup {
            style,
            preference: main.locale.jurisdiction_preference().into(),
            name_orders: NameOrders::new(style.locales.iter().chain([&main.locale])),
            main,
            others: style.languages.iter().map(localized).collect(),
            abbreviations: None,
            multilingual: None,
            wanted: Wanted::new(None, &style.tags, lang),
            links: false,
            limits,
            needs: Needs::of(style),
        }
    }

    /// The language with a number from [`Languages`](crate::lang::Languages).
    pub fn localized(&self, number: u8) -> &Localized {
        let index = usize::from(number).checked_sub(1);
        let other = index.and_then(|index| self.others.get(index));
        other.unwrap_or(&self.main)
    }

    /// The layout for the language of a reference, and the number of the
    /// language in which it is rendered.
    pub fn layout<'s>(
        &self,
        section: &'s Section,
        reference: &Reference,
    ) -> Option<(&'s Layout, u8)> {
        let last = section.layouts.last().map(|layout| (layout, 0));
        if section.layouts.len() < 2 {
            return last;
        }
        let Some(lang) = language(reference) else {
            return last;
        };
        let find = |layout: &'s Layout| {
            let number = self.style.languages.find(layout.languages?, &lang)?;
            Some((layout, number))
        };
        section.layouts.iter().find_map(find).or(last)
    }
}

/// The language in which a work first appeared.
fn language(reference: &Reference) -> Option<Lang> {
    let Some(Field::Text(span)) = reference.field(Variable::Language) else {
        return None;
    };
    let text = reference.get(*span);
    Lang::parse(split_language(text).map_or(text, |(_, original)| original))
}

/// A reference and what its place in the document adds to it.
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    pub reference: &'a Reference,
    pub locator: &'a str,
    pub label: Term,
    /// CSL-M: the date and the text behind the locator.
    pub locator_extra: &'a str,
    /// Empty if the references are not numbered.
    pub citation_number: &'a str,
    /// Where a cite stands in the document. Unset in the bibliography.
    pub standing: Option<Standing>,
    /// The number of the note with the first cite, or an empty text.
    pub first_note: &'a str,
    pub in_container: InContainer,
    /// The number of the note with the first cite from the container.
    pub first_container_note: &'a str,
    /// What tells the cite from others.
    pub detail: Option<&'a Detail>,
    /// Name options can differ between citations and the bibliography.
    pub in_bibliography: bool,
    /// Replaces names that the entry before has as well.
    pub substitute: Option<Substitute<'a>>,
    /// Whether the first names are left out, for example because they stand in
    /// an earlier cite, or are all that is rendered.
    pub authors: Authors,
    /// The result is compared with other cites. The date of a visit to a
    /// website tells no works apart, so it is left out.
    pub is_compared: bool,
    /// Starts with a capital if the first text is a term, as in "Ibid.". A
    /// citation number in front of it does not count.
    pub capitalize: bool,
    /// The result is not shown but compared, see [`sort`].
    pub sort: Option<&'a SortKey>,
    /// The number of the language in which the reference is rendered.
    pub language: u8,
    /// CSL-M: empty if the style does not ask for it.
    pub near: Near<'a>,
}

impl<'a> Item<'a> {
    pub fn new(reference: &'a Reference) -> Self {
        Item {
            reference,
            locator: "",
            label: Term::Page,
            locator_extra: "",
            citation_number: "",
            standing: None,
            first_note: "",
            in_container: InContainer::default(),
            first_container_note: "",
            detail: None,
            in_bibliography: false,
            substitute: None,
            authors: Authors::Shown,
            is_compared: false,
            capitalize: false,
            sort: None,
            language: 0,
            near: Near::default(),
        }
    }

    /// What tells the cite from others apart from given names. Sort keys never
    /// have it, because the letters behind the years follow the order.
    fn own_detail(&self) -> Option<&'a Detail> {
        self.detail.filter(|_| self.sort.is_none())
    }

    /// The letters behind the year that this document needs.
    fn year_suffix(&self) -> &'a str {
        self.own_detail().map_or("", |detail| &detail.year_suffix)
    }

    /// A date and its text if it could not be read.
    fn date(&self, variable: Variable) -> Option<(Date, &'a str)> {
        if variable == Variable::LocatorDate {
            return Some((split_date(self.locator_extra).0?, ""));
        }
        let field = self.reference.date(variable)?;
        let literal = self.reference.get(field.literal);
        if field.date.start.is_empty() && self.sort.is_some() {
            // Text cannot be compared with dates, but its year can.
            return Some((Date::with_year_in(literal), literal));
        }
        Some((field.date, literal))
    }

    /// The text of a variable, or an empty one if it has none.
    fn text(&self, variable: Variable) -> &'a str {
        let field = |variable| match self.reference.field(variable) {
            Some(Field::Text(span)) => self.reference.get(*span),
            _ => "",
        };
        match variable {
            Variable::Locator => self.locator.trim(),
            Variable::LocatorExtra => split_date(self.locator_extra).1,
            Variable::Country => {
                let jurisdiction = field(Variable::Jurisdiction);
                jurisdiction.split(':').next().unwrap_or_default().trim()
            }
            Variable::LanguageName | Variable::LanguageNameOriginal => {
                match split_language(field(Variable::Language)) {
                    Some((translation, _)) if variable == Variable::LanguageName => translation,
                    Some((_, original)) => original,
                    None => field(variable),
                }
            }
            Variable::CitationNumber => self.citation_number,
            Variable::FirstReferenceNoteNumber => self.first_note,
            Variable::FirstContainerReferenceNoteNumber => self.first_container_note,
            // A suffix in the data was made for another document.
            Variable::YearSuffix => self.year_suffix(),
            Variable::PageFirst if field(variable).is_empty() => {
                crate::number::first_page(field(Variable::Page))
            }
            _ => field(variable),
        }
    }

    /// The length of the text that a variable is a part of, if it is one.
    #[inline(always)]
    fn length_of_whole(&self, variable: Variable) -> usize {
        match variable {
            Variable::LocatorExtra => self.locator_extra.len(),
            Variable::Country => self.text(Variable::Jurisdiction).len(),
            Variable::LanguageName | Variable::LanguageNameOriginal => {
                self.text(Variable::Language).len()
            }
            Variable::PageFirst => self.text(Variable::Page).len(),
            _ => 0,
        }
    }

    fn case_rules<'s>(&self, setup: &'s Setup) -> CaseRules<'s> {
        self.case_rules_of(self.text(Variable::Language).trim(), setup)
    }

    /// The rules for a text in the language `own`, which can be empty.
    fn case_rules_of<'s>(&self, own: &str, setup: &'s Setup) -> CaseRules<'s> {
        // The user can choose another language than the style.
        let default = || setup.main.locale.lang().unwrap_or("en");
        let lang = if own.is_empty() { default() } else { own };
        let lang = split_language(lang).map_or(lang, |(_, original)| original);
        // Some programs store a name such as "English", or several languages.
        let mut words = lang.split(|c: char| !c.is_alphabetic());
        let lang = words.find(|word| !word.is_empty()).unwrap_or_default();
        let is = |names: &[&str]| names.iter().any(|name| lang.eq_ignore_ascii_case(name));
        // The names of cases and laws have capitals of their own.
        let is_legal = setup.style.csl_m && has_jurisdiction(self.reference);
        CaseRules {
            english: is(&["en", "eng", "english"]) && !is_legal,
            turkic: is_turkic(lang),
            skip_words: if setup.style.csl_m {
                setup.localized(self.language).skip_words.as_ref()
            } else {
                None
            },
        }
    }
}

/// Whether a code or name stands for a language that has an i without a dot.
fn is_turkic(lang: &str) -> bool {
    if !lang.starts_with(['t', 'T', 'a', 'A']) {
        return false;
    }
    let lang = lang.split(['-', '_']).next().unwrap_or_default();
    let names = ["tr", "tur", "turkish", "az", "aze", "azerbaijani"];
    names.iter().any(|name| lang.eq_ignore_ascii_case(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameKind {
    Root,
    /// Groups and macros, which are left out if all their variables are empty.
    Group,
    Branch,
    Substitute,
    /// The content of `cs:alternative`.
    Alternative,
}

/// An element whose children are being rendered.
#[derive(Clone, Copy, Debug)]
struct Frame {
    kind: FrameKind,
    /// The element itself.
    node: u32,
    /// The next child, and the end of all children.
    next: u32,
    end: u32,
    piece: Piece,
    /// What stands between the children, and where the first of them begins.
    /// Branches and `cs:substitute` take both from the element around them.
    delimiter: Sym,
    first: Place,
    /// A variable was asked for, and one had a value.
    called: bool,
    valued: bool,
    /// Unlike `valued`, this does not count a group that only has a term.
    known: bool,
    /// Ends as soon as there is any text: `cs:substitute`, and each branch of a
    /// `cs:choose` in it.
    replaces: bool,
    labels: Labels,
    /// CSL-M: the number of the language around the element.
    language: u8,
}

/// CSL-M: what an element changes about the labels within it.
#[derive(Clone, Copy, Debug, Default)]
struct Labels {
    form: Option<TermForm>,
    capitalize: bool,
}

impl Labels {
    /// The form of a label that asks for `own`. A static one never changes.
    fn form_for(&self, own: TermForm) -> TermForm {
        match own {
            TermForm::Static => own,
            _ => self.form.unwrap_or(own),
        }
    }
}

/// Where the output of an element begins.
#[derive(Clone, Copy, Debug, Default)]
struct Piece {
    /// In front of the delimiter that separates it from the last element.
    start: Place,
    /// Behind its prefix.
    content: Place,
}

/// Where the output of the first `cs:names` stands. It tells whether two cites
/// have the same authors.
#[derive(Clone, Copy, Debug, Default)]
enum FirstNames {
    #[default]
    None,
    /// Being rendered, with this number of frames around it.
    Open {
        depth: usize,
        /// In front of the delimiter that separates it from other elements.
        start: Place,
        content: Place,
    },
    Done {
        content: Place,
        end: Place,
    },
}

/// Splits what stands behind the "|" of a locator into a date and a text.
fn split_date(extra: &str) -> (Option<Date>, &str) {
    // Anything else would be a guess.
    let is_complete = |text: &&str| {
        let mut bytes = text.bytes().enumerate();
        bytes.all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    };
    let date = extra.get(..10).filter(is_complete).and_then(Date::parse);
    match date.filter(|date| date.start.day > 0 && date.start.month > 0) {
        Some(date) => {
            let text = extra.get(10..).unwrap_or_default().trim_start();
            let text = text.strip_prefix(',').unwrap_or(text);
            (Some(date), text.trim())
        }
        None => (None, extra.trim()),
    }
}

/// Memory that is used again for every cite.
#[derive(Debug, Default)]
pub struct Memory {
    first_names: FirstNames,
    /// The place of each of these names, and of the list with all of them.
    shown_names: Vec<Range<Place>>,
    name_list: Option<Range<Place>>,
    /// The same names as they are in the data, for the next entry.
    pub entry_names: EntryNames,
    /// The place of the year suffix, with its format but without a delimiter.
    pub year_suffix: Range<Place>,
    /// All lists of names, if the cite is compared with others.
    pub lists: Vec<NameList>,
    /// The number of tests for `disambiguate`.
    pub conditions: usize,
    /// Names were counted instead of shown.
    counts_names: bool,
    /// CSL-M: the label that was rendered last.
    near_label: Option<number::NearLabel>,
    /// CSL-M: the form that `cs:number` asks for in the labels within it.
    form_in_number: Option<TermForm>,
    /// CSL-M: the gender that `cs:number` asks for.
    gender: Option<Gender>,
    /// CSL-M: the groups on trial, and the length of the output up to the last
    /// number.
    trials: Vec<trial::Trial>,
    number_end: usize,
    /// CSL-M: the length of the output up to the last group that has passed a
    /// test, and whether a number stands in front of this group.
    passed: Option<(usize, bool)>,
    /// CSL-M: the style has asked for the label of the pages, so it takes care
    /// of this label itself.
    knows_page_label: bool,
    /// CSL-M: the variable of the current list of names, and the number of its
    /// first name.
    list_of_names: Option<(Variable, u32)>,
    /// CSL-M: what a cite tells the next one.
    pub series: Series,
    /// The work that was needed.
    pub work: usize,
    frames: Vec<Frame>,
    /// Variables that stand in for empty names and are left out from then on.
    used: Vec<Variable>,
    /// Text that is put together before it is added to the output.
    text: String,
    given: String,
}

impl Memory {
    /// The place of the first names of the cite that was rendered last.
    pub fn names(&self) -> Range<Place> {
        match self.first_names {
            FirstNames::Done { content, end } => content..end,
            _ => Place::default()..Place::default(),
        }
    }
}

/// Renders the elements `nodes` for a cite and adds the result to `out`.
/// Returns the place where the first of them ends.
pub fn render(
    setup: &Setup,
    item: &Item,
    nodes: Range<u32>,
    memory: &mut Memory,
    out: &mut Buffer,
) -> Result<Place> {
    let end = Walker::new(setup, item, memory, out).run(nodes)?;
    out.language = 0;
    Ok(end)
}

struct Walker<'a> {
    setup: &'a Setup<'a>,
    item: &'a Item<'a>,
    locale: &'a Locale,
    case_rules: CaseRules<'a>,
    memory: &'a mut Memory,
    out: &'a mut Buffer,
    /// Reading a text counts as well, and that needs no `&mut self`.
    work: Cell<usize>,
    /// A term is the first word if nothing but affixes stands behind this
    /// place, which is the start or the end of a citation number there.
    first_word: Place,
    /// Number of `cs:substitute` around the current element.
    substitutes: usize,
    /// The next year gets the year suffix.
    wants_suffix: bool,
    /// CSL-M: replaces macros of the style.
    module: Option<&'a Module>,
    /// CSL-M: the language that the last test for one has found.
    found_language: Option<u8>,
    /// CSL-M: within `cs:alternative` or in what stands there.
    in_alternative: bool,
    /// CSL-M: the year that a reader knows from the number of the volume.
    year_of_volume: Option<i32>,
    /// What short forms make superfluous in the institutions of a variable.
    repeated: Vec<(Variable, &'a str)>,
    /// The one for the current variable.
    repeated_here: &'a str,
}

impl<'a> Walker<'a> {
    fn new(
        setup: &'a Setup<'a>,
        item: &'a Item<'a>,
        memory: &'a mut Memory,
        out: &'a mut Buffer,
    ) -> Self {
        memory.frames.clear();
        memory.used.clear();
        memory.first_names = FirstNames::None;
        memory.shown_names.clear();
        memory.name_list = None;
        memory.year_suffix = Range::default();
        memory.lists.clear();
        memory.conditions = 0;
        memory.counts_names = false;
        memory.near_label = None;
        memory.form_in_number = None;
        memory.knows_page_label = false;
        memory.trials.clear();
        memory.number_end = 0;
        memory.passed = None;
        memory.entry_names = EntryNames::default();
        let has_suffix = !item.year_suffix().is_empty();
        out.language = item.language;
        Walker {
            setup,
            item,
            locale: &setup.localized(item.language).locale,
            case_rules: item.case_rules(setup),
            memory,
            out,
            work: Cell::new(0),
            first_word: Place::default(),
            substitutes: 0,
            wants_suffix: has_suffix && setup.needs.has_implicit_suffix,
            module: setup.style.module(&setup.preference, item.reference),
            found_language: None,
            in_alternative: false,
            year_of_volume: None,
            repeated: Vec::new(),
            repeated_here: "",
        }
    }

    fn run(&mut self, nodes: Range<u32>) -> Result<Place> {
        let place = self.out.place();
        let (mut first_depth, mut first_end) = (None, None);
        self.first_word = place;
        self.memory.frames.push(Frame {
            kind: FrameKind::Root,
            node: nodes.start,
            next: nodes.start,
            end: nodes.end,
            piece: Piece {
                start: place,
                content: place,
            },
            delimiter: Sym::default(),
            first: place,
            called: false,
            valued: false,
            known: false,
            replaces: false,
            labels: Labels::default(),
            language: self.out.language,
        });
        loop {
            let depth = self.memory.frames.len();
            if first_end.is_none() && first_depth.is_some_and(|first| depth <= first) {
                first_end = Some(self.out.place());
            }
            let Some(frame) = self.memory.frames.last_mut() else {
                break;
            };
            let index = frame.next;
            let node = self.setup.style.nodes.get(index as usize);
            let is_replaced = frame.replaces && self.out.has_text_since(frame.piece.content);
            match node.filter(|_| index < frame.end && !is_replaced) {
                Some(node) => {
                    frame.next = node.end.max(index + 1);
                    if first_depth.is_none() && node.kind != Kind::Choose {
                        first_depth = Some(depth);
                    }
                    self.charge(1)?;
                    self.check_size(0)?;
                    self.node(index, node)?;
                }
                None => self.finish(),
            }
        }
        self.memory.work = self.work.get();
        Ok(first_end.unwrap_or(place))
    }

    /// Counts work that is only checked with the next step.
    #[inline(always)]
    fn count(&self, work: usize) {
        self.work.set(self.work.get().saturating_add(work));
    }

    /// The text of a variable, or an empty one if it has none. A style can read
    /// a long text in every element without showing it, so that is counted.
    fn read(&self, variable: Variable) -> &'a str {
        let text = self.item.text(variable);
        let length = text.len() + self.item.length_of_whole(variable);
        if length >= BYTES_PER_STEP {
            self.count(length / BYTES_PER_STEP);
        }
        if length == 0
            && matches!(variable, Variable::Jurisdiction | Variable::Country)
            && self.setup.style.csl_m
        {
            return default_jurisdiction(self.item.reference).unwrap_or("");
        }
        text
    }

    /// Counts work. This runs for every element and every test, so it does
    /// nothing else.
    #[inline(always)]
    fn charge(&mut self, work: usize) -> Result<()> {
        self.count(work);
        if self.work.get() > self.setup.limits.render_steps {
            return Err(too_much_work(&self.setup.limits));
        }
        Ok(())
    }

    /// Checks whether `more` bytes can be added to the output.
    fn check_size(&self, more: usize) -> Result<()> {
        let most = self.setup.limits.output_bytes;
        if self.out.text.len().saturating_add(more) > most {
            return Err(too_much_output(most));
        }
        Ok(())
    }

    fn node(&mut self, index: u32, node: &Node) -> Result<()> {
        let around = self.out.language;
        let is_default = |(_, extra): &(u32, Extra)| *extra == Extra::DefaultLocale;
        let is_switched = around != 0
            && matches!(
                node.kind,
                Kind::Term { .. } | Kind::OwnTerm { .. } | Kind::Date { .. }
            )
            && self.setup.style.extras(index).iter().any(is_default);
        if is_switched {
            self.speak(0);
        }
        let result = self.element(index, node);
        if is_switched {
            self.speak(around);
        }
        result
    }

    /// This runs for every element, so it should not be a call of its own.
    #[inline(always)]
    fn element(&mut self, index: u32, node: &Node) -> Result<()> {
        let style = self.setup.style;
        let children = index + 1..node.end;
        match node.kind {
            Kind::Variable { variable, .. } if number::can_have_ranges(variable) => {
                self.number(node, variable, None)
            }
            Kind::Variable { variable, short }
                if self.item.reference.has_variants()
                    && self.versions(index, node, variable, short)? =>
            {
                Ok(())
            }
            Kind::Variable {
                variable: Variable::CitationLabel,
                ..
            } => self.label_of_work(node),
            Kind::Variable {
                variable: Variable::Title,
                short,
            } if style.csl_m => self.title(index, node, short),
            Kind::Variable { variable, short } => {
                let text = self.variable(variable, short);
                if variable == Variable::YearSuffix {
                    let start = self.behind_delimiter();
                    self.leaf(node, text)?;
                    self.memory.year_suffix = start..self.out.place();
                    return Ok(());
                }
                match variable {
                    Variable::Url => return self.address(node, text, Identifier::Url),
                    Variable::Doi => {
                        let text = address::doi(text, style.strings.get(node.prefix));
                        return self.address(node, &text, Identifier::Doi);
                    }
                    Variable::Pmid if self.can_link(text, Identifier::Pmid) => {
                        return self.address(node, text, Identifier::Pmid);
                    }
                    Variable::Pmcid if self.can_link(text, Identifier::Pmcid) => {
                        return self.address(node, text, Identifier::Pmcid);
                    }
                    _ => {}
                }
                if style.csl_m && node.format.font_style.is_some() {
                    return self.leaf(&self.without_italics(node, text), text);
                }
                self.leaf(node, text)
            }
            Kind::Number { variable, form } => {
                self.memory.form_in_number = None;
                self.memory.gender = None;
                for (_, extra) in style.extras(index) {
                    match *extra {
                        Extra::LabelForm(form) => self.memory.form_in_number = Some(form),
                        Extra::Gender(gender) => self.memory.gender = Some(gender),
                        Extra::Substring(start) => {
                            return self.part_of_number(node, variable, start);
                        }
                        _ => {}
                    }
                }
                self.number(node, variable, Some(form))
            }
            Kind::Label {
                variable,
                form,
                has_form,
                plural,
            } => self.label(node, variable, (form, has_form), plural),
            Kind::OwnTerm { name, form, plural } => {
                let name = self.setup.style.strings.get(name);
                self.term(node, self.locale.own_term(name, form, plural))
            }
            Kind::Term { term, form, plural } => {
                self.term(node, self.locale.term(term, form, plural))
            }
            Kind::Value(text) => {
                self.lead(Lead::Value);
                let text = self.fixed(style.strings.get(text));
                self.in_own_case(|own| own.leaf(node, &text))
            }
            Kind::Group { delimiter } => {
                if !style.extras.is_empty()
                    && (!self.enter_group(index)? || self.subgroups(index, node, &children)?)
                {
                    return Ok(());
                }
                self.group(index, node, children, delimiter);
                Ok(())
            }
            Kind::Macro(called) => {
                if let Some(nodes) = style.macro_nodes(called, self.module) {
                    self.group(index, node, nodes, Sym::default());
                }
                Ok(())
            }
            Kind::Choose => self.choose(children),
            Kind::Date { variable, date } => self.date(node, variable, date),
            Kind::Names(names) => self.names(index, node, names),
            Kind::Alternative => {
                self.alternative(index, node, children);
                Ok(())
            }
            Kind::AlternativeText => self.alternative_text(node),
            _ => Ok(()),
        }
    }

    /// Takes the terms and quotation marks from the language with this number.
    fn speak(&mut self, language: u8) {
        if language != self.out.language {
            self.out.language = language;
            self.locale = &self.setup.localized(language).locale;
        }
    }

    /// Starts the first branch whose condition holds.
    fn choose(&mut self, branches: Range<u32>) -> Result<()> {
        let nodes = &self.setup.style.nodes;
        let mut index = branches.start;
        while let Some(branch) = nodes.get(index as usize).filter(|_| index < branches.end) {
            self.charge(1)?;
            self.found_language = None;
            let holds = match branch.kind {
                Kind::Branch(Some(condition)) => self.holds(condition)?,
                kind => kind == Kind::Branch(None),
            };
            if holds {
                self.transparent(FrameKind::Branch, index, index + 1..branch.end);
                if let Some(language) = self.found_language {
                    self.speak(language);
                }
                break;
            }
            index = branch.end.max(index + 1);
        }
        Ok(())
    }

    /// Whether a group is shown, or at least tried.
    #[inline(never)]
    fn enter_group(&mut self, index: u32) -> Result<bool> {
        if self.is_left_out(index)? {
            // The group around it sees a variable without a value.
            if let Some(frame) = self.memory.frames.last_mut() {
                frame.called = true;
            }
            return Ok(false);
        }
        self.begin_trial(index)?;
        Ok(true)
    }

    fn group(&mut self, index: u32, node: &Node, children: Range<u32>, delimiter: Sym) {
        let piece = self.begin(node);
        self.memory.frames.push(Frame {
            kind: FrameKind::Group,
            node: index,
            next: children.start,
            end: children.end,
            piece,
            delimiter,
            first: piece.content,
            called: false,
            valued: false,
            known: false,
            replaces: false,
            labels: self.labels(index),
            language: self.out.language,
        });
    }

    /// What applies to the labels at this place.
    fn current_labels(&self) -> Labels {
        let frame = self.memory.frames.last();
        frame.map_or_else(Labels::default, |frame| frame.labels)
    }

    /// What applies to labels within an element. The form that the outermost
    /// element asks for wins.
    fn labels(&self, node: u32) -> Labels {
        if self.setup.style.extras.is_empty() {
            Labels::default()
        } else {
            self.changed_labels(node)
        }
    }

    #[inline(never)]
    fn changed_labels(&self, node: u32) -> Labels {
        let mut labels = self.current_labels();
        for (_, extra) in self.setup.style.extras(node) {
            match *extra {
                Extra::LabelForm(form) => labels.form = labels.form.or(Some(form)),
                Extra::LabelCapitalizeIfFirst => labels.capitalize = true,
                _ => {}
            }
        }
        labels
    }

    /// Starts an element whose children count as those of the one around it.
    fn transparent(&mut self, kind: FrameKind, index: u32, children: Range<u32>) {
        let place = self.out.place();
        self.substitutes += usize::from(kind == FrameKind::Substitute);
        if let Some(&outer) = self.memory.frames.last() {
            self.memory.frames.push(Frame {
                replaces: match kind {
                    FrameKind::Substitute => true,
                    FrameKind::Branch => outer.replaces,
                    _ => false,
                },
                kind,
                node: index,
                next: children.start,
                end: children.end,
                piece: Piece {
                    start: place,
                    content: place,
                },
                called: false,
                valued: false,
                known: false,
                language: self.out.language,
                ..outer
            });
        }
    }

    /// Ends the last frame.
    fn finish(&mut self) {
        let Some(frame) = self.memory.frames.pop() else {
            return;
        };
        self.speak(frame.language);
        let (mut called, mut valued) = (frame.called, frame.valued);
        let mut known = frame.known;
        match frame.kind {
            FrameKind::Group => {
                let is_empty = called && !valued;
                let Piece { start, content } = frame.piece;
                if is_empty {
                    self.out.cut(start);
                    self.forget_lead(start);
                }
                let verdict = if self.setup.style.extras.is_empty() {
                    Verdict::Untested
                } else {
                    self.end_trial(frame.node, start, content)
                };
                if verdict == Verdict::Fails {
                    called = true;
                    valued = false;
                    known = false;
                } else if !is_empty {
                    let node = self.setup.style.nodes.get(frame.node as usize);
                    // For the element around it, a group is like a variable.
                    let has_text = node.is_some_and(|node| self.end(node, frame.piece));
                    valued |= has_text;
                    called |= has_text;
                }
                if let (Verdict::Passes { follows_number }, true) = (verdict, valued) {
                    self.memory.passed = Some((self.out.text.len(), follows_number));
                }
            }
            FrameKind::Substitute => {
                self.substitutes -= 1;
                self.end_names(known);
            }
            FrameKind::Alternative => self.in_alternative = false,
            FrameKind::Root => {
                // A key is what a call to its macro would show, and that is
                // nothing if none of its variables has a value.
                let key = self.item.sort;
                let is_macro = key.is_some_and(|key| matches!(key.by, SortBy::Macro(_)));
                if is_macro && called && !valued {
                    self.out.cut(frame.piece.start);
                }
            }
            FrameKind::Branch => {}
        }
        if let Some(outer) = self.memory.frames.last_mut() {
            outer.called |= called;
            outer.valued |= valued;
            outer.known |= known;
        }
    }

    /// The place where the next element begins if it is not empty.
    fn behind_delimiter(&self) -> Place {
        let mut place = self.out.place();
        if let Some(frame) = self.memory.frames.last()
            && self.out.has_text_since(frame.first)
            && !frame.delimiter.is_empty()
        {
            // `begin` writes the delimiter as one piece.
            place.text += self.setup.style.strings.get(frame.delimiter).len();
            place.marks += 1;
        }
        place
    }

    /// Writes what stands in front of the content of an element.
    fn begin(&mut self, node: &Node) -> Piece {
        let strings = &self.setup.style.strings;
        let start = self.out.place();
        if let Some(frame) = self.memory.frames.last()
            && self.out.has_text_since(frame.first)
        {
            self.out.affix(strings.get(frame.delimiter));
        }
        let prefix = self.fixed(strings.get(node.prefix));
        self.out.open(&node.format, &prefix);
        let content = self.out.place();
        Piece { start, content }
    }

    /// Writes what stands behind the content of an element. If there is none,
    /// everything since `begin` is removed. Returns whether there was any.
    fn end(&mut self, node: &Node, piece: Piece) -> bool {
        self.change(&node.format, piece.content);
        if !self.out.has_text_since(piece.content) {
            self.out.cut(piece.start);
            return false;
        }
        let suffix = self.fixed(self.setup.style.strings.get(node.suffix));
        self.out.close(&node.format, &suffix);
        true
    }

    /// Applies the parts of a format that change the text itself.
    fn change(&mut self, format: &Format, from: Place) {
        if format.strip_periods || format.text_case.is_some() {
            // Nested macros may change the same text many times.
            self.count((self.out.text.len() - from.text) / BYTES_PER_STEP);
        }
        if format.strip_periods {
            self.out.strip_periods(from);
        }
        if let Some(case) = format.text_case {
            self.out.change_case(from, case, self.case_rules);
        }
    }

    /// Renders what the style and the locale say themselves. The case of its
    /// letters depends on the language of the locale, and not on that of the
    /// reference. Where they want title case, they have it in any language.
    fn in_own_case<T>(&mut self, render: impl FnOnce(&mut Self) -> T) -> T {
        let own = CaseRules {
            english: true,
            turkic: self.locale.lang().is_some_and(is_turkic),
            ..self.case_rules
        };
        let of_reference = std::mem::replace(&mut self.case_rules, own);
        let result = render(self);
        self.case_rules = of_reference;
        result
    }

    /// Renders an element without children.
    fn leaf(&mut self, node: &Node, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let piece = self.begin(node);
        self.text(text)?;
        if self.substitutes > 0 {
            self.record_name(piece.content, &[text]);
        }
        self.end(node, piece);
        Ok(())
    }

    fn can_link(&self, text: &str, identifier: Identifier) -> bool {
        self.setup.links && identifier.accepts(text)
    }

    /// Renders an address or an identifier, in which markup has no meaning.
    fn address(&mut self, node: &Node, text: &str, identifier: Identifier) -> Result<()> {
        if !self.can_link(text, identifier) {
            return self.plain(node, text);
        }
        let piece = self.unformatted(node, text, Some(identifier))?;
        let prefix = self.setup.style.strings.get(node.prefix);
        self.out.link(piece.content, address::start_in(prefix));
        Ok(())
    }

    /// Renders text in which markup has no meaning.
    fn plain(&mut self, node: &Node, text: &str) -> Result<()> {
        if !text.is_empty() {
            self.unformatted(node, text, None)?;
        }
        Ok(())
    }

    fn unformatted(
        &mut self,
        node: &Node,
        text: &str,
        linked: Option<Identifier>,
    ) -> Result<Piece> {
        let piece = self.begin(node);
        self.charge(text.len() / BYTES_PER_STEP)?;
        self.check_size(text.len())?;
        if linked.is_some() || self.setup.needs.strips_periods {
            self.out.address(text, linked);
        } else {
            self.out.content(text);
        }
        self.end(node, piece);
        Ok(piece)
    }

    /// Renders a term, which may be the first word of a footnote or an entry.
    fn term(&mut self, node: &Node, text: &str) -> Result<()> {
        if self.setup.style.csl_m && !text.is_empty() {
            self.lead(Lead::of_term(text));
        }
        let is_first = !self.out.has_content_since(self.first_word);
        let start = self.out.place();
        let text = &self.fixed(text);
        self.in_own_case(|own| {
            own.leaf(node, text)?;
            if own.item.capitalize && is_first && node.format.text_case.is_none() {
                let case = TextCase::CapitalizeFirst;
                own.out.change_case(start, case, own.case_rules);
            }
            Ok(())
        })
    }

    /// Adds text that can contain markup and quotation marks.
    fn text(&mut self, text: &str) -> Result<()> {
        self.charge(text.len() / BYTES_PER_STEP)?;
        let narrow = self.setup.style.csl_m.then(|| with_set_spaces(text));
        let text = narrow.as_deref().unwrap_or(text);
        self.check_size(text.len())?;
        let quotes = &self.setup.localized(self.out.language).quotes;
        self.out.rich(text, quotes);
        Ok(())
    }

    /// Renders the label of a reference, which is its whole cite in some
    /// styles. The year suffix belongs to it like to a year.
    fn label_of_work(&mut self, node: &Node) -> Result<()> {
        let mut text = std::mem::take(&mut self.memory.text);
        text.clear();
        self.write_label(&mut text);
        if self.call(Variable::CitationLabel, !text.is_empty()) {
            if std::mem::take(&mut self.wants_suffix) {
                text.push_str(self.item.year_suffix());
            }
            self.leaf(node, &text)?;
        }
        self.memory.text = text;
        Ok(())
    }

    /// Writes the label from the data, or a new one if there is none.
    fn write_label(&self, out: &mut String) {
        match self.read(Variable::CitationLabel) {
            "" => label::write(self.item.reference, out),
            text => out.push_str(text),
        }
    }

    /// Notes that an element asks for a variable. Returns whether it may be
    /// rendered.
    fn call(&mut self, variable: Variable, has_value: bool) -> bool {
        let has_value = has_value && !self.memory.used.contains(&variable);
        if let Some(frame) = self.memory.frames.last_mut() {
            frame.called = true;
            // The suffix comes from the processor. Without this exception,
            // common styles would lose the "n.d." that they put next to it.
            frame.valued |= has_value || variable == Variable::YearSuffix;
            frame.known |= has_value;
        }
        if has_value && self.substitutes > 0 {
            self.memory.used.push(variable);
        }
        has_value
    }

    /// CSL-M: the class that the style gives to the court of a reference.
    fn court_class(&self) -> &'a str {
        let reference = self.item.reference;
        let court = match reference.field(Variable::Authority) {
            Some(&Field::Names { first, count }) => {
                let name = reference.names(first, count).first();
                let name = reference.original_name(first).or(name);
                name.map_or("", |name| reference.get(name.literal))
            }
            _ => self.read(Variable::Authority),
        };
        let country = self.read(Variable::Country);
        self.locale.court_class(country, court.trim())
    }

    /// The text of a variable for `cs:text`.
    fn variable(&mut self, variable: Variable, short: bool) -> &'a str {
        let text = if short {
            if variable == Variable::Jurisdiction && self.is_only_country() {
                // The group around it still depends on the variable.
                self.call(variable, !self.read(variable).is_empty());
                return "";
            }
            self.short(variable)
        } else {
            self.value(variable)
        };
        if self.setup.abbreviations.is_some() {
            return self.abbreviated(variable, text);
        }
        let is_shown = self.call(variable, !text.is_empty());
        if is_shown { text } else { "" }
    }

    /// CSL-M: whether `country` already shows all of the jurisdiction. Styles
    /// put the short forms of both side by side.
    fn is_only_country(&self) -> bool {
        let jurisdiction = self.read(Variable::Jurisdiction);
        self.setup.style.csl_m && !jurisdiction.contains(':')
    }

    /// Follows the commands in a short form.
    #[inline(never)]
    fn abbreviated(&mut self, variable: Variable, text: &'a str) -> &'a str {
        let (command, text) = split(text);
        let is_shown = self.call(variable, !text.is_empty());
        self.leave_out(command.superfluous);
        // Checked with the next step.
        let steps = command.superfluous.len() / BYTES_PER_STEP;
        self.count(steps);
        let parts = command.superfluous.split(',');
        for (name, text) in parts.filter_map(|part| part.split_once(':')) {
            if let Some(variable) = Variable::parse(name.trim()) {
                self.repeated.retain(|(known, _)| *known != variable);
                self.repeated.push((variable, text.trim()));
            }
        }
        if is_shown { text } else { "" }
    }
}

#[cold]
fn too_much_work(limits: &Limits) -> Error {
    let most = limits.render_steps;
    Error::rendering(format!("one cite needs more than {most} steps"))
}

#[cold]
pub fn too_much_output(most: usize) -> Error {
    Error::rendering(format!("more than {most} bytes of output"))
}

/// How much text counts as one step.
const BYTES_PER_STEP: usize = 64;

/// Leaves out a tag at the start that shows nothing itself.
fn without_span(text: &str) -> &str {
    let mut tags = ["</span>", "<span class=\"nocase\">"].into_iter();
    tags.find_map(|tag| text.strip_prefix(tag)).unwrap_or(text)
}

/// A word of the locale that is added without looking for markup, with
/// typographic apostrophes as in all other text.
fn typeset(word: &str) -> Cow<'_, str> {
    if word.contains('\'') {
        Cow::Owned(word.replace('\'', "’"))
    } else {
        Cow::Borrowed(word)
    }
}

/// CSL-M: narrows the spaces that French puts in front of some marks and inside
/// of its quotation marks, so that no line ends there. Of two spaces in a row,
/// the first one becomes a no-break space, or HTML would only show one.
fn with_set_spaces(text: &str) -> Cow<'_, str> {
    let mut out = String::new();
    let mut copied = 0;
    for (at, _) in text.match_indices(' ') {
        let (front, behind) = text.split_at_checked(at).unwrap_or_default();
        let mark = behind.chars().nth(1);
        let next = behind.get(1..).unwrap_or_default();
        if without_span(next).starts_with(' ') && at >= copied {
            let end = text.len() - without_span(next).len() + 1;
            out.push_str(text.get(copied..at).unwrap_or_default());
            out.push('\u{a0}');
            out.push_str(text.get(at + 1..end).unwrap_or_default());
            copied = end;
        } else if at < copied {
            // The second one of a pair.
        } else if front.ends_with('«') || matches!(mark, Some(';' | ':' | '?' | '!' | '»')) {
            out.push_str(text.get(copied..at).unwrap_or_default());
            out.push('\u{202f}');
            copied = at + 1;
        }
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(text.get(copied..).unwrap_or_default());
    Cow::Owned(out)
}

#[cfg(test)]
mod tests;
