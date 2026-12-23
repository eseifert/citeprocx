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
    /// How much is shown of each given name. The rest is not changed.
    pub given: Vec<Given>,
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
            self.names.push(NamesDetail {
                variable,
                shown: 0,
                given: Vec::new(),
            });
        }
        &mut self.names[index]
    }
}

impl NamesDetail {
    pub fn given(&self, index: usize) -> Given {
        self.given.get(index).copied().unwrap_or_default()
    }

    pub fn set_given(&mut self, index: usize, given: Given) {
        if self.given.len() <= index {
            self.given.resize(index + 1, Given::Unchanged);
        }
        if let Some(known) = self.given.get_mut(index) {
            *known = given;
        }
    }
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
    fn counts_with_letters() {
        for (index, letters) in [(0, "a"), (25, "z"), (26, "aa"), (51, "az"), (52, "ba")] {
            assert_eq!(&*year_suffix(index), letters);
            assert_eq!(suffix_number(letters), Some(index + 1));
        }
        assert_eq!(&*year_suffix(26 * 27), "aaa");
        assert!(!year_suffix(usize::MAX).is_empty());
    }
}
