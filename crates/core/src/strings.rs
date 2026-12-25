//! Storage for the strings of a style or locale.

use std::borrow::Cow;
use std::collections::BTreeMap;

/// Stands for a string in [`Strings`]. The default is the empty string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sym(u32);

impl Sym {
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// All strings in one buffer. Equal strings are stored once.
#[derive(Clone, Debug, Default)]
pub struct Strings {
    text: String,
    /// End of each string except the empty one, which is not stored.
    ends: Vec<u32>,
}

impl Strings {
    pub fn get(&self, sym: Sym) -> &str {
        let Some(last) = (sym.0 as usize).checked_sub(1) else {
            return "";
        };
        let end = |i: usize| self.ends.get(i).map_or(0, |&e| e as usize);
        let start = last.checked_sub(1).map_or(0, end);
        self.text.get(start..end(last)).unwrap_or_default()
    }
}

/// Collects strings. The search tree gives hostile input no way to cause
/// collisions, as it could with an unseeded hash table.
#[derive(Default)]
pub struct Interner<'a> {
    strings: Strings,
    known: BTreeMap<Cow<'a, str>, Sym>,
}

impl<'a> Interner<'a> {
    /// Adds to strings that were finished before. Their symbols stay valid.
    pub fn resume(strings: Strings) -> Self {
        let syms = (1..=strings.ends.len() as u32).map(Sym);
        let mut known = BTreeMap::new();
        // To collect them would need code that sorts them first.
        for sym in syms {
            known.insert(Cow::Owned(strings.get(sym).to_owned()), sym);
        }
        Interner { strings, known }
    }

    /// The text of all inputs together must stay below 4 GiB, which the
    /// parsers ensure by the size of their input.
    pub fn add(&mut self, text: impl Into<Cow<'a, str>>) -> Sym {
        let text = text.into();
        if text.is_empty() {
            return Sym::default();
        }
        if let Some(&sym) = self.known.get(&text) {
            return sym;
        }
        self.strings.text.push_str(&text);
        self.strings.ends.push(self.strings.text.len() as u32);
        let sym = Sym(self.strings.ends.len() as u32);
        self.known.insert(text, sym);
        sym
    }

    pub fn get(&self, sym: Sym) -> &str {
        self.strings.get(sym)
    }

    pub fn finish(mut self) -> Strings {
        self.strings.text.shrink_to_fit();
        self.strings.ends.shrink_to_fit();
        self.strings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_equal_strings_once() {
        let mut interner = Interner::default();
        let syms = ["a", "", "Größe", "a"].map(|s| interner.add(s));
        assert_eq!(syms[0], syms[3]);
        assert!(syms[1].is_empty());
        let strings = interner.finish();
        assert_eq!(syms.map(|s| strings.get(s)), ["a", "", "Größe", "a"]);
        assert_eq!(strings.text, "aGröße");
        assert_eq!(strings.get(Sym(9)), "");
    }
}
