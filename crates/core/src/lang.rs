//! Language codes and the primary dialect of each language.

use crate::error::{Error, Result, quote};
use crate::xml::Attribute;

/// A language code in its usual spelling, such as `de`, `de-AT` or
/// `sr-Latn-RS`. Anything after the region is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lang(String);

impl Default for Lang {
    fn default() -> Self {
        Lang("en-US".to_owned())
    }
}

impl Lang {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split(['-', '_']).peekable();
        let letters = |s: &str| s.bytes().all(|b| b.is_ascii_alphabetic());
        let language = parts
            .next()
            .filter(|s| (2..=3).contains(&s.len()) && letters(s))?;
        let mut code = language.to_ascii_lowercase();
        if let Some(script) = parts.next_if(|s| s.len() == 4 && letters(s)) {
            let (first, rest) = script.split_at_checked(1)?;
            code.push('-');
            code.push_str(&first.to_ascii_uppercase());
            code.push_str(&rest.to_ascii_lowercase());
        }
        let region = |s: &str| {
            (s.len() == 2 && letters(s)) || (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
        };
        if let Some(region) = parts.next_if(|s| region(s)) {
            code.push('-');
            code.push_str(&region.to_ascii_uppercase());
        }
        Some(Lang(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The language without script and region.
    pub fn language(&self) -> &str {
        self.0.split('-').next().unwrap_or_default()
    }

    pub fn is_language_only(&self) -> bool {
        !self.0.contains('-')
    }

    /// The dialect whose locale file stands for the whole language.
    pub fn primary(&self) -> Self {
        let language = self.language();
        // For most languages the code of the country is that of the language.
        let region = match language {
            "ar" | "eu" | "la" => return Lang(language.to_owned()),
            "ca" => "AD",
            "cs" => "CZ",
            "cy" => "GB",
            "da" => "DK",
            "el" => "GR",
            "en" => "US",
            "et" => "EE",
            "fa" => "IR",
            "gl" => "ES",
            "he" => "IL",
            "hi" => "IN",
            "hy" => "AM",
            "ja" => "JP",
            "km" => "KH",
            "ko" => "KR",
            "ms" => "MY",
            "nb" | "nn" => "NO",
            "af" => "ZA",
            "bal" | "brh" | "pa" => "PK",
            "lij" => "IT",
            "sl" => "SI",
            "sr" => "Latn-RS",
            "sv" => "SE",
            "tl" => "PH",
            "uk" => "UA",
            "vi" => "VN",
            "zh" => "CN",
            _ => return Lang(format!("{language}-{}", language.to_ascii_uppercase())),
        };
        Lang(format!("{language}-{region}"))
    }

    /// The locale files to look at, the most specific one first.
    pub fn fallback(&self) -> Vec<Self> {
        let mut chain = Vec::with_capacity(3);
        if !self.is_language_only() {
            chain.push(self.clone());
        }
        for lang in [self.primary(), Lang::default()] {
            if !chain.contains(&lang) {
                chain.push(lang);
            }
        }
        chain
    }
}

/// CSL-M: the language of a translation and that of the original, if `language`
/// names both as in "en<de" or "de>en".
pub fn split_language(text: &str) -> Option<(&str, &str)> {
    let (translation, original) = match text.split_once('<') {
        Some(both) => both,
        None => text.split_once('>').map(|(from, to)| (to, from))?,
    };
    Some((translation.trim(), original.trim()))
}

/// The languages for which a CSL-M style has layouts of their own.
#[derive(Clone, Debug, Default)]
pub struct Languages {
    /// Every language once. The number of a language is its place in this list
    /// plus one, because 0 stands for the language of the document.
    known: Vec<Lang>,
    /// The numbers of the languages in each list of the style.
    lists: Vec<Vec<u8>>,
}

impl Languages {
    /// Every language needs a locale of its own in memory.
    const MAX: usize = 64;

    /// Reads an attribute with a list of codes and returns the index of the
    /// list. Problems with single codes are passed to `warn`.
    pub fn read(&mut self, a: &Attribute, mut warn: impl FnMut(usize, String)) -> Result<u32> {
        let unknown = |code: &str| warn(a.offset, format!("unknown language {}", quote(code)));
        let error = || Error::invalid(a.offset, "the style has too many languages");
        self.add(&a.value, unknown).ok_or_else(error)
    }

    /// Unknown codes are passed to `warn`. The result is `None` if there are
    /// too many different ones.
    fn add(&mut self, codes: &str, mut warn: impl FnMut(&str)) -> Option<u32> {
        let mut list = Vec::new();
        for code in codes.split_ascii_whitespace() {
            let Some(lang) = Lang::parse(code) else {
                warn(code);
                continue;
            };
            let index = self.known.iter().position(|known| *known == lang);
            let index = index.unwrap_or(self.known.len());
            if index == self.known.len() {
                if index == Self::MAX {
                    return None;
                }
                self.known.push(lang);
            }
            let number = index as u8 + 1;
            if !list.contains(&number) {
                list.push(number);
            }
        }
        self.lists.push(list);
        Some(self.lists.len() as u32 - 1)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Lang> {
        self.known.iter()
    }

    /// Whether the list with this index is meant for a language. The result is
    /// the number of the first entry of the same language. It may be another
    /// dialect, because the style decides which one it uses.
    pub fn find(&self, list: u32, lang: &Lang) -> Option<u8> {
        let list = self.lists.get(list as usize)?;
        let known = |number: &u8| self.known.get(usize::from(*number).checked_sub(1)?);
        let is_meant = list.iter().filter_map(known).any(|entry| {
            entry == lang
                || (entry.is_language_only() && entry.language() == lang.language())
                || (lang.is_language_only() && *entry == lang.primary())
        });
        let is_same = |number: &&u8| known(number).is_some_and(|l| l.language() == lang.language());
        list.iter().find(is_same).copied().filter(|_| is_meant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_codes() {
        let parse = |text| Lang::parse(text).map(|l| l.0);
        assert_eq!(parse("DE_at").as_deref(), Some("de-AT"));
        assert_eq!(parse("sr-latn-rs").as_deref(), Some("sr-Latn-RS"));
        assert_eq!(parse("es-419").as_deref(), Some("es-419"));
        assert_eq!(parse("en-US-x-sort-ja").as_deref(), Some("en-US"));
        assert_eq!(
            [parse(""), parse("x"), parse("../../etc"), parse("é-é")],
            [const { None }; 4]
        );
    }

    #[test]
    fn falls_back_to_the_primary_dialect_and_english() {
        let chain = |text| -> Vec<String> {
            Lang::parse(text)
                .unwrap()
                .fallback()
                .into_iter()
                .map(|l| l.0)
                .collect()
        };
        assert_eq!(chain("de-AT"), ["de-AT", "de-DE", "en-US"]);
        assert_eq!(chain("fr"), ["fr-FR", "en-US"]);
        assert_eq!(chain("en-US"), ["en-US"]);
        assert_eq!(chain("eu"), ["eu", "en-US"]);
    }

    #[test]
    fn finds_languages_in_lists() {
        let mut languages = Languages::default();
        let mut unknown = Vec::new();
        for list in ["ru de-AT de", "de-DE", "de-AT", "sr-Latn-RS", "x de"] {
            let added = languages.add(list, |code| unknown.push(code.to_owned()));
            assert!(added.is_some());
        }
        assert_eq!(unknown, ["x"]);
        let find = |list, lang| languages.find(list, &Lang::parse(lang).unwrap());
        for (list, lang, expected) in [
            (0, "ru", Some(1)),
            (0, "de-AT", Some(2)),
            (0, "de", Some(2)),
            (0, "de-DE", Some(2)),
            (0, "fr", None),
            (1, "de", Some(4)),
            (1, "de-AT", None),
            (2, "de", None),
            (3, "sr", Some(5)),
            (4, "de-CH", Some(3)),
            (9, "de", None),
        ] {
            assert_eq!(find(list, lang), expected, "{list} {lang}");
        }
    }

    #[test]
    fn limits_the_number_of_languages() {
        let mut languages = Languages::default();
        let codes: Vec<String> = ('a'..='z').map(|c| format!("a{c} b{c} c{c}")).collect();
        assert_eq!(languages.add(&codes.join(" "), |_| {}), None);
        assert_eq!(languages.iter().count(), Languages::MAX);
    }
}
