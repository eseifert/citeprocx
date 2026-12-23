//! Tells names apart in the whole document, for the rules other than `by-cite`.

use std::borrow::Cow;

use super::{Member, Splitter, names_of, render};
use crate::error::Result;
use crate::person::{Initials, Person};
use crate::render::detail::{Given, NameList};

/// A name in a cite.
struct Shown {
    /// The text without any change, with initials, and with everything. Styles
    /// can write initials in different ways, which makes no difference here.
    short: String,
    initials: String,
    full: String,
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
        names.sort_unstable_by(|a, b| {
            (&a.short, &a.initials, &a.full).cmp(&(&b.short, &b.initials, &b.full))
        });
        let mut is_changed = vec![false; members.len()];
        for same in names.chunk_by(|a, b| a.short == b.short) {
            if is_one_person(same) {
                continue;
            }
            for initials in same.chunk_by(|a, b| a.initials == b.initials) {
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
            let form = render(self.renderer, member.source, Some(&member.detail))?;
            self.work.charge(form.work)?;
            member.text = Cow::Owned(form.text.to_owned());
        }
        Ok(())
    }

    /// Adds the names of a cite that are not hidden behind "et al.".
    fn shown_names(&mut self, index: usize, member: &Member, names: &mut Vec<Shown>) -> Result<()> {
        let reference = &member.source.reference;
        for (number, list) in member.lists.iter().enumerate() {
            if !self.rules.expands(number, 0) || list.steps().is_empty() {
                continue;
            }
            let detail = member.detail.names(list.variable);
            let count = list.shown.max(detail.map_or(0, |detail| detail.shown));
            let count = if self.rules.is_primary { 1 } else { count };
            let all = names_of(reference, list.variable).iter();
            for (name, person) in all.take(count).enumerate() {
                self.work.charge(1)?;
                let person = Person::new(reference, person);
                let initials = whole(&person, true);
                let short = if list.is_short {
                    let family_only = Person {
                        given: "",
                        dropping: "",
                        suffix: "",
                        ..person
                    };
                    whole(&family_only, false)
                } else {
                    initials.clone()
                };
                names.push(Shown {
                    short,
                    initials,
                    full: whole(&person, false),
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
        [a, b] => a.full == b.full,
        _ => true,
    })
}

/// The whole name. "J.R." and "J. R." are the same.
fn whole(person: &Person, shorten: bool) -> String {
    let mut text = String::new();
    let initials = Initials {
        with: ".",
        shorten,
        hyphen: true,
    };
    initials.write(person.given, &mut text);
    for part in [
        person.dropping,
        person.non_dropping,
        person.family,
        person.suffix,
    ] {
        if !part.is_empty() && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(part);
    }
    text
}
