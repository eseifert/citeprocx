//! Which versions of a field are shown if the data has it in several languages.

use crate::lang::Lang;
use crate::reference::{Reference, Variant};
use crate::vocab::Variable;

/// One of the versions that a field can have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Version {
    /// The field itself.
    #[default]
    Original,
    /// The first one from [`Multilingual::transliterations`].
    Transliteration,
    /// The first one from [`Multilingual::translations`].
    Translation,
}

/// The versions that are shown of a field. An additional one comes with the
/// texts in front of and behind it, such as `" ["` and `"]"`. It is left out if
/// the data does not have it or if it is the same as the main one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Versions {
    /// The original takes its place if the data does not have it.
    pub main: Version,
    pub original: Option<[String; 2]>,
    pub transliteration: Option<[String; 2]>,
    pub translation: Option<[String; 2]>,
}

/// What a document shows of fields that the data has in several languages, as
/// in the `multi` objects of Jurism. By default this is the original.
///
/// The tags of languages, such as `ja-alalc97` or `en`, are compared with those
/// in the data. The first one that a field has is used. A style can name more
/// of them in its `default-locale`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Multilingual {
    pub transliterations: Vec<String>,
    pub translations: Vec<String>,
    /// The versions by which references are sorted instead of the original.
    pub sorting: Vec<String>,
    pub persons: Versions,
    pub institutions: Versions,
    /// Titles of works, series and events, and genres and media.
    pub titles: Versions,
    /// Titles of journals and other containers, and names of archives.
    pub journals: Versions,
    pub publishers: Versions,
    pub places: Versions,
}

impl Multilingual {
    /// The setting for a variable with a text, if it can have versions.
    fn of_text(&self, variable: Variable) -> Option<&Versions> {
        Some(match variable {
            Variable::Title
            | Variable::TitleShort
            | Variable::CollectionTitle
            | Variable::Event
            | Variable::Genre
            | Variable::Medium => &self.titles,
            Variable::ContainerTitle | Variable::Archive => &self.journals,
            Variable::Publisher => &self.publishers,
            Variable::PublisherPlace
            | Variable::EventPlace
            | Variable::ArchivePlace
            | Variable::Jurisdiction => &self.places,
            _ => return None,
        })
    }
}

/// The tags in the `default-locale` of a style, as in
/// `en-US-x-translit-ja-alalc97-x-sort-ja-Hrkt`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tags {
    transliterations: Vec<String>,
    translations: Vec<String>,
    sorting: Vec<String>,
}

impl Tags {
    pub fn parse(default_locale: &str) -> Self {
        let mut tags = Tags::default();
        let text: String = default_locale.split_whitespace().collect();
        for part in text.split("-x-").skip(1) {
            let (list, tag) = match part.split_once('-') {
                Some(("translit", tag)) => (&mut tags.transliterations, tag),
                Some(("translat", tag)) => (&mut tags.translations, tag),
                Some(("sort", tag)) => (&mut tags.sorting, tag),
                _ => continue,
            };
            list.push(tag.to_owned());
        }
        tags
    }
}

/// What the user and the style want together.
#[derive(Clone, Debug)]
pub struct Wanted {
    versions: Multilingual,
    /// The language of the document without its region.
    language: String,
}

impl Wanted {
    /// `None` if only the original is ever shown.
    pub fn new(user: Option<&Multilingual>, style: &Tags, lang: &Lang) -> Option<Self> {
        if user.is_none() && style.sorting.is_empty() {
            return None;
        }
        let mut versions = user.cloned().unwrap_or_default();
        versions
            .transliterations
            .extend_from_slice(&style.transliterations);
        versions.translations.extend_from_slice(&style.translations);
        versions.sorting.extend_from_slice(&style.sorting);
        Some(Wanted {
            versions,
            language: lang.language().to_owned(),
        })
    }

    pub fn of_text(&self, variable: Variable) -> Option<&Versions> {
        self.versions.of_text(variable)
    }

    pub fn of_name(&self, is_institution: bool) -> &Versions {
        if is_institution {
            &self.versions.institutions
        } else {
            &self.versions.persons
        }
    }

    /// Finds a version among all that the data has of a field.
    pub fn find<'v, K, V>(
        &self,
        reference: &Reference,
        variants: &'v [Variant<K, V>],
        purpose: Purpose,
    ) -> Option<&'v Variant<K, V>> {
        let versions = &self.versions;
        let (tags, last) = match purpose {
            Purpose::Main(Version::Transliteration)
            | Purpose::Additional(Version::Transliteration) => (&versions.transliterations, None),
            Purpose::Main(Version::Translation) => (&versions.translations, None),
            // The readers of the document know its language.
            Purpose::Additional(Version::Translation) => {
                (&versions.translations, Some(&self.language))
            }
            Purpose::Sorting => (&versions.sorting, None),
            Purpose::Main(Version::Original) | Purpose::Additional(Version::Original) => {
                return None;
            }
        };
        let with = |tag: &str| {
            let mut variants = variants.iter();
            variants.find(|v| reference.get(v.language).eq_ignore_ascii_case(tag))
        };
        tags.iter().chain(last).find_map(|tag| {
            // Without a match, one that only names the language is as good.
            let language = tag.split('-').next().unwrap_or_default();
            with(tag).or_else(|| with(language))
        })
    }
}

/// What a version is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Main(Version),
    Additional(Version),
    Sorting,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags() {
        let text = "en-US-x-translit-ja-alalc97\n -x-translit-zh-x-sort-ja-Hrkt-x-new-de";
        let tags = Tags::parse(text);
        assert_eq!(tags.transliterations, ["ja-alalc97", "zh"]);
        assert_eq!(tags.sorting, ["ja-Hrkt"]);
        assert!(tags.translations.is_empty());
        assert_eq!(Tags::parse("en-US"), Tags::default());
    }
}
