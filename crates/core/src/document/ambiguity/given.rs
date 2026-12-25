//! Tells names apart in the whole document, for the rules other than `by-cite`.

use super::{Member, Splitter, Texts, names_of};
use crate::error::Result;
use crate::person::{Initials, Person};
use crate::reference::Reference;
use crate::render::detail::{Given, NameList};

/// The numbers of a name without any change, with initials, and with
/// everything. Styles can write initials in different ways, which makes no
/// difference here.
#[derive(Clone, Copy, Debug)]
pub(super) struct WrittenName {
    short: u32,
    initials: u32,
    full: u32,
}

impl WrittenName {
    fn new(person: &Person, is_short: bool, texts: &mut Texts) -> Self {
        let mut text = String::new();
        let mut write = |person: &Person, shorten| {
            text.clear();
            write_whole(person, shorten, &mut text);
            texts.id(&text)
        };
        let initials = write(person, true);
        let family_only = Person {
            given: "",
            dropping: "",
            suffix: "",
            ..*person
        };
        WrittenName {
            short: if is_short {
                write(&family_only, false)
            } else {
                initials
            },
            initials,
            full: write(person, false),
        }
    }
}

/// The names that a cite shows without any change.
pub(super) fn written_names(
    reference: &Reference,
    list: &NameList,
    texts: &mut Texts,
) -> Box<[WrittenName]> {
    if list.steps().is_empty() {
        return Box::default();
    }
    let names = names_of(reference, list.variable).iter().take(list.shown);
    let written = |name| WrittenName::new(&Person::new(reference, name), list.is_short, texts);
    names.map(written).collect()
}

/// A name in a cite.
#[derive(Clone, Copy, Debug)]
struct Shown<'s> {
    written: WrittenName,
    list: &'s NameList,
    /// The place of the reference.
    place: u32,
    name: u32,
}

/// All names that the cites of a document show.
#[derive(Debug, Default)]
pub(super) struct Names<'s> {
    all: Vec<Shown<'s>>,
    /// The first person that each short form stands for, by its number, and
    /// whether it stands for others as well.
    persons: Vec<(Option<u32>, bool)>,
}

impl Splitter<'_, '_> {
    /// Expands the names that stand for different persons although they look
    /// the same. Names for which this does not help stay as they are.
    ///
    /// If names were added to the cites, this has to be done again with the
    /// same `names`. It then only looks at what the new ones can change.
    pub(super) fn expand_all<'s>(
        &mut self,
        members: &mut [Member<'s>],
        names: &mut Names<'s>,
    ) -> Result<()> {
        let known = names.all.len();
        for member in &*members {
            self.shown_names(member, known > 0, &mut names.all)?;
        }
        let new = names.all.get(known..).unwrap_or_default();
        if new.is_empty() {
            return Ok(());
        }
        names.persons.resize(self.texts.count(), (None, false));
        for WrittenName { short, full, .. } in new.iter().map(|shown| shown.written) {
            if let Some((first, is_ambiguous)) = names.persons.get_mut(short as usize) {
                *is_ambiguous |= *first.get_or_insert(full) != full;
            }
        }
        let mut is_affected = vec![false; names.persons.len()];
        for short in new.iter().map(|shown| shown.written.short as usize) {
            if let (Some(affected), Some(person)) =
                (is_affected.get_mut(short), names.persons.get(short))
            {
                *affected = person.1;
            }
        }
        let is_affected =
            |shown: &&Shown| is_affected.get(shown.written.short as usize) == Some(&true);
        let affected = names.all.iter().filter(is_affected).copied().collect();
        self.expand(members, affected)
    }

    /// Expands these names, all of which are ambiguous.
    fn expand(&mut self, members: &mut [Member], mut names: Vec<Shown>) -> Result<()> {
        let mut indices = vec![usize::MAX; self.forms.len()];
        for (index, member) in members.iter().enumerate() {
            if let Some(known) = indices.get_mut(member.place as usize) {
                *known = index;
            }
        }
        let key = |shown: &Shown| (shown.written.short, shown.written.initials);
        names.sort_unstable_by_key(key);
        let mut is_changed = vec![false; members.len()];
        for same in names.chunk_by(|a, b| key(a) == key(b)) {
            let is_clear = is_one_person(same);
            for shown in same {
                let steps = shown.list.steps().iter();
                let mut steps = steps.filter(|&&given| given == Given::Full || is_clear);
                let given = steps.next().filter(|&&given| given <= self.rules.most);
                let index = indices.get(shown.place as usize).copied();
                let index = index.unwrap_or(usize::MAX);
                let (Some(&given), Some(member), Some(is_changed)) =
                    (given, members.get_mut(index), is_changed.get_mut(index))
                else {
                    continue;
                };
                let detail = member.detail.get_or_insert_default();
                let known = detail.names_mut(shown.list.variable);
                if known.given.get(shown.name as usize) < given {
                    known.given.set(shown.name as usize, given);
                    *is_changed = true;
                }
            }
        }
        for (member, _) in members.iter_mut().zip(is_changed).filter(|(_, c)| *c) {
            if let Some(detail) = &member.detail {
                member.text = self.form(member, detail)?;
            }
        }
        Ok(())
    }

    /// Adds the names of a cite that are not hidden behind "et al.", or only
    /// those that the short form hides.
    fn shown_names<'s>(
        &mut self,
        member: &Member<'s>,
        only_added: bool,
        names: &mut Vec<Shown<'s>>,
    ) -> Result<()> {
        for (number, list) in member.form.lists.iter().enumerate() {
            if !self.rules.expands(number, 0) || list.steps().is_empty() {
                continue;
            }
            let detail = member.detail.as_ref();
            let detail = detail.and_then(|detail| detail.names(list.variable));
            let count = list.shown.max(detail.map_or(0, |detail| detail.shown));
            let count = if self.rules.is_primary { 1 } else { count };
            let known = member.form.names.get(number).map_or(&[][..], |names| names);
            let shown = |(name, written)| Shown {
                written,
                list,
                place: member.place,
                name,
            };
            let before = names.len();
            if !only_added {
                let known = known.iter().take(count).copied();
                names.extend((0..).zip(known).map(shown));
            }
            // Most often none of the others are shown.
            if count > known.len() {
                let reference = &member.source.reference;
                let hidden = names_of(reference, list.variable).iter().take(count);
                let hidden = (0..).zip(hidden).skip(known.len());
                names.extend(hidden.map(|(name, hidden)| {
                    let person = Person::new(reference, hidden);
                    shown((name, WrittenName::new(&person, list.is_short, self.texts)))
                }));
            }
            self.work.charge(names.len() - before)?;
        }
        Ok(())
    }
}

fn is_one_person(names: &[Shown]) -> bool {
    let mut persons = names.iter().map(|shown| shown.written.full);
    let first = persons.next();
    persons.all(|person| Some(person) == first)
}

/// Writes the whole name. "J.R." and "J. R." are the same.
fn write_whole(person: &Person, shorten: bool, text: &mut String) {
    let start = text.len();
    let initials = Initials {
        with: ".",
        shorten,
        hyphen: true,
    };
    initials.write(person.given, text);
    for part in [
        person.dropping,
        person.non_dropping,
        person.family,
        person.suffix,
    ] {
        if !part.is_empty() && text.len() > start {
            text.push(' ');
        }
        text.push_str(part);
    }
}
