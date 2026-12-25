//! What a cite shows in addition to tell it from others.

use crate::vocab::Variable;

/// Stays the same wherever a reference is cited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    /// Letters behind the year, or an empty text.
    pub year_suffix: Box<str>,
    /// The variables whose names are changed.
    pub names: Vec<NamesDetail>,
    /// So many tests for `disambiguate` are true, counted from the start.
    pub conditions: usize,
}

/// The names of one variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamesDetail {
    pub variable: Variable,
    /// So many names are shown, even if fewer stand in front of "et al.".
    pub shown: usize,
    /// How much is shown of each given name.
    pub given: GivenNames,
}

/// How much is shown of each given name in a list. Names that were not set are
/// not changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GivenNames {
    /// Two bits for each of the first names. Most lists need no more, and every
    /// edit builds the details of a document anew.
    first: u64,
    rest: Vec<Given>,
}

/// Each value shows more of a given name than the one before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Given {
    /// As the style wants it anyway.
    #[default]
    Unchanged,
    Initials,
    Full,
}

impl Detail {
    pub fn names(&self, variable: Variable) -> Option<&NamesDetail> {
        self.names.iter().find(|names| names.variable == variable)
    }

    pub fn names_mut(&mut self, variable: Variable) -> &mut NamesDetail {
        let index = self.names.iter().position(|n| n.variable == variable);
        let index = index.unwrap_or(self.names.len());
        if index == self.names.len() {
            // Most have a single one, and `push` would make room for four.
            self.names.reserve_exact(1);
            self.names.push(NamesDetail {
                variable,
                shown: 0,
                given: GivenNames::default(),
            });
        }
        &mut self.names[index]
    }
}

impl GivenNames {
    /// So many names fit into `first`.
    const FIRST: usize = 32;

    pub fn get(&self, index: usize) -> Given {
        match index.checked_sub(Self::FIRST) {
            Some(index) => self.rest.get(index).copied().unwrap_or_default(),
            None => match (self.first >> (2 * index)) & 3 {
                0 => Given::Unchanged,
                1 => Given::Initials,
                _ => Given::Full,
            },
        }
    }

    pub fn set(&mut self, index: usize, given: Given) {
        let Some(index) = index.checked_sub(Self::FIRST) else {
            self.first &= !(3 << (2 * index));
            self.first |= (given as u64) << (2 * index);
            return;
        };
        if self.rest.len() <= index {
            self.rest.resize(index + 1, Given::Unchanged);
        }
        if let Some(known) = self.rest.get_mut(index) {
            *known = given;
        }
    }
}

/// Whether the same is shown of all given names.
pub fn has_same_given_names(a: Option<&Detail>, b: Option<&Detail>) -> bool {
    fn changed(detail: Option<&Detail>) -> impl Iterator<Item = (Variable, &GivenNames)> {
        let names = detail.into_iter().flat_map(|detail| &detail.names);
        let given = names.map(|names| (names.variable, &names.given));
        given.filter(|&(_, given)| *given != GivenNames::default())
    }
    changed(a).eq(changed(b))
}

/// A list of names in the short form of a cite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameList {
    pub variable: Variable,
    /// The number of names, and how many of them stand in front of "et al.".
    pub count: usize,
    pub shown: usize,
    /// The style shows family names only, and it can show initials.
    pub is_short: bool,
    pub has_initials: bool,
}

impl NameList {
    /// The ways to show more of a given name.
    pub fn steps(&self) -> &'static [Given] {
        match (self.is_short, self.has_initials) {
            (true, true) => &[Given::Initials, Given::Full],
            (true, false) | (false, true) => &[Given::Full],
            (false, false) => &[],
        }
    }
}

/// The letters for a number: a to z, then aa, ab and so on.
pub fn year_suffix(index: usize) -> Box<str> {
    let mut letters = Vec::new();
    let mut rest = index;
    loop {
        letters.push(char::from(b'a' + (rest % 26) as u8));
        match (rest / 26).checked_sub(1) {
            Some(next) => rest = next,
            None => break,
        }
    }
    letters.iter().rev().collect()
}

/// The number of a year suffix, starting with one.
pub fn suffix_number(letters: &str) -> Option<usize> {
    letters.bytes().try_fold(0_usize, |number, letter| {
        let digit = usize::from(letter.checked_sub(b'a')?) + 1;
        number.checked_mul(26)?.checked_add(digit)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_what_is_shown_of_each_name() {
        let mut names = GivenNames::default();
        let all = [Given::Full, Given::Initials, Given::Unchanged];
        let given = |index: usize| all[index % 3];
        for index in 0..70 {
            names.set(index, Given::Full);
            names.set(index, given(index));
            assert_eq!(names.get(index + 1), Given::Unchanged);
        }
        assert!((0..70).all(|index| names.get(index) == given(index)));
    }

    #[test]
    fn counts_with_letters() {
        for (index, letters) in [(0, "a"), (25, "z"), (26, "aa"), (51, "az"), (52, "ba")] {
            assert_eq!(&*year_suffix(index), letters);
            assert_eq!(suffix_number(letters), Some(index + 1));
        }
        assert_eq!(&*year_suffix(26 * 27), "aaa");
        assert!(!year_suffix(usize::MAX).is_empty());
    }
}
