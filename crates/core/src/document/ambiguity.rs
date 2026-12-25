//! Finds references whose cites look the same and gives them details that tell
//! them apart.

mod given;
mod texts;

use given::{Names, WrittenName};
pub(super) use texts::Texts;

use std::collections::BTreeMap;
use std::mem;

use super::{Document, Source, Standing, source_at};
use crate::error::{Error, Limits, Result};
use crate::options::{CitationOptions, GivennameRule};
use crate::person::Person;
use crate::reference::{Field, Name, Reference};
use crate::render::detail::{Detail, Given, NameList, has_same_given_names, year_suffix};
use crate::renderer::{self, Renderer};
use crate::vocab::Variable;

/// The cite that is compared with others, without any detail.
#[derive(Debug)]
pub(super) struct ShortForm {
    /// Its number in [`Texts`].
    text: u32,
    lists: Box<[NameList]>,
    /// The number of tests for `disambiguate`.
    conditions: usize,
    /// The names that the cite shows, for each list. Empty if the style does
    /// not compare names in the whole document.
    names: Box<[Box<[WrittenName]>]>,
}

/// So many forms are kept for each reference. Real ones need two or three, but
/// thousands of names could fill the memory with as many forms.
const MOST_FORMS: usize = 8;

/// So many texts may be out of use, however short the document is.
const MOST_UNUSED: usize = 1000;

/// How much text counts as one step. All of it is kept until the next update,
/// so this also limits the memory.
const BYTES_PER_STEP: usize = 8;

/// The short form with a detail, which is kept for the next update.
#[derive(Debug)]
pub(super) struct Form {
    detail: Detail,
    text: u32,
    /// The number of tests for `disambiguate`.
    conditions: usize,
    /// The steps that it took. They count again whenever the form is used, so
    /// that an edited document reaches the limit just like a new one.
    work: usize,
    is_used: bool,
}

/// A reference and the detail that has been found for it so far. Every edit
/// makes one for each reference of the document, so it is small.
#[derive(Debug)]
struct Member<'s> {
    source: &'s Source,
    form: &'s ShortForm,
    /// The short form with the detail.
    text: u32,
    place: u32,
    /// The position in the bibliography.
    rank: u32,
    /// Most references need none.
    detail: Option<Box<Detail>>,
}

/// References whose cites all look the same. The names in front of `name` in
/// the list with the number `list` do not help.
#[derive(Debug)]
struct Set<'s> {
    members: Vec<Member<'s>>,
    list: usize,
    name: usize,
}

/// What names can do to tell cites apart. This does not depend on the order of
/// the bibliography, but the order can depend on the names.
#[derive(Default)]
pub(super) struct ByNames {
    /// For the reference at each place, the number of the text of its cite,
    /// and the detail in it.
    cites: Vec<Option<(u32, Option<Box<Detail>>)>>,
    /// The steps that it took.
    work: usize,
    /// Whether all texts were rendered again.
    is_new: bool,
}

impl Document<'_> {
    /// Tells references apart by their names. If this changes how they are
    /// sorted, their sort keys are forgotten.
    pub(super) fn disambiguate_names(&mut self, order: &[u32]) -> Result<ByNames> {
        let options = &self.style.citation_options;
        let has_suffix = options.disambiguate_add_year_suffix;
        let has_conditions = self.renderer.setup.needs.citation.conditions;
        let rules = Rules::new(options);
        if !(has_suffix || has_conditions || rules.adds_names || rules.adds_given) {
            return Ok(ByNames::default());
        }
        if self.renderer.setup.needs.citation.first_note {
            self.find_first_notes();
        }
        let is_new = self.forget_texts();
        self.add_short_forms(order, rules)?;
        self.forms.resize_with(self.sources.len(), Vec::new);
        if self.renderer.setup.needs.citation.citation_number {
            self.forms.iter_mut().for_each(Vec::clear);
        }
        let mut splitter = Splitter {
            work: Work::new(&self.renderer.setup.limits, order),
            renderer: &mut self.renderer,
            texts: &mut self.texts,
            forms: &mut self.forms,
            rules,
            conditions: 0,
        };
        let mut members = members(&self.sources, order);
        let mut names = Names::default();
        if rules.expands_all {
            splitter.expand_all(&mut members, &mut names)?;
        }
        let mut done = Vec::with_capacity(members.len());
        for set in sets(members, splitter.texts, &mut done) {
            splitter.by_names(set, &mut done)?;
        }
        if rules.expands_all && rules.adds_names {
            // Names were added that can be ambiguous as well.
            splitter.expand_all(&mut done, &mut names)?;
        }
        let work = splitter.work.done;
        let mut cites = Vec::new();
        cites.resize_with(self.sources.len(), || None);
        for member in done {
            if let Some(cite) = cites.get_mut(member.place as usize) {
                *cite = Some((member.text, member.detail));
            }
        }
        if rules.expands_all && self.style.has_sort_keys() {
            for (source, cite) in self.sources.iter_mut().zip(&cites) {
                let detail = cite.as_ref().and_then(|(_, detail)| detail.as_ref());
                // Most have no detail before or after an edit.
                if let Some(source) = source
                    && (source.detail.is_some() || detail.is_some())
                    && !has_same_given_names(source.detail.as_deref(), detail.map(|d| &**d))
                {
                    source.keys = [None, None];
                    source.rank = None;
                    source.detail = detail.cloned();
                    self.revision += 1;
                    source.revision = self.revision;
                }
            }
        }
        Ok(ByNames {
            cites,
            work,
            is_new,
        })
    }

    /// Sets the details of all references in the bibliography, whose order is
    /// also the order of the letters behind the years.
    pub(super) fn disambiguate(&mut self, by_names: ByNames, order: &[u32]) -> Result<()> {
        let ByNames {
            mut cites,
            work,
            is_new,
        } = by_names;
        if cites.is_empty() {
            return Ok(());
        }
        let options = &self.style.citation_options;
        let mut splitter = Splitter {
            work: Work {
                done: work,
                ..Work::new(&self.renderer.setup.limits, order)
            },
            renderer: &mut self.renderer,
            texts: &mut self.texts,
            forms: &mut self.forms,
            rules: Rules::new(options),
            conditions: 0,
        };
        let mut done = members(&self.sources, order);
        for member in &mut done {
            if let Some(cite) = cites.get_mut(member.place as usize).and_then(Option::take) {
                (member.text, member.detail) = cite;
            }
        }
        if splitter.renderer.setup.needs.citation.conditions {
            let members = mem::take(&mut done);
            for set in sets(members, splitter.texts, &mut done) {
                splitter.by_conditions(set, &mut done)?;
            }
        }
        if options.disambiguate_add_year_suffix {
            let members = mem::take(&mut done);
            for mut set in sets(members, splitter.texts, &mut done) {
                for (index, member) in set.iter_mut().enumerate() {
                    member.detail.get_or_insert_default().year_suffix = year_suffix(index);
                }
                done.append(&mut set);
            }
        }
        if is_new {
            splitter.texts.set_needed();
        }
        let mut details: Vec<Option<Box<Detail>>> = Vec::new();
        details.resize_with(self.sources.len(), || None);
        for member in done {
            if let Some(detail) = details.get_mut(member.place as usize) {
                *detail = member.detail.filter(|detail| **detail != Detail::default());
            }
        }

        for forms in &mut self.forms {
            forms.retain_mut(|form| mem::take(&mut form.is_used));
        }
        for (source, detail) in self.sources.iter_mut().zip(details) {
            if let Some(source) = source.as_mut().filter(|source| source.detail != detail) {
                source.detail = detail;
                self.revision += 1;
                source.revision = self.revision;
            }
        }
        Ok(())
    }

    /// Cites that name different notes can be told apart, so these numbers
    /// belong to the short forms.
    fn find_first_notes(&mut self) {
        let mut notes = vec![0; self.sources.len()];
        // From back to front, so that the first one stays.
        for placed in self
            .citations
            .iter()
            .rev()
            .filter(|placed| placed.note != 0)
        {
            for cite in &placed.cites {
                let law = source_at(&self.sources, cite.source).and_then(|source| source.law);
                if let Some(note) = notes.get_mut(law.unwrap_or(cite.source) as usize) {
                    *note = placed.note;
                }
            }
        }
        for (place, source) in self.sources.iter_mut().enumerate() {
            let Some(source) = source else {
                continue;
            };
            let work = source.law.map_or(place, |law| law as usize);
            let note = notes.get(work).copied().unwrap_or(0);
            if source.first_note != note {
                source.first_note = note;
                source.short_form = None;
                if let Some(forms) = self.forms.get_mut(place) {
                    forms.clear();
                }
            }
        }
    }

    /// Texts that are no longer in use stay in memory. If there are too many
    /// of them, all are forgotten and those in use are rendered again.
    fn forget_texts(&mut self) -> bool {
        let forms = self.sources.iter().flatten();
        let forms = forms.filter_map(|source| source.short_form.as_deref());
        // Names that the short form hides can be needed as well.
        let names = |form: &ShortForm| form.lists.iter().map(|list| list.count).sum::<usize>();
        let used = forms.map(|form| 1 + 3 * names(form)).sum::<usize>();
        let used = used + self.forms.iter().map(Vec::len).sum::<usize>();
        let is_too_much = self.texts.count() > 2 * used + MOST_UNUSED || self.texts.are_too_long();
        if is_too_much {
            self.texts.clear();
            self.forms.iter_mut().for_each(Vec::clear);
            for source in self.sources.iter_mut().flatten() {
                source.short_form = None;
            }
        }
        is_too_much
    }

    /// Renders short forms that are missing.
    fn add_short_forms(&mut self, order: &[u32], rules: Rules) -> Result<()> {
        let has_number = self.renderer.setup.needs.citation.citation_number;
        for &place in order {
            let Some(Some(source)) = self.sources.get_mut(place as usize) else {
                continue;
            };
            if source.short_form.is_some() && !has_number {
                continue;
            }
            let form = render(&mut self.renderer, source, None)?;
            let texts = &mut self.texts;
            let text = texts.id(form.text);
            let names = |list| given::written_names(&source.reference, list, texts);
            let names = match rules.expands_all {
                true => form.lists.iter().map(names).collect(),
                false => Box::default(),
            };
            source.short_form = Some(Box::new(ShortForm {
                names,
                text,
                lists: form.lists.into(),
                conditions: form.conditions,
            }));
        }
        Ok(())
    }
}

fn render<'r>(
    renderer: &'r mut Renderer,
    source: &Source,
    detail: Option<&Detail>,
) -> Result<renderer::ShortForm<'r>> {
    let cite = renderer::Cite {
        detail,
        standing: Standing {
            first_note: source.first_note,
            ..Standing::REPEATED
        },
        ..source.cite()
    };
    let form = renderer.short_form(&cite);
    form.map_err(|e| e.within("reference", source.reference.id()))
}

/// All references that have a short form.
fn members<'s>(sources: &'s [Option<Source>], order: &[u32]) -> Vec<Member<'s>> {
    let member = |(rank, &place): (u32, &u32)| {
        let source = source_at(sources, place)?;
        let form = source.short_form.as_deref()?;
        Some(Member {
            source,
            form,
            text: form.text,
            place,
            rank,
            detail: None,
        })
    };
    let mut members = Vec::with_capacity(order.len());
    members.extend((0..).zip(order).filter_map(member));
    members
}

/// Puts references with the same text together. Each set is in the order of
/// the bibliography. References whose text no other has are added to `unique`.
fn sets<'s>(
    members: Vec<Member<'s>>,
    texts: &Texts,
    unique: &mut Vec<Member<'s>>,
) -> Vec<Vec<Member<'s>>> {
    let mut counts = vec![0_u32; texts.count()];
    for member in &members {
        if let Some(count) = counts.get_mut(member.text as usize) {
            *count += 1;
        }
    }
    unique.reserve(members.len());
    let mut others = Vec::new();
    for member in members {
        match counts.get(member.text as usize) {
            Some(1) => unique.push(member),
            _ => others.push(member),
        }
    }
    others.sort_unstable_by_key(|member| (member.text, member.rank));
    let mut rest = others.into_iter().peekable();
    std::iter::from_fn(move || {
        let mut set = vec![rest.next()?];
        while let Some(next) = rest.next_if(|next| set.first().is_some_and(|m| m.text == next.text))
        {
            set.push(next);
        }
        Some(set)
    })
    .collect()
}

/// What the style allows to do with names.
#[derive(Clone, Copy, Debug)]
struct Rules {
    adds_names: bool,
    adds_given: bool,
    /// Names are told apart even where the cites are not ambiguous.
    expands_all: bool,
    /// Only the first name of a cite is expanded.
    is_primary: bool,
    /// The most that is shown of a given name.
    most: Given,
}

impl Rules {
    fn new(options: &CitationOptions) -> Self {
        let rule = options.givenname_rule;
        Rules {
            adds_names: options.disambiguate_add_names,
            adds_given: options.disambiguate_add_givenname,
            expands_all: options.expands_all_names(),
            is_primary: matches!(
                rule,
                GivennameRule::PrimaryName | GivennameRule::PrimaryNameWithInitials
            ),
            most: match rule {
                GivennameRule::AllNamesWithInitials | GivennameRule::PrimaryNameWithInitials => {
                    Given::Initials
                }
                _ => Given::Full,
            },
        }
    }

    /// Whether the name with this number in this list may be expanded.
    fn expands(&self, list: usize, name: usize) -> bool {
        self.adds_given && (!self.is_primary || (list, name) == (0, 0))
    }
}

/// Counts the steps for a whole document.
#[derive(Debug)]
struct Work {
    most: usize,
    done: usize,
}

impl Work {
    fn new(limits: &Limits, order: &[u32]) -> Self {
        let average = limits.average_disambiguation_steps;
        let average = average.saturating_mul(order.len());
        Work {
            most: limits.disambiguation_steps.saturating_add(average),
            done: 0,
        }
    }

    fn charge(&mut self, steps: usize) -> Result<()> {
        self.done = self.done.saturating_add(steps);
        if self.done > self.most {
            let most = self.most;
            let message = format!("it takes more than {most} steps to tell the cites apart");
            return Err(Error::rendering(message));
        }
        Ok(())
    }
}

/// Splits sets of equal cites into smaller ones by showing more.
struct Splitter<'d, 'a> {
    renderer: &'d mut Renderer<'a>,
    texts: &'d mut Texts,
    /// The known forms of each reference.
    forms: &'d mut [Vec<Form>],
    work: Work,
    rules: Rules,
    /// The most tests for `disambiguate` that a form had since this was set
    /// to 0.
    conditions: usize,
}

impl Splitter<'_, '_> {
    /// The short form of a cite with this detail.
    fn form(&mut self, member: &Member, detail: &Detail) -> Result<u32> {
        let Some(forms) = self.forms.get_mut(member.place as usize) else {
            return Ok(Texts::EMPTY);
        };
        let known = forms.iter().position(|form| form.detail == *detail);
        if known.is_none() && forms.len() >= MOST_FORMS {
            forms.pop();
        }
        let index = known.unwrap_or(forms.len());
        if known.is_none() {
            let form = render(self.renderer, member.source, Some(detail))?;
            // Most references have a single one, and `push` would make room
            // for four.
            forms.reserve_exact(1);
            forms.push(Form {
                detail: detail.clone(),
                text: self.texts.id(form.text),
                conditions: form.conditions,
                work: form.work + form.text.len() / BYTES_PER_STEP,
                is_used: true,
            });
        }
        let Some(form) = forms.get_mut(index) else {
            return Ok(Texts::EMPTY);
        };
        form.is_used = true;
        self.conditions = self.conditions.max(form.conditions);
        self.work.charge(form.work)?;
        Ok(form.text)
    }

    /// Expands given names and adds hidden names, one after the other. A set
    /// only keeps what split it from others.
    fn by_names<'s>(&mut self, members: Vec<Member<'s>>, done: &mut Vec<Member<'s>>) -> Result<()> {
        let mut open = vec![Set {
            members,
            list: 0,
            name: 0,
        }];
        while let Some(mut set) = open.pop() {
            match self.by_next_name(&mut set)? {
                Some(parts) => open.extend(parts),
                None => done.append(&mut set.members),
            }
        }
        Ok(())
    }

    /// Finds the next name that splits the set.
    fn by_next_name<'s>(&mut self, set: &mut Set<'s>) -> Result<Option<Vec<Set<'s>>>> {
        let rules = self.rules;
        if !(rules.adds_names || rules.adds_given) {
            return Ok(None);
        }
        while set.members.len() > 1 {
            let lists = set
                .members
                .iter()
                .filter_map(|m| m.form.lists.get(set.list));
            let mut most_names = 0;
            // The cites look the same, so they show the same number of names.
            let mut most_shown = usize::MAX;
            for list in lists {
                most_names = most_names.max(list.count);
                most_shown = most_shown.min(list.shown);
            }
            if most_names == 0 {
                return Ok(None);
            }
            let is_hidden = set.name >= most_shown;
            if set.name >= most_names || (is_hidden && !rules.adds_names) {
                set.list += 1;
                set.name = 0;
                continue;
            }
            self.work.charge(set.members.len())?;
            let shown = if is_hidden { set.name + 1 } else { 0 };
            if is_hidden && set.has_other_names(true) {
                let parts = self.split_by_name(set, shown, None)?;
                if parts.is_some() {
                    return Ok(parts);
                }
            }
            if rules.expands(set.list, set.name) && set.has_other_names(false) {
                for given in [Given::Initials, Given::Full] {
                    let mut lists = set
                        .members
                        .iter()
                        .filter_map(|m| m.form.lists.get(set.list));
                    if given > rules.most || !lists.any(|list| list.steps().contains(&given)) {
                        continue;
                    }
                    let parts = self.split_by_name(set, shown, Some(given))?;
                    if parts.is_some() {
                        return Ok(parts);
                    }
                }
            }
            set.name += 1;
        }
        Ok(None)
    }

    /// Lets the tests for `disambiguate` be true, one after the other. A set
    /// only keeps those that split it from others.
    fn by_conditions<'s>(
        &mut self,
        members: Vec<Member<'s>>,
        done: &mut Vec<Member<'s>>,
    ) -> Result<()> {
        let most = members.iter().map(|m| m.form.conditions).max().unwrap_or(0);
        let mut open = vec![(members, 1, most)];
        while let Some((mut members, count, most)) = open.pop() {
            if members.len() < 2 || count > most {
                done.append(&mut members);
                continue;
            }
            self.conditions = 0;
            let parts = self.split(&mut members, |_, detail| detail.conditions = count)?;
            // A test that has become true can have others within it.
            let most = self.conditions;
            match parts {
                Some(parts) => open.extend(parts.into_iter().map(|part| (part, count + 1, most))),
                None => open.push((members, count + 1, most)),
            }
        }
        Ok(())
    }

    /// Shows more of the next name in all cites.
    fn split_by_name<'s>(
        &mut self,
        set: &mut Set<'s>,
        shown: usize,
        given: Option<Given>,
    ) -> Result<Option<Vec<Set<'s>>>> {
        let (list, name) = (set.list, set.name);
        let parts = self.split(&mut set.members, |lists, detail| {
            if let Some(list) = lists.get(list) {
                let names = detail.names_mut(list.variable);
                names.shown = names.shown.max(shown);
                if let Some(given) = given {
                    names.given.set(name, given);
                }
            }
        })?;
        let set = |members| Set {
            members,
            list,
            name,
        };
        Ok(parts.map(|parts| parts.into_iter().map(set).collect()))
    }

    /// Changes the detail of all cites. If they still look the same, nothing
    /// happens. Otherwise, the parts take the place of the set.
    fn split<'s>(
        &mut self,
        set: &mut Vec<Member<'s>>,
        change: impl Fn(&[NameList], &mut Detail),
    ) -> Result<Option<Vec<Vec<Member<'s>>>>> {
        let mut parts: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        let mut details = Vec::with_capacity(set.len());
        for (index, member) in set.iter().enumerate() {
            let mut detail = member.detail.clone().unwrap_or_default();
            change(&member.form.lists, &mut detail);
            let text = self.form(member, &detail)?;
            parts.entry(text).or_default().push(index);
            details.push(detail);
        }
        if parts.len() < 2 {
            return Ok(None);
        }
        let mut members: Vec<Option<Member>> = mem::take(set)
            .into_iter()
            .zip(details)
            .map(|(member, detail)| {
                let detail = Some(detail);
                Some(Member { detail, ..member })
            })
            .collect();
        let mut take = |index: usize| members.get_mut(index).and_then(Option::take);
        let sets = parts.into_iter().map(|(text, part)| {
            let members = part.into_iter().filter_map(&mut take);
            members.map(|member| Member { text, ..member }).collect()
        });
        Ok(Some(sets.collect()))
    }
}

impl Set<'_> {
    /// Whether the members differ in the next name. For a hidden name, it also
    /// makes a difference whether others follow. This only saves time, as
    /// rendering decides in the end.
    fn has_other_names(&self, is_hidden: bool) -> bool {
        let mut names = self.members.iter().map(|member| {
            let list = member.form.lists.get(self.list)?;
            let reference = &member.source.reference;
            let names = names_of(reference, list.variable);
            let person = Person::new(reference, names.get(self.name)?);
            Some((person, is_hidden && self.name + 1 == names.len()))
        });
        let first = names.next();
        names.any(|name| Some(name) != first)
    }
}

fn names_of(reference: &Reference, variable: Variable) -> &[Name] {
    match reference.field(variable) {
        Some(&Field::Names { first, count }) => reference.names(first, count),
        _ => &[],
    }
}

#[cfg(test)]
mod tests;
