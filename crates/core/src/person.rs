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
}

impl<'a> Person<'a> {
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

fn starts_lower(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_lowercase)
}

/// Splits "van der Waals", "d'Alembert" or "al-Hakim" before the last part.
/// The first part is empty if there is no particle.
fn split_family(family: &str) -> (&str, &str) {
    let mut end = 0;
    let mut rest = family;
    while starts_lower(rest) {
        let Some(at) = rest.find(|c: char| c.is_whitespace() || matches!(c, '\'' | '’' | '-'))
        else {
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

impl Initials<'_> {
    pub fn write(&self, given: &str, out: &mut String) {
        let start = out.len();
        for word in given.split_whitespace() {
            let is_initials = || {
                let mut pieces = word.split(['.', '-']).filter(|piece| !piece.is_empty());
                pieces.all(|p| p.chars().count() == 1 && p.starts_with(char::is_uppercase))
            };
            let starts_name = word.starts_with(char::is_uppercase);
            if starts_name && (self.shorten || is_initials()) {
                self.write_word(word, out);
                continue;
            }
            // Particles, nicknames in quotation marks and other scripts.
            if out.len() > start && !out.ends_with(' ') {
                out.push(' ');
            }
            out.push_str(word);
            out.push(' ');
        }
        out.truncate(start + out.get(start..).unwrap_or_default().trim_end().len());
    }

    /// Writes the initials of one word, which can have several as in "J.-L.".
    fn write_word(&self, word: &str, out: &mut String) {
        let mut after_hyphen = false;
        for piece in word.split_inclusive(['.', '-']) {
            let name = piece.trim_end_matches(['.', '-']);
            let mut letters = name.chars();
            if let Some(first) = letters.next().filter(|c| c.is_uppercase()) {
                if after_hyphen && self.hyphen {
                    out.truncate(out.trim_end().len());
                    out.push('-');
                }
                // "Ph." is an abbreviation that somebody chose.
                let rest = letters.as_str();
                if piece.ends_with('.') && !rest.is_empty() && !rest.contains(char::is_uppercase) {
                    out.push_str(name);
                } else {
                    out.push(first);
                }
                out.push_str(self.with);
            }
            // In "J.-L." the hyphen is a piece of its own.
            after_hyphen = piece.ends_with('-');
        }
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
            ("JL", "J.", "J", "JL"),
            ("jean", "jean", "jean", "jean"),
            ("משה", "משה", "משה", "משה"),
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
    }
}
