//! Labels within the text of a number, as in "ch. 10 para. 1-6".

use super::{is_dash, is_numeric, is_separate, parts};
use crate::vocab::Term;

/// The abbreviations of labels without their periods.
const ABBREVIATIONS: [(&str, Term); 23] = [
    ("app", Term::Appendix),
    ("art", Term::ArticleLocator),
    ("bk", Term::Book),
    ("ch", Term::Chapter),
    ("col", Term::Column),
    ("fig", Term::Figure),
    ("fol", Term::Folio),
    ("l", Term::Line),
    ("n", Term::Note),
    ("no", Term::Issue),
    ("op", Term::Opus),
    ("p", Term::Page),
    ("pp", Term::Page),
    ("para", Term::Paragraph),
    ("pt", Term::Part),
    ("r", Term::Rule),
    ("sec", Term::Section),
    ("supp", Term::Supplement),
    ("sv", Term::SubVerbo),
    ("tbl", Term::Table),
    ("tit", Term::TitleLocator),
    ("vol", Term::Volume),
    ("vrs", Term::Verse),
];

/// Those that only CSL-M has.
const CSL_M_ABBREVIATIONS: [(&str, Term); 5] = [
    ("rn", Term::Randnummer),
    ("sch", Term::Schedule),
    ("subch", Term::Subchapter),
    ("subpara", Term::Subparagraph),
    ("subsec", Term::Subsection),
];

fn abbreviations(csl_m: bool) -> impl Iterator<Item = (&'static str, Term)> {
    let more = CSL_M_ABBREVIATIONS.iter().filter(move |_| csl_m);
    ABBREVIATIONS.iter().chain(more).copied()
}

/// The label that an abbreviation without its period stands for.
pub fn known(abbreviation: &str, csl_m: bool) -> Option<Term> {
    let mut all = abbreviations(csl_m);
    all.find(|(a, _)| *a == abbreviation).map(|(_, term)| term)
}

/// CSL-M: puts the section of a law in front of the locator in a cite of this
/// law. Returns the label of the section and the text behind it.
pub fn join(section: &str, label: Term, locator: &str) -> (Term, String) {
    let (main, section) = split_first(section, true);
    let main = main.unwrap_or(Term::Section);
    let mut text = section.to_owned();
    let begins_word = locator.starts_with(|c: char| c.is_alphanumeric() || c == '&');
    // Nobody asked for the label "page", so the locator continues the section.
    let has_label = label != Term::Page || (main == Term::Page && begins_word);
    if !locator.is_empty() && has_label {
        let mut all = abbreviations(true);
        let abbreviation = all.find(|(_, term)| *term == label);
        text.push(' ');
        text.push_str(abbreviation.map_or(label.as_str(), |(a, _)| a));
        text.push('.');
    }
    if has_label || begins_word {
        text.push(' ');
    }
    text.push_str(locator);
    (main, text)
}

/// Takes a known label off the start of a text.
pub fn split_first(text: &str, csl_m: bool) -> (Option<Term>, &str) {
    let text = text.trim();
    let split = text.split_once(". ");
    let split = split.and_then(|(label, rest)| Some((known(label, csl_m)?, rest)));
    match split {
        Some((term, rest)) => (Some(term), rest.trim_start()),
        None => (None, text),
    }
}

/// What stands in front of some numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label<'a> {
    /// The label that belongs to the variable or to the start of the text.
    First,
    Known(Term),
    /// An unknown abbreviation, which is shown as it is.
    Other(&'a str),
}

impl Label<'_> {
    /// Puts the label of the variable in the place of `First`.
    pub fn or(self, main: Option<Term>) -> Self {
        match (self, main) {
            (Label::First, Some(term)) => Label::Known(term),
            (label, _) => label,
        }
    }
}

/// Numbers with the same label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section<'a> {
    pub label: Label<'a>,
    /// What separates it from the section before: nothing but space, a comma,
    /// "&", a dash or "and".
    pub gap: &'a str,
    pub text: &'a str,
}

/// Splits a text without its first label in front of all other labels. A
/// label is a word that ends with a period and has space behind it.
pub fn sections<'a>(text: &'a str) -> impl Iterator<Item = Section<'a>> + Clone {
    let mut rest = Some(text);
    let (mut label, mut gap) = (Label::First, "");
    std::iter::from_fn(move || {
        let text = rest?;
        let next = next_label(text);
        let end = next.map_or(text.len(), |(start, _)| start);
        let (numbers, separator) = split_gap(text.get(..end)?);
        let section = Section {
            label,
            gap,
            text: numbers.trim(),
        };
        rest = None;
        if let Some((start, word)) = next {
            // The period stands behind the word.
            rest = text.get(start + word.len() + 1..);
            label = known(word, true).map_or(Label::Other(word), Label::Known);
            gap = separator;
        }
        Some(section)
    })
}

/// Finds the next label behind other text. Returns its start and the word
/// without the period.
fn next_label(text: &str) -> Option<(usize, &str)> {
    let mut start = None;
    let mut before = None;
    for (at, c) in text.char_indices() {
        if c.is_alphabetic() {
            let begins = before.is_some_and(|b: char| b.is_whitespace() || is_separate(b));
            start = start.or_else(|| begins.then_some(at));
        } else {
            let behind = text.get(at + 1..).filter(|_| c == '.');
            let is_label = behind.is_some_and(|behind| behind.starts_with(char::is_whitespace));
            if let Some(start) = start.take().filter(|_| is_label) {
                return Some((start, text.get(start..at)?));
            }
        }
        before = Some(c);
    }
    None
}

/// Takes a separator off the end of a text.
fn split_gap(text: &str) -> (&str, &str) {
    let text = text.trim_end();
    if let Some(front) = text.strip_suffix(" and") {
        return (front, "and");
    }
    let end = if text.ends_with(is_dash) {
        text.trim_end_matches(is_dash).len()
    } else {
        text.trim_end_matches([',', '&']).len()
    };
    text.split_at_checked(end).unwrap_or((text, ""))
}

/// Whether a text consists of nothing but numbers, separators and labels
/// between them.
pub fn is_labeled_numeric(text: &str, and: &str) -> bool {
    sections(text).all(|section| is_numeric(section.text, and))
}

/// Whether a series of sections with the same label has more than one number.
pub fn is_plural<'a>(sections: impl Iterator<Item = Section<'a>>, and: &str) -> bool {
    let mut count = 0;
    for section in sections {
        count += parts(section.text, and).take(2).count();
        if count > 1 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_off_the_first_label() {
        for (text, expected) in [
            ("ch. 5", (Some(Term::Chapter), "5")),
            (" pp.  5-7 ", (Some(Term::Page), "5-7")),
            ("ch.5", (None, "ch.5")),
            ("pos. 5", (None, "pos. 5")),
            ("ch 5", (None, "ch 5")),
            ("5 n. 3", (None, "5 n. 3")),
        ] {
            assert_eq!(split_first(text, true), expected, "{text}");
        }
        assert_eq!(split_first("rn. 5", false), (None, "rn. 5"));
        assert_eq!(split_first("rn. 5", true), (Some(Term::Randnummer), "5"));
    }

    #[test]
    fn joins_a_section_with_a_locator() {
        for (section, label, locator, expected) in [
            ("12", Term::Page, "", (Term::Section, "12")),
            ("sec. 12", Term::Page, "7", (Term::Section, "12 7")),
            ("sec. 12", Term::Page, "(4)", (Term::Section, "12(4)")),
            ("art. 2", Term::Page, ", 3", (Term::ArticleLocator, "2, 3")),
            ("12", Term::Paragraph, "6", (Term::Section, "12 para. 6")),
            ("12", Term::Canon, "6", (Term::Section, "12 canon. 6")),
            ("p. 5", Term::Page, "7", (Term::Page, "5 p. 7")),
            ("p. 5", Term::Page, ", sec. 7", (Term::Page, "5, sec. 7")),
        ] {
            let (main, text) = join(section, label, locator);
            assert_eq!((main, text.as_str()), expected);
        }
    }

    #[test]
    fn splits_at_labels() {
        let show = |text| {
            let sections = sections(text).map(|section| {
                let label = match section.label {
                    Label::First => "",
                    Label::Known(term) => term.as_str(),
                    Label::Other(word) => word,
                };
                format!("{}{label}[{}]", section.gap, section.text)
            });
            sections.collect::<String>()
        };
        for (text, expected) in [
            ("5", "[5]"),
            ("10 para. 1-6", "[10]paragraph[1-6]"),
            ("5, n. 3, 4", "[5],note[3, 4]"),
            ("10-p. 12 & pos. 3", "[10]-page[12]&pos[3]"),
            ("5 and vol. x", "[5]andvolume[x]"),
            ("5 vols.", "[5 vols.]"),
            ("3(a) n.5", "[3(a) n.5]"),
            ("5 n. n. ", "[5]note[]note[]"),
            ("", "[]"),
        ] {
            assert_eq!(show(text), expected, "{text}");
        }
    }

    #[test]
    fn knows_numbers_with_labels() {
        for text in ["5", "10 para. 1-6", "10, pos. 5", "ii n. 3 & 4"] {
            assert!(is_labeled_numeric(text, ""), "{text}");
        }
        for text in ["", "3(a) para. 2", "10 title 5", "pos. 5", "5 n. n. 3"] {
            assert!(!is_labeled_numeric(text, ""), "{text}");
        }
        assert!(is_plural(sections("2-3"), ""));
        assert!(!is_plural(sections("2 n. 4").take(1), ""));
    }
}
