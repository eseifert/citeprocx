//! Lists of short forms that users choose themselves, such as "J. Biol." for a
//! journal.

use crate::error::{Error, Limits, Result};
use crate::json::{Reader, Value};
use crate::sorting::sort_by_key;
use crate::vocab::{Variable, words};

words! {
/// What the entries of a list are short forms of.
Category {
    /// Bodies of law and literature that have a name of their own.
    Classic = "classic",
    CollectionTitle = "collection-title",
    ContainerTitle = "container-title",
    /// Names for single references, by their `id`.
    Hereinafter = "hereinafter",
    InstitutionEntire = "institution-entire",
    InstitutionPart = "institution-part",
    Number = "number",
    Place = "place",
    Title = "title",
}
}

impl Category {
    /// The list for the short form of a variable.
    pub fn of(variable: Variable) -> Option<Self> {
        Some(match variable {
            Variable::Title
            | Variable::TitleShort
            | Variable::Event
            | Variable::Genre
            | Variable::Medium => Category::Title,
            Variable::ContainerTitle | Variable::Archive => Category::ContainerTitle,
            Variable::CollectionTitle => Category::CollectionTitle,
            Variable::Publisher => Category::InstitutionPart,
            Variable::PublisherPlace
            | Variable::EventPlace
            | Variable::ArchivePlace
            | Variable::Country
            | Variable::Jurisdiction => Category::Place,
            _ => return None,
        })
    }

    /// The list for a variable that has its short form in every place.
    pub fn of_number(variable: Variable) -> Option<Self> {
        let is_number = matches!(
            variable,
            Variable::ChapterNumber
                | Variable::CollectionNumber
                | Variable::Edition
                | Variable::Issue
                | Variable::Number
                | Variable::NumberOfPages
                | Variable::NumberOfVolumes
                | Variable::Page
                | Variable::Volume
        );
        is_number.then_some(Category::Number)
    }
}

/// The start and the end of a text.
type Range = (u32, u32);

#[derive(Clone, Copy, Debug)]
struct Entry {
    list: Range,
    category: Category,
    long: Range,
    short: Range,
}

/// Short forms for titles, places, institutions and numbers.
///
/// There is a list for every jurisdiction and one for all others. A reference
/// uses the list of its own jurisdiction, then those of the larger ones around
/// it, and then the general one.
#[derive(Clone, Debug, Default)]
pub struct Abbreviations {
    text: String,
    /// Sorted by the list, the category and the long form.
    entries: Vec<Entry>,
}

impl Abbreviations {
    /// Reads lists in the format of Juris-M:
    ///
    /// ```json
    /// { "default": { "container-title": { "Journal of Biology": "J. Biol." } },
    ///   "us:ny": { "place": { "New York": "N.Y." } } }
    /// ```
    ///
    /// Categories that no style can ask for are left out.
    pub fn parse(json: &[u8], limits: &Limits) -> Result<Self> {
        let mut reader = Reader::new(json, limits)?;
        let mut lists = Abbreviations::default();
        lists.object(&mut reader)?;
        while let Some(list) = reader.key()? {
            let list = lists.add(&list);
            lists.object(&mut reader)?;
            while let Some(category) = reader.key()? {
                let category = Category::parse(&category);
                let Some(category) = category else {
                    let value = reader.value()?;
                    reader.skip(&value)?;
                    continue;
                };
                lists.object(&mut reader)?;
                while let Some(long) = reader.key()? {
                    match reader.value()? {
                        Value::String(short) => {
                            let (long, short) = (lists.add(&long), lists.add(&short));
                            lists.entries.push(Entry {
                                list,
                                category,
                                long,
                                short,
                            });
                        }
                        other => reader.skip(&other)?,
                    }
                }
            }
        }
        reader.finish()?;
        let Abbreviations { text, entries } = &mut lists;
        let get = |(start, end): Range| text.get(start as usize..end as usize);
        let key = |entry: &Entry| (get(entry.list), entry.category, get(entry.long));
        // The last of several equal keys counts.
        entries.reverse();
        sort_by_key(entries, key);
        entries.dedup_by(|a, b| key(a) == key(b));
        entries.shrink_to_fit();
        text.shrink_to_fit();
        Ok(lists)
    }

    fn object(&self, reader: &mut Reader) -> Result<()> {
        let offset = reader.offset();
        match reader.value()? {
            Value::Object => Ok(()),
            _ => Err(Error::invalid(offset, "expected an object")),
        }
    }

    fn add(&mut self, text: &str) -> Range {
        // The input is smaller than 4 GiB, and escapes only become shorter.
        let start = self.text.len() as u32;
        self.text.push_str(text);
        (start, self.text.len() as u32)
    }

    fn get(&self, (start, end): Range) -> &str {
        let text = self.text.get(start as usize..end as usize);
        text.unwrap_or_default()
    }

    /// Finds the short form for a reference from this jurisdiction.
    pub(crate) fn find(&self, jurisdiction: &str, category: Category, long: &str) -> Option<&str> {
        if long.is_empty() {
            return None;
        }
        // Codes are short. Many levels of hostile ones would cost much time.
        let mut list = Some(jurisdiction).filter(|j| j.len() <= 128).unwrap_or("");
        while !list.is_empty() {
            if let Some(short) = self.find_in(list, category, long) {
                return Some(short);
            }
            list = list.rsplit_once(':').map_or("", |(outer, _)| outer);
        }
        self.find_in("default", category, long)
    }

    fn find_in(&self, list: &str, category: Category, long: &str) -> Option<&str> {
        let key = |entry: &Entry| (self.get(entry.list), entry.category, self.get(entry.long));
        let wanted = (list, category, long);
        let found = self
            .entries
            .binary_search_by(|entry| key(entry).cmp(&wanted));
        let entry = self.entries.get(found.ok()?)?;
        Some(self.get(entry.short))
    }
}

/// What the user wants to happen together with a short form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Command<'a> {
    /// The number that the condition `cite-form` reads.
    pub cite_form: Option<u16>,
    /// Variables that the short form makes superfluous, separated by commas.
    /// With `authority:N.Y.` it is only this text in the variable.
    pub superfluous: &'a str,
}

/// Splits a short form such as `#1!publisher,volume>>>J. Biol.` into the command
/// and the text.
pub fn split(short: &str) -> (Command<'_>, &str) {
    let is_command = short.starts_with(['!', '#']);
    let Some((command, text)) = short.split_once(">>>").filter(|_| is_command) else {
        return (Command::default(), short);
    };
    let (number, superfluous) = command.split_once('!').unwrap_or((command, ""));
    let number = number.strip_prefix('#').and_then(|n| n.parse().ok());
    let command = Command {
        cite_form: number,
        superfluous,
    };
    (command, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<Abbreviations> {
        Abbreviations::parse(json.as_bytes(), &Limits::default())
    }

    #[test]
    fn finds_the_list_of_a_jurisdiction() {
        let lists = parse(
            r#"{"default": {"place": {"A": "a", "B": "b"}, "unknown": {"A": [1]}},
                "us": {"place": {"A": "first", "A": "us"}, "title": {"A": "t", "C": 5}},
                "us:ny": {"place": {"A": "ny"}}}"#,
        );
        let lists = lists.unwrap();
        for (jurisdiction, category, long, expected) in [
            ("", Category::Place, "A", Some("a")),
            ("de", Category::Place, "A", Some("a")),
            ("us", Category::Place, "A", Some("us")),
            ("us:ca", Category::Place, "A", Some("us")),
            ("us:ny:x", Category::Place, "A", Some("ny")),
            ("us:ny", Category::Place, "B", Some("b")),
            ("us:ny", Category::Title, "A", Some("t")),
            ("us:ny", Category::Title, "B", None),
            ("us", Category::Title, "C", None),
            ("us", Category::Title, "", None),
        ] {
            assert_eq!(lists.find(jurisdiction, category, long), expected);
        }
    }

    #[test]
    fn refuses_other_data() {
        for json in [
            "[]",
            r#"{"us": 1}"#,
            r#"{"us": {"place": []}}"#,
            "{",
            "{} 1",
        ] {
            assert!(parse(json).is_err(), "{json}");
        }
        assert!(parse("{}").is_ok());
        let limits = Limits {
            json_bytes: 10,
            ..Limits::default()
        };
        assert!(Abbreviations::parse(b"{\"default\": {}}", &limits).is_err());
    }

    #[test]
    fn splits_commands() {
        for (short, cite_form, superfluous, text) in [
            ("!genre,title>>>x", None, "genre,title", "x"),
            ("#1>>>x", Some(1), "", "x"),
            ("#20!genre>>>x", Some(20), "genre", "x"),
            ("#99999>>>x", None, "", "x"),
            ("a>>>x", None, "", "a>>>x"),
            ("!x", None, "", "!x"),
        ] {
            let command = Command {
                cite_form,
                superfluous,
            };
            assert_eq!(split(short), (command, text), "{short}");
        }
    }
}
