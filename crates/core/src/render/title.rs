//! CSL-M: the main title and the subtitle, and articles in front of a title.

use std::borrow::Cow;

use super::{BYTES_PER_STEP, Walker};
use crate::csl_m::{Extra, NoiseWords};
use crate::error::Result;
use crate::style::Node;
use crate::vocab::Variable;

/// A title such as "Main title: subtitle".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Title<'t> {
    pub main: &'t str,
    /// What stands between the two, as it was typed.
    separator: &'t str,
    pub sub: &'t str,
}

/// What can stand in front of a subtitle.
const SEPARATORS: [&str; 9] = [": ", " : ", " -- ", " - ", " — ", "—", ". ", "? ", "! "];

/// The places where a title could be divided.
fn separators(title: &str) -> impl Iterator<Item = (usize, &'static str)> {
    let mut end = 0;
    let starts = title.char_indices().skip(1);
    starts.filter_map(move |(start, _)| {
        let (front, rest) = title.split_at_checked(start).filter(|_| start >= end)?;
        let separator = SEPARATORS.into_iter().find(|s| rest.starts_with(s))?;
        end = start + separator.len();
        // "U.S. policy" and "E. coli" are no sentences.
        let is_shortened = separator == ". " && front.ends_with(char::is_uppercase);
        (!is_shortened).then_some((start, separator))
    })
}

impl<'t> Title<'t> {
    /// `short` is the short title of the reference. It often is the main title.
    pub fn split(title: &'t str, short: &str) -> Self {
        let title = title.trim();
        let short = short.trim();
        let behind_short = same_start(title, short).filter(|_| !short.is_empty());
        let at_short = behind_short.and_then(|end| {
            let (main, rest) = title.split_at_checked(end)?;
            let separators = SEPARATORS.iter();
            let separator = separators.copied().find(|s| rest.starts_with(s));
            // The mark can belong to the short title.
            let is_marked = main.ends_with(['?', '!']) && rest.starts_with(' ');
            Some((end, separator.or(is_marked.then_some(" "))?))
        });
        // Among several places, nothing tells which one is right.
        let only = || {
            let mut separators = separators(title);
            separators.next().filter(|_| separators.next().is_none())
        };
        let Some((mut start, separator)) = at_short.or_else(only) else {
            return Title {
                main: title,
                separator: "",
                sub: "",
            };
        };
        let end = start + separator.len();
        if separator.starts_with(['?', '!']) {
            start += 1;
        }
        let part = |range: std::ops::Range<usize>| title.get(range).unwrap_or_default();
        Title {
            main: part(0..start),
            separator: part(start..end),
            sub: part(end..title.len()),
        }
    }

    /// The whole title, with the usual sign between the two parts. If there
    /// are more parts, the one behind this sign may not be the subtitle.
    fn whole(self, title: &'t str) -> Cow<'t, str> {
        let sign = match self.separator {
            _ if separators(self.sub).next().is_some() => return Cow::Borrowed(title),
            " : " => ": ",
            " -- " | " - " | " — " => "—",
            _ => return Cow::Borrowed(title),
        };
        Cow::Owned([self.main, sign, self.sub].concat())
    }
}

/// The length of the start of `text` that is the same as `start` except for
/// upper and lower case.
fn same_start(text: &str, start: &str) -> Option<usize> {
    let mut rest = text.chars();
    for c in start.chars() {
        let other = rest.next()?;
        if other != c && !other.to_lowercase().eq(c.to_lowercase()) {
            return None;
        }
    }
    Some(text.len() - rest.as_str().len())
}

/// Splits the words of a list such as "a,an,the" off the start of a title. At
/// least one word stays.
fn split_noise<'t>(title: &'t str, words: &str) -> Option<(&'t str, &'t str)> {
    let is_noise = |word: &str| {
        let mut words = words.split(',').map(str::trim);
        words.any(|noise| !noise.is_empty() && same_start(word, noise) == Some(word.len()))
    };
    let mut rest = title.trim();
    while let Some((word, behind)) = rest.split_once(' ')
        && is_noise(word)
    {
        rest = behind.trim_start();
    }
    let noise = title.trim().strip_suffix(rest)?.trim_end();
    (!noise.is_empty()).then_some((noise, rest))
}

impl<'a> Walker<'a> {
    #[inline(never)]
    pub(super) fn title(&mut self, index: u32, node: &Node, short: bool) -> Result<()> {
        let text = self.variable(Variable::Title, short);
        let title = self.title_text(index, text)?;
        self.leaf(&self.without_italics(node, &title), &title)
    }

    /// The text that an element shows for the title `text`.
    pub(super) fn title_text(&mut self, index: u32, text: &'a str) -> Result<Cow<'a, str>> {
        // A short form is not touched.
        let title = if text == self.read(Variable::Title) {
            let own_short = self.read(Variable::TitleShort);
            Title::split(text, own_short).whole(text)
        } else {
            Cow::Borrowed(text)
        };
        let extras = self.setup.style.extras(index).iter();
        let mut wanted = extras.filter_map(|(_, extra)| match extra {
            Extra::LeadingNoiseWords(noise) => Some(*noise),
            _ => None,
        });
        let noise = match wanted.next() {
            Some(wanted) => {
                let words = self.locale.leading_noise_words();
                // Each word at the start is compared with the whole list.
                self.charge(text.len().saturating_mul(words.len()) / BYTES_PER_STEP)?;
                split_noise(&title, words).map(|noise| (wanted, noise))
            }
            None => None,
        };
        Ok(match noise {
            Some((NoiseWords::Drop, (_, rest))) => Cow::Owned(rest.to_owned()),
            Some((NoiseWords::Demote, (noise, rest))) => Cow::Owned([rest, ", ", noise].concat()),
            None => title,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_titles() {
        for (title, short, main, sub, whole) in [
            ("A b: C d", "", "A b", "C d", "A b: C d"),
            ("A b : c d", "A b", "A b", "c d", "A b: c d"),
            ("A b -- C", "", "A b", "C", "A b—C"),
            ("A b - C", "a B", "A b", "C", "A b—C"),
            ("A b — C", "", "A b", "C", "A b—C"),
            ("A : b. C", "", "A : b. C", "", "A : b. C"),
            ("U.S. law", "", "U.S. law", "", "U.S. law"),
            ("U.S. law - E. A", "", "U.S. law", "E. A", "U.S. law—E. A"),
            ("Law. A b", "", "Law", "A b", "Law. A b"),
            ("A b? C d", "", "A b?", "C d", "A b? C d"),
            ("A b? C d", "A b?", "A b?", "C d", "A b? C d"),
            ("A b? C d", "A b", "A b?", "C d", "A b? C d"),
            ("A b: C: D", "", "A b: C: D", "", "A b: C: D"),
            ("A b: C: D", "A b: C", "A b: C", "D", "A b: C: D"),
            ("A b: C", "Other", "A b", "C", "A b: C"),
            ("A bc: D", "A b", "A bc", "D", "A bc: D"),
            ("A b", "A b", "A b", "", "A b"),
            ("A b:C", "A b", "A b:C", "", "A b:C"),
            ("Größe: Ü", "GRÖSSE", "Größe", "Ü", "Größe: Ü"),
            (": a", "", ": a", "", ": a"),
            ("", "", "", "", ""),
        ] {
            let split = Title::split(title, short);
            assert_eq!((split.main, split.sub), (main, sub), "{title}");
            assert_eq!(split.whole(title), whole);
        }
    }

    #[test]
    fn splits_off_articles() {
        for (title, expected) in [
            ("The Cat", Some(("The", "Cat"))),
            ("A  the cat", Some(("A  the", "cat"))),
            ("THE CAT", Some(("THE", "CAT"))),
            ("The", None),
            ("A the", Some(("A", "the"))),
            ("Then we", None),
            ("“The Cat” sleeps", None),
            ("", None),
        ] {
            assert_eq!(split_noise(title, "a, the,"), expected, "{title}");
        }
        assert_eq!(split_noise("The Cat", ""), None);
    }
}
