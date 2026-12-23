//! Tells names apart in the whole document, for the rules other than `by-cite`.

use std::borrow::Cow;

use super::{Member, Splitter, names_of};
use crate::error::Result;
use crate::person::{Initials, Person};
use crate::reference::Reference;
use crate::render::detail::{Given, NameList};

/// A name without any change, with initials, and with everything. Styles can
/// write initials in different ways, which makes no difference here.
#[derive(Clone, Debug)]
pub(super) struct WrittenName {
    /// The three texts, one behind the other.
    text: Box<str>,
    initials: u32,
    full: u32,
}

impl WrittenName {
    fn new(person: &Person, is_short: bool) -> Self {
        let mut text = String::new();
        if is_short {
            let family_only = Person {
                given: "",
                dropping: "",
                suffix: "",
                ..*person
            };
            write_whole(&family_only, false, &mut text);
        } else {
            write_whole(person, true, &mut text);
        }
        // Reference data is far smaller than 4 GiB.
        let initials = text.len() as u32;
        write_whole(person, true, &mut text);
        let full = text.len() as u32;
        write_whole(person, false, &mut text);
        WrittenName {
            text: text.into(),
            initials,
            full,
        }
    }

    fn part(&self, from: u32, to: usize) -> &str {
        self.text.get(from as usize..to).unwrap_or_default()
    }

    fn short(&self) -> &str {
        self.part(0, self.initials as usize)
    }

    fn initials(&self) -> &str {
        self.part(self.initials, self.full as usize)
    }

    fn full(&self) -> &str {
        self.part(self.full, self.text.len())
    }

    /// Equal texts of one kind stand together in this order.
    fn key(&self) -> (&str, &str, &str) {
        (self.short(), self.initials(), self.full())
    }
}

/// The names that a cite shows without any change.
pub(super) fn written_names(reference: &Reference, list: &NameList) -> Box<[WrittenName]> {
    if list.steps().is_empty() {
        return Box::default();
    }
    let names = names_of(reference, list.variable).iter().take(list.shown);
    let written = |name| WrittenName::new(&Person::new(reference, name), list.is_short);
    names.map(written).collect()
}

/// A name in a cite.
struct Shown<'s> {
    written: Cow<'s, WrittenName>,
    list: NameList,
    member: usize,
    name: usize,
}

impl Splitter<'_, '_> {
    /// Expands the names that stand for different persons although they look
    /// the same. Names for which this does not help stay as they are.
    pub(super) fn expand_all(&mut self, members: &mut [Member]) -> Result<()> {
        let mut names = Vec::new();
        for (index, member) in members.iter().enumerate() {
            self.shown_names(index, member, &mut names)?;
        }
        names.sort_unstable_by(|a, b| a.written.key().cmp(&b.written.key()));
        let mut is_changed = vec![false; members.len()];
        for same in names.chunk_by(|a, b| a.written.short() == b.written.short()) {
            if is_one_person(same) {
                continue;
            }
            for initials in same.chunk_by(|a, b| a.written.initials() == b.written.initials()) {
                let is_clear = is_one_person(initials);
                for shown in initials {
                    let steps = shown.list.steps().iter();
                    let mut steps = steps.filter(|&&given| given == Given::Full || is_clear);
                    let given = steps.next().filter(|&&given| given <= self.rules.most);
                    let (Some(&given), Some(member)) = (given, members.get_mut(shown.member))
                    else {
                        continue;
                    };
                    let known = member.detail.names_mut(shown.list.variable);
                    if known.given(shown.name) < given {
                        known.set_given(shown.name, given);
                        if let Some(is_changed) = is_changed.get_mut(shown.member) {
                            *is_changed = true;
                        }
                    }
                }
            }
        }
        for (member, _) in members.iter_mut().zip(is_changed).filter(|(_, c)| *c) {
            let text = self.form(member, &member.detail)?.to_owned();
            member.text = Cow::Owned(text);
        }
        Ok(())
    }

    /// Adds the names of a cite that are not hidden behind "et al.".
    fn shown_names<'s>(
        &mut self,
        index: usize,
        member: &Member<'s>,
        names: &mut Vec<Shown<'s>>,
    ) -> Result<()> {
        let reference = &member.source.reference;
        for (number, list) in member.lists.iter().enumerate() {
            if !self.rules.expands(number, 0) || list.steps().is_empty() {
                continue;
            }
            let detail = member.detail.names(list.variable);
            let count = list.shown.max(detail.map_or(0, |detail| detail.shown));
            let count = if self.rules.is_primary { 1 } else { count };
            let all = names_of(reference, list.variable).iter();
            let known = member.names.get(number).map_or(&[][..], |names| names);
            for (name, person) in all.take(count).enumerate() {
                self.work.charge(1)?;
                let written = known.get(name).map(Cow::Borrowed).unwrap_or_else(|| {
                    // A name that was hidden in the short form.
                    Cow::Owned(WrittenName::new(
                        &Person::new(reference, person),
                        list.is_short,
                    ))
                });
                names.push(Shown {
                    written,
                    list: *list,
                    member: index,
                    name,
                });
            }
        }
        Ok(())
    }
}

/// The names are sorted, so equal ones stand together.
fn is_one_person(names: &[Shown]) -> bool {
    names.windows(2).all(|pair| match pair {
        [a, b] => a.written.full() == b.written.full(),
        _ => true,
    })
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
