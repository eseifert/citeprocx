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
struct Shown<'s> {
    written: WrittenName,
    list: &'s NameList,
    member: u32,
    name: u32,
}

impl Splitter<'_, '_> {
    /// Expands the names that stand for different persons although they look
    /// the same. Names for which this does not help stay as they are.
    pub(super) fn expand_all(&mut self, members: &mut [Member]) -> Result<()> {
        let count = |member: &Member| member.names.iter().map(|names| names.len()).sum::<usize>();
        let mut names = Vec::with_capacity(members.iter().map(count).sum());
        for (index, member) in (0..).zip(members.iter()) {
            self.shown_names(index, member, &mut names)?;
        }
        self.keep_ambiguous(&mut names);
        names.sort_unstable_by_key(|shown| (shown.written.short, shown.written.initials));
        let mut is_changed = vec![false; members.len()];
        let same = names.chunk_by(|a, b| {
            (a.written.short, a.written.initials) == (b.written.short, b.written.initials)
        });
        for initials in same {
            let is_clear = is_one_person(initials);
            for shown in initials {
                let steps = shown.list.steps().iter();
                let mut steps = steps.filter(|&&given| given == Given::Full || is_clear);
                let given = steps.next().filter(|&&given| given <= self.rules.most);
                let (Some(&given), Some(member)) = (given, members.get_mut(shown.member as usize))
                else {
                    continue;
                };
                let known = member.detail.names_mut(shown.list.variable);
                if known.given.get(shown.name as usize) < given {
                    known.given.set(shown.name as usize, given);
                    if let Some(is_changed) = is_changed.get_mut(shown.member as usize) {
                        *is_changed = true;
                    }
                }
            }
        }
        for (member, _) in members.iter_mut().zip(is_changed).filter(|(_, c)| *c) {
            member.text = self.form(member, &member.detail)?;
        }
        Ok(())
    }

    /// Only keeps names whose short form stands for several persons.
    fn keep_ambiguous(&self, names: &mut Vec<Shown>) {
        // The first person of each short form, and whether there are others.
        let mut persons = vec![(None, false); self.texts.count()];
        for WrittenName { short, full, .. } in names.iter().map(|shown| shown.written) {
            if let Some((first, is_ambiguous)) = persons.get_mut(short as usize) {
                *is_ambiguous |= *first.get_or_insert(full) != full;
            }
        }
        names.retain(|shown| {
            let person = persons.get(shown.written.short as usize);
            person.is_some_and(|(_, is_ambiguous)| *is_ambiguous)
        });
    }

    /// Adds the names of a cite that are not hidden behind "et al.".
    fn shown_names<'s>(
        &mut self,
        index: u32,
        member: &Member<'s>,
        names: &mut Vec<Shown<'s>>,
    ) -> Result<()> {
        for (number, list) in member.lists.iter().enumerate() {
            if !self.rules.expands(number, 0) || list.steps().is_empty() {
                continue;
            }
            let detail = member.detail.names(list.variable);
            let count = list.shown.max(detail.map_or(0, |detail| detail.shown));
            let count = if self.rules.is_primary { 1 } else { count };
            let known = member.names.get(number).map_or(&[][..], |names| names);
            // The others were hidden in the short form. Most often there are none.
            let hidden = match count > known.len() {
                true => names_of(&member.source.reference, list.variable),
                false => &[],
            };
            let hidden = hidden.iter().take(count).skip(known.len()).map(|name| {
                let person = Person::new(&member.source.reference, name);
                WrittenName::new(&person, list.is_short, self.texts)
            });
            let written = known.iter().take(count).copied().chain(hidden);
            let before = names.len();
            names.extend((0..).zip(written).map(|(name, written)| Shown {
                written,
                list,
                member: index,
                name,
            }));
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
