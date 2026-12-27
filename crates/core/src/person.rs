//! The parts of personal names: particles, suffixes and initials.

use crate::reference::{Name, Reference};

/// A name whose parts are all told apart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Person<'a> {
    pub family: &'a str,
    pub given: &'a str,
    pub dropping: &'a str,
    pub non_dropping: &'a str,
    pub suffix: &'a str,
    pub comma_suffix: bool,
    /// The family name stands first and nothing is turned around.
    pub family_first: bool,
    /// The only name, which stands in `family`, is a given name.
    pub is_given: bool,
    /// The only name, which stands in `family`, is that of an institution.
    pub is_literal: bool,
}

impl<'a> Person<'a> {
    /// All that tells this name from others. The name of an institution can
    /// be stored as `literal` or as `family`.
    pub fn parts(&self) -> [&'a str; 5] {
        [
            self.family,
            self.given,
            self.dropping,
            self.non_dropping,
            self.suffix,
        ]
    }

    /// Reads a name. Many programs only store a family and a given name, so
    /// particles in lower case and a suffix behind a comma are split off.
    pub fn new(reference: &'a Reference, name: &Name) -> Self {
        let get = |span| reference.get(span).trim();
        let mut person = Person {
            family: get(name.family),
            given: get(name.given),
            dropping: get(name.dropping_particle),
            non_dropping: get(name.non_dropping_particle),
            suffix: get(name.suffix),
            comma_suffix: name.comma_suffix,
            family_first: name.static_ordering,
            is_given: false,
            is_literal: false,
        };
        if person.family.is_empty() {
            // Nothing to turn around, abbreviate or format in another way.
            let literal = get(name.literal);
            let only = if literal.is_empty() {
                person.given
            } else {
                literal
            };
            return Person {
                family: only,
                is_given: literal.is_empty(),
                is_literal: !literal.is_empty(),
                ..Person::default()
            };
        }
        let quoted = person.family.strip_prefix('"');
        if let Some(family) = quoted.and_then(|family| family.strip_suffix('"')) {
            person.family = family;
        } else if name.parse_names != Some(false) {
            person.split();
        }
        person
    }

    fn split(&mut self) {
        if self.suffix.is_empty()
            && let Some((given, suffix)) = self.given.split_once(',')
        {
            self.given = given.trim_end();
            // Zotero asks for a comma in front of the suffix with "!".
            let forced = suffix.strip_prefix('!');
            self.comma_suffix |= forced.is_some();
            self.suffix = forced.unwrap_or(suffix).trim();
        }
        if self.non_dropping.is_empty() {
            (self.non_dropping, self.family) = split_family(self.family);
        }
        if self.dropping.is_empty() {
            (self.given, self.dropping) = split_given(self.given);
        }
    }

    /// Whether the name is written like a Chinese, Japanese or Korean one:
    /// the family name first, without any space.
    pub fn is_east_asian(&self) -> bool {
        let is = |text: &str| text.chars().next().is_some_and(is_east_asian);
        is(self.family) && (self.given.is_empty() || is(self.given))
    }
}

pub fn is_east_asian(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11ff}'
        | '\u{2e80}'..='\u{2fdf}'
        | '\u{3005}'..='\u{3007}'
        | '\u{3040}'..='\u{318f}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7af}'
        | '\u{f900}'..='\u{faff}'
        | '\u{ff66}'..='\u{ff9f}'
        | '\u{20000}'..='\u{3ffff}')
}

/// Also true for Dutch "'t", which starts with an apostrophe.
fn starts_lower(text: &str) -> bool {
    let text = text.strip_prefix(['\'', '’']).unwrap_or(text);
    text.chars().next().is_some_and(char::is_lowercase)
}

/// Splits "van der Waals", "d'Alembert" or "al-Hakim" before the last part.
/// The first part is empty if there is no particle.
fn split_family(family: &str) -> (&str, &str) {
    let mut end = 0;
    let mut rest = family;
    while starts_lower(rest) {
        let is_end = |c: char| c.is_whitespace() || matches!(c, '\'' | '’' | '-');
        let found = rest.char_indices().skip(1).find(|(_, c)| is_end(*c));
        let Some((at, _)) = found else {
            break;
        };
        let (word, behind) = rest.split_at_checked(at).unwrap_or_default();
        let separator = behind.chars().next().map_or(0, char::len_utf8);
        let behind = behind.get(separator..).unwrap_or_default();
        if behind.starts_with(char::is_whitespace) || behind.is_empty() {
            break;
        }
        let is_space = rest
            .get(at..)
            .is_some_and(|r| r.starts_with(char::is_whitespace));
        // "jean-luc" and "o'brien" are names, not particles.
        if !is_space && (word.chars().count() > 4 || starts_lower(behind)) {
            break;
        }
        end = family.len() - behind.len();
        rest = behind;
    }
    let (particle, family) = family.split_at_checked(end).unwrap_or_default();
    (particle.trim_end(), family)
}

/// Splits "Alexander von" after the last word that starts with a capital.
fn split_given(given: &str) -> (&str, &str) {
    let mut start = given.len();
    for word in given.split_whitespace().rev() {
        if !starts_lower(word) || word.ends_with('.') {
            let (given, particle) = given.split_at_checked(start).unwrap_or_default();
            return (given.trim_end(), particle.trim_start());
        }
        start = word.as_ptr() as usize - given.as_ptr() as usize;
    }
    (given, "")
}

/// How given names are shortened.
#[derive(Clone, Copy, Debug)]
pub struct Initials<'a> {
    /// Stands behind every initial.
    pub with: &'a str,
    /// Otherwise only names that are initials already are changed.
    pub shorten: bool,
    /// Keep the hyphen of "Jean-Luc".
    pub hyphen: bool,
}

/// What was written last.
#[derive(Clone, Copy, PartialEq)]
enum Last {
    Initial,
    /// An initial with this hyphen behind it.
    Hyphen(char),
    Word,
}

/// Some styles put this character behind initials to forbid a line break.
const NO_BREAK: char = '\u{feff}';

fn is_space(c: char) -> bool {
    c.is_whitespace() || c == NO_BREAK
}

/// Publishers also use the hyphens that Unicode has in addition to that of
/// ASCII, the second of which forbids a line break.
fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}')
}

fn ends_piece(c: char) -> bool {
    c == '.' || is_hyphen(c)
}

/// Whether a word that starts with this letter is a name, unlike a particle in
/// lower case. Hebrew, Arabic and Syriac have no capitals. Other scripts of this
/// kind need more than one character for an initial or do not use any.
fn begins_name(c: char) -> bool {
    c.is_uppercase() || (matches!(c, '\u{590}'..='\u{77f}') && c.is_alphabetic())
}

impl Initials<'_> {
    pub fn write(&self, given: &str, out: &mut String) {
        let start = out.len();
        // Markup is copied, and the names in it are shortened.
        let mut rest = given;
        let mut last = Last::Initial;
        while let Some(at) = rest.find('<') {
            let (text, tag) = rest.split_at_checked(at).unwrap_or_default();
            let end = tag.find('>').map_or(tag.len(), |end| end + 1);
            let (tag, behind) = tag.split_at_checked(end).unwrap_or_default();
            last = self.write_text(text, start, last, out);
            // The space behind an initial moves out of the markup.
            let length = start + out.get(start..).unwrap_or_default().trim_end().len();
            let moves = tag.starts_with("</") && length < out.len();
            if moves {
                out.truncate(length);
            }
            out.push_str(tag);
            if moves {
                out.push(' ');
            }
            rest = behind;
        }
        self.write_text(rest, start, last, out);
        let written = out.get(start..).unwrap_or_default();
        out.truncate(start + written.trim_end_matches(is_space).len());
    }

    /// Writes text without markup.
    fn write_text(&self, text: &str, start: usize, mut last: Last, out: &mut String) -> Last {
        let mut has_space = text.starts_with(char::is_whitespace);
        if has_space && last == Last::Word && !out.ends_with(' ') {
            out.push(' ');
        }
        let mut words = text.split_whitespace().peekable();
        while let Some(word) = words.next() {
            let begins = |piece: &str| piece.starts_with(begins_name);
            let is_initials = || {
                word.split_inclusive(ends_piece).all(|piece| {
                    let name = piece.trim_end_matches(ends_piece);
                    let is_short = name.chars().count() == 1 || piece.ends_with('.');
                    name.is_empty() || (begins(name) && is_short)
                })
            };
            if begins(word.trim_start_matches(is_hyphen)) && (self.shorten || is_initials()) {
                last = self.write_word(word, last, out);
                has_space = true;
                continue;
            }
            // The period of "J ." belongs to the initial.
            if word == "." && last != Last::Word {
                continue;
            }
            last = Last::Word;
            // Particles, nicknames in quotation marks and other scripts.
            if has_space && out.len() > start && !out.ends_with(' ') {
                out.truncate(out.trim_end_matches(NO_BREAK).len());
                out.push(' ');
            }
            out.push_str(word);
            has_space = true;
            if words.peek().is_some() || text.ends_with(char::is_whitespace) {
                out.push(' ');
            }
        }
        last
    }

    /// Writes the initials of one word, which can have several as in "J.-L.".
    fn write_word(&self, word: &str, mut last: Last, out: &mut String) -> Last {
        for piece in word.split_inclusive(ends_piece) {
            let name = piece.trim_end_matches(ends_piece);
            let mut letters = name.chars();
            if let Some(first) = letters.next().filter(|c| begins_name(*c)) {
                if let (Last::Hyphen(hyphen), true) = (last, self.hyphen) {
                    out.truncate(out.trim_end_matches(is_space).len());
                    out.push(hyphen);
                }
                let rest = letters.as_str();
                // The apostrophe in "D’Arcy" ends them.
                let capitals = rest.find(|c: char| !c.is_uppercase()).unwrap_or(0);
                if piece.ends_with('.') {
                    // "Ph." is an abbreviation that somebody chose.
                    out.push_str(name);
                } else {
                    out.push(first);
                    // Two capitals, as in "TSerendorj", stand for one letter.
                    let more = rest.get(..capitals).unwrap_or_default();
                    out.extend(more.chars().flat_map(char::to_lowercase));
                }
                out.push_str(self.with);
            }
            // In "J.-L." the hyphen is a piece of its own.
            let hyphen = piece.chars().next_back().filter(|c| is_hyphen(*c));
            last = hyphen.map_or(Last::Initial, Last::Hyphen);
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Limits;

    #[test]
    fn splits_names() {
        let split = |family: &str, given: &str| {
            let json = format!(
                r#"{{"id": "1", "author": [{{"family": {family:?}, "given": {given:?}}}]}}"#
            );
            let reference = Reference::parse_all(json.as_bytes(), &Limits::default());
            let reference = reference.unwrap().remove(0);
            let person = Person::new(&reference, &reference.names(0, 1)[0]);
            let comma = if person.comma_suffix { "," } else { "" };
            format!(
                "{}|{}|{}|{}|{comma}{}",
                person.given, person.dropping, person.non_dropping, person.family, person.suffix
            )
        };
        for (family, given, expected) in [
            ("Doe", "Jo", "Jo|||Doe|"),
            ("van der Waals", "J. D.", "J. D.||van der|Waals|"),
            ("d'Alembert", "Jean", "Jean||d'|Alembert|"),
            ("in 't Veld", "Jan", "Jan||in 't|Veld|"),
            ("al-Hakim", "Tawfiq", "Tawfiq||al-|Hakim|"),
            ("Van Dyke", "Dick", "Dick|||Van Dyke|"),
            ("hooks", "bell", "bell|||hooks|"),
            ("Humboldt", "Alexander von", "Alexander|von||Humboldt|"),
            ("Cruz", "Juan de la, III", "Juan|de la||Cruz|III"),
            ("Doe", "Jo,! Jr.", "Jo|||Doe|,Jr."),
            ("\"van Gogh\"", "V", "V|||van Gogh|"),
            ("van ", "V", "V|||van|"),
        ] {
            assert_eq!(split(family, given), expected);
        }
        assert_eq!(split("", "Only"), "|||Only|");
    }

    #[test]
    fn writes_initials() {
        for (given, dots, letters, kept) in [
            ("Jean-Luc", "J.-L.", "J-L", "Jean-Luc"),
            ("J.-L.", "J.-L.", "J-L", "J.-L."),
            ("J.L.", "J. L.", "JL", "J. L."),
            ("Jean Luc M", "J. L. M.", "JLM", "Jean Luc M."),
            ("Jean de", "J. de", "J de", "Jean de"),
            ("Ph. M.", "Ph. M.", "PhM", "Ph. M."),
            ("Guo-ping", "G.", "G", "Guo-ping"),
            (
                "J. \"Jay\" R.",
                "J. \"Jay\" R.",
                "J \"Jay\" R",
                "J. \"Jay\" R.",
            ),
            ("Éric", "É.", "É", "Éric"),
            ("Jean‐Luc", "J.‐L.", "J‐L", "Jean‐Luc"),
            ("J.‑L.", "J.‑L.", "J‑L", "J.‑L."),
            ("J . L .", "J. L.", "JL", "J. L."),
            ("JL", "J.", "J", "JL"),
            ("JL.", "JL.", "JL", "JL."),
            ("TSeren", "Ts.", "Ts", "TSeren"),
            ("D’Arcy M'Bala", "D. M.", "DM", "D’Arcy M'Bala"),
            (
                "<b>John</b> Q",
                "<b>J.</b> Q.",
                "<b>J</b>Q",
                "<b>John</b> Q.",
            ),
            (
                "<b>Jo</b>-Quin",
                "<b>J.</b>-Q.",
                "<b>J</b>-Q",
                "<b>Jo</b>-Quin",
            ),
            (
                "<b>Jo</b> de",
                "<b>J.</b> de",
                "<b>J</b> de",
                "<b>Jo</b> de",
            ),
            ("a < b", "a < b", "a < b", "a < b"),
            ("jean", "jean", "jean", "jean"),
            ("משה בן-ציון", "מ. ב.-צ.", "מב-צ", "משה בן-ציון"),
            ("أ.ب.", "أ. ب.", "أب", "أ. ب."),
            ("สมชาย", "สมชาย", "สมชาย", "สมชาย"),
            ("", "", "", ""),
        ] {
            let write = |with, shorten| {
                let mut out = String::from("x");
                let initials = Initials {
                    with,
                    shorten,
                    hyphen: true,
                };
                initials.write(given, &mut out);
                out.split_off(1)
            };
            assert_eq!(write(". ", true), dots);
            assert_eq!(write("", true), letters);
            assert_eq!(write(". ", false), kept);
        }
        let mut out = String::new();
        let initials = Initials {
            with: ". ",
            shorten: true,
            hyphen: false,
        };
        initials.write("Jean-Luc", &mut out);
        assert_eq!(out, "J. L.");
        out.clear();
        let with = ".\u{feff}";
        Initials { with, ..initials }.write("A B", &mut out);
        assert_eq!(out, "A.\u{feff}B.");
        out.clear();
        let some = Initials {
            shorten: false,
            hyphen: true,
            with,
        };
        some.write("A.-B.C. Dora", &mut out);
        assert_eq!(out, "A.-B.\u{feff}C. Dora");
    }
}
