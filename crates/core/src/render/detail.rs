//! What a cite shows in addition to tell it from others.

/// Stays the same wherever a reference is cited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    /// Letters behind the year, or an empty text.
    pub year_suffix: Box<str>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_with_letters() {
        for (index, letters) in [(0, "a"), (25, "z"), (26, "aa"), (51, "az"), (52, "ba")] {
            assert_eq!(&*year_suffix(index), letters);
        }
        assert_eq!(&*year_suffix(26 * 27), "aaa");
        assert!(!year_suffix(usize::MAX).is_empty());
    }
}
