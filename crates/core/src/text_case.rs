//! Changes the case of text in the output buffer.

use std::cell::LazyCell;
use std::ops::Range;

use crate::format::{FontVariant, TextCase};
use crate::output::{Buffer, Look, MarkKind, Place};
use crate::sorting::sort_by;

/// What the language of a reference means for the case of letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaseRules<'a> {
    /// Title case only exists in English.
    pub english: bool,
    /// Turkish and Azerbaijani have an i with and one without a dot.
    pub turkic: bool,
    /// CSL-M: replaces the words that stay in lower case in titles.
    pub skip_words: Option<&'a SkipWords>,
}

/// CSL-M: words and phrases that stay in lower case in titles, chosen by a
/// style.
#[derive(Debug, PartialEq, Eq)]
pub struct SkipWords(Vec<String>);

impl SkipWords {
    /// Reads a list that is separated by commas. A phrase is recognized by its
    /// first two words.
    pub fn new(list: &str) -> Self {
        let entry = |entry: &str| {
            let words = entry.split(is_separator).filter(|word| !word.is_empty());
            let words: Vec<_> = words.take(2).collect();
            words.join(" ").to_lowercase()
        };
        let mut entries: Vec<_> = list.split(',').map(entry).collect();
        sort_by(&mut entries, String::cmp);
        entries.dedup();
        SkipWords(entries)
    }

    fn has(&self, words: [&str; 3]) -> bool {
        let wanted = || words.iter().flat_map(|word| word.bytes());
        let compare = |entry: &String| entry.bytes().cmp(wanted());
        self.0.binary_search_by(compare).is_ok()
    }

    fn contains(&self, word: &str, behind: &str, next: Option<&str>) -> bool {
        self.has([word, "", ""])
            || (behind.starts_with('.') && self.has([word, ".", ""]))
            || next.is_some_and(|next| self.has([word, " ", next]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Upper,
    Lower,
}

/// Parts of the text and what happens to them, sorted and without overlap.
pub type Changes = Vec<(Range<usize>, Change)>;

/// The words that stay in lower case in titles, from `stop-words.json` of the
/// CSL schema (MIT licence), and "about", which the test suite expects. Sorted.
#[rustfmt::skip]
const STOP_WORDS: [&str; 98] = [
    "a", "about", "across", "afore", "after", "against", "along", "alongside", "amid", "amidst", "among",
    "amongst", "an", "and", "anenst", "apropos", "apud", "around", "as", "aside", "astride", "at",
    "athwart", "atop", "barring", "before", "behind", "below", "beneath", "beside", "besides",
    "between", "beyond", "but", "by", "c", "ca", "circa", "de", "despite", "down", "during", "et",
    "except", "for", "forenenst", "from", "given", "in", "inside", "into", "lest", "like",
    "modulo", "near", "next", "nor", "notwithstanding", "of", "off", "on", "onto", "or", "out",
    "over", "per", "plus", "pro", "qua", "sans", "since", "so", "than", "the", "through",
    "throughout", "thru", "thruout", "till", "to", "toward", "towards", "under", "underneath",
    "until", "unto", "up", "upon", "v.", "van", "versus", "via", "von", "vs.", "with", "within",
    "without", "yet",
];

/// First words of the phrases in the same file, with the word that follows.
/// Sorted.
const STOP_PHRASES: [(&str, &str); 18] = [
    ("according", "to"),
    ("ahead", "of"),
    ("apart", "from"),
    ("back", "to"),
    ("because", "of"),
    ("close", "to"),
    ("due", "to"),
    ("far", "from"),
    ("instead", "of"),
    ("outside", "of"),
    ("prior", "to"),
    ("pursuant", "to"),
    ("rather", "than"),
    ("regardless", "of"),
    ("such", "as"),
    ("that", "of"),
    ("vis", "à"),
    ("where", "as"),
];

/// "notwithstanding" is the longest one.
const LONGEST_STOP_WORD: usize = 15;

fn is_separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, '-' | '–' | '—' | '/' | ':')
}

/// The words of a text without the punctuation around them.
fn words(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    text.split(is_separator).filter_map(move |part| {
        let word = part.trim_matches(|c: char| !c.is_alphanumeric());
        let start = word.as_ptr() as usize - text.as_ptr() as usize;
        (!word.is_empty()).then(|| start..start + word.len())
    })
}

/// The parts of an abbreviation such as "n.d.", or the word itself.
fn initials(text: &str, word: Range<usize>) -> impl Iterator<Item = Range<usize>> + '_ {
    let content = text.get(word.clone()).unwrap_or_default();
    let mut start = word.start;
    content.split('.').map(move |part| {
        let range = start..start + part.len();
        start = range.end + 1;
        range
    })
}

fn is_lower(word: &str) -> bool {
    !word.chars().any(char::is_uppercase)
}

/// Signs in front of words that are code or a name, as in "$x$", "\\alpha",
/// "&amp;", "{this}" and "#metoo".
const SIGNS: [char; 8] = ['&', '@', '#', '$', '\\', '^', '=', '{'];

/// The range of the first letter of a word that can be capitalized. Words that
/// contain a capital, such as "iPhone", have the case that they need. In
/// "l'Europe" and "o.O.", the capital belongs to another word.
fn first_letter(text: &str, word: &Range<usize>) -> Option<Range<usize>> {
    let content = text.get(word.clone())?;
    let start = content.split(['.', '\'', '’']).next()?;
    let first = content.chars().next()?;
    let is_code = text.get(..word.start)?.ends_with(SIGNS);
    // A single Greek letter is a symbol, as in "β-carotene".
    let is_symbol = content.len() == first.len_utf8() && matches!(first, '\u{370}'..='\u{3ff}');
    let changes = first.is_lowercase() && is_lower(start) && !is_code && !is_symbol;
    changes.then(|| word.start..word.start + first.len_utf8())
}

fn capitalize(text: &str, words: impl Iterator<Item = Range<usize>>, changes: &mut Changes) {
    let letters = words.filter_map(|word| first_letter(text, &word));
    changes.extend(letters.map(|letter| (letter, Change::Upper)));
}

/// The text has more than one word, and all of them are in capitals. A single
/// one is more likely an abbreviation.
fn is_all_capitals(text: &str) -> bool {
    let with_letters = |word: &Range<usize>| {
        let word = text.get(word.clone()).unwrap_or_default();
        word.chars().filter(|c| c.is_alphabetic()).count() > 1
    };
    !text.chars().any(char::is_lowercase) && words(text).filter(with_letters).nth(1).is_some()
}

fn is_stop_word(word: &str, behind: &str, next: Option<&str>) -> bool {
    // All words in the lists are short and in ASCII.
    let mut lower = [0; LONGEST_STOP_WORD];
    let Some(lower) = lower.get_mut(..word.len()) else {
        return false;
    };
    lower.copy_from_slice(word.as_bytes());
    lower.make_ascii_lowercase();
    let word = str::from_utf8(lower).unwrap_or_default();
    let is_listed = |word: &str| STOP_WORDS.binary_search(&word).is_ok();
    if is_listed(word) {
        return true;
    }
    match word {
        "v" | "vs" => behind.starts_with('.'),
        _ => match STOP_PHRASES.binary_search_by_key(&word, |(first, _)| first) {
            Ok(i) => STOP_PHRASES.get(i).map(|(_, second)| *second) == next,
            Err(_) => false,
        },
    }
}

/// Where the last quotation in single marks ends. Marks that the language of
/// the document does not use are still part of the text.
fn end_of_quotes(text: &str) -> usize {
    let ends_word = |at: &usize| {
        let behind = text.get(at + '’'.len_utf8()..).unwrap_or_default();
        !behind.starts_with(char::is_alphanumeric)
    };
    let mut marks = text.rmatch_indices('’').map(|(at, _)| at);
    marks.find(ends_word).unwrap_or(0)
}

fn title(text: &str, skip_words: Option<&SkipWords>, changes: &mut Changes) {
    let end_of_quotes = LazyCell::new(|| end_of_quotes(text));
    let mut words = words(text).peekable();
    let mut end_of_last = None;
    let mut last = "";
    while let Some(word) = words.next() {
        let content = text.get(word.clone()).unwrap_or_default();
        let behind = text.get(word.end..).unwrap_or_default();
        let gap = text.get(end_of_last.unwrap_or(0)..word.start);
        let gap = gap.unwrap_or_default();
        let begins = end_of_last.is_none() || gap.contains([':', '?', '!']);
        let first = content.chars().next().map_or(0, char::len_utf8);
        end_of_last = Some(word.end);

        let next = words.peek().and_then(|next| text.get(next.clone()));
        let starts_compound = behind.starts_with('-') && !gap.ends_with('-');
        let is_listed = || match skip_words {
            Some(own) => own.contains(&content.to_lowercase(), behind, next),
            None => is_stop_word(content, behind, next),
        };
        let is_stop_word = !begins && next.is_some() && !starts_compound && is_listed();
        let is_capitalized = text
            .get(word.start + first..word.end)
            .is_some_and(|rest| !rest.is_empty() && is_lower(rest));
        if is_stop_word {
            // A capital behind a period starts a sentence, and a single one, as
            // in "Vitamin A", is more than an article. "Ca" is calcium, while
            // "circa" would have a small letter.
            if is_capitalized && !gap.contains('.') && content != "Ca" {
                changes.push((word, Change::Lower));
            }
        } else if gap.ends_with(['\'', '’']) || (gap.ends_with('‘') && word.start > *end_of_quotes)
        {
            // The start of a word is missing, as in "rock ’n roll".
        } else if !(is_letter(content) && !begins && !starts_compound)
            && !(content == "al" && last == "et")
        {
            changes.extend(first_letter(text, &word).map(|letter| (letter, Change::Upper)));
        }
        last = content;
    }
}

/// Whether a word is a single letter, as in "a 5 m wave", or begins with one,
/// as in "e.g." and "d'Avignon".
fn is_letter(word: &str) -> bool {
    let mut chars = word.chars().skip(1);
    matches!(chars.next(), None | Some('.' | '\'' | '’'))
}

fn sentence(text: &str, changes: &mut Changes) {
    let Some(first) = words(text).next() else {
        return;
    };
    let content = text.get(first.clone()).unwrap_or_default();
    let mut kept = first.end;
    if is_all_capitals(text) {
        kept = first.start + content.chars().next().map_or(0, char::len_utf8);
    }
    changes.extend(first_letter(text, &first).map(|letter| (letter, Change::Upper)));
    changes.push((kept..text.len(), Change::Lower));
}

impl Buffer {
    /// Changes the case of everything behind `from`.
    pub fn change_case(&mut self, from: Place, case: TextCase, rules: CaseRules) {
        let text = self.text.get(from.text..).unwrap_or_default();
        // The memory is used again for the next text.
        let mut changes = std::mem::take(&mut self.changes);
        changes.clear();
        match case {
            TextCase::Normal => {}
            TextCase::Lowercase => changes.push((0..text.len(), Change::Lower)),
            TextCase::Uppercase => changes.push((0..text.len(), Change::Upper)),
            TextCase::CapitalizeFirst => capitalize(text, words(text).take(1), &mut changes),
            TextCase::CapitalizeAll => {
                capitalize(
                    text,
                    words(text).flat_map(|w| initials(text, w)),
                    &mut changes,
                );
            }
            TextCase::Title if rules.english => title(text, rules.skip_words, &mut changes),
            TextCase::Title => {}
            TextCase::Sentence => sentence(text, &mut changes),
        }
        if !changes.is_empty() {
            self.leave_out_kept(from, &mut changes);
            self.apply(from, &changes, rules);
        }
        self.changes = changes;
    }

    /// Removes the parts whose case must stay as it is and makes all positions
    /// count from the start of the text.
    fn leave_out_kept(&self, from: Place, changes: &mut Changes) {
        let marks = self.marks.get(from.marks..).unwrap_or_default();
        let mut kept: Vec<Range<usize>> = Vec::new();
        // For every open mark whether it keeps the case.
        let mut open = Vec::new();
        let mut depth = 0;
        for mark in marks {
            let at = mark.at as usize;
            match mark.kind {
                MarkKind::Seam { .. } => {}
                MarkKind::Close | MarkKind::CloseMarkup | MarkKind::CloseQuote => {
                    if open.pop() == Some(true) {
                        depth -= 1;
                        if let (0, Some(last)) = (depth, kept.last_mut()) {
                            last.end = at;
                        }
                    }
                }
                kind => {
                    let keeps = matches!(
                        kind,
                        MarkKind::KeepCase
                            | MarkKind::Plain
                            | MarkKind::Address(Some(_))
                            | MarkKind::Toggle(
                                Look::Align(_) | Look::Variant(FontVariant::SmallCaps)
                            )
                    );
                    open.push(keeps);
                    if keeps {
                        if depth == 0 {
                            kept.push(at..self.text.len());
                        }
                        depth += 1;
                    }
                }
            }
        }
        if kept.is_empty() {
            for (range, _) in changes {
                *range = from.text + range.start..from.text + range.end;
            }
            return;
        }
        let mut left = Changes::with_capacity(changes.len() + kept.len());
        let mut kept = kept.into_iter().peekable();
        for (range, change) in changes.drain(..) {
            let (mut start, end) = (from.text + range.start, from.text + range.end);
            while let Some(k) = kept.peek().filter(|k| k.start < end).cloned() {
                if start < k.start {
                    left.push((start..k.start, change));
                }
                start = start.max(k.end);
                if k.end > end {
                    break;
                }
                kept.next();
            }
            if start < end {
                left.push((start..end, change));
            }
        }
        *changes = left;
    }

    fn apply(&mut self, from: Place, changes: &Changes, rules: CaseRules) {
        let is_ascii = |(range, _): &(Range<usize>, Change)| {
            let part = self.text.get(range.clone()).unwrap_or_default();
            part.is_ascii() && !(rules.turkic && part.contains(['i', 'I']))
        };
        if changes.iter().all(is_ascii) {
            for (range, change) in changes {
                match (self.text.get_mut(range.clone()), change) {
                    (Some(part), Change::Upper) => part.make_ascii_uppercase(),
                    (Some(part), Change::Lower) => part.make_ascii_lowercase(),
                    (None, _) => {}
                }
            }
            return;
        }
        let old = self.text.split_off(from.text);
        let mut start = 0;
        let mut marks = self.marks.iter_mut().skip(from.marks).peekable();
        // Copies text and moves the marks in it. The case of a part between
        // two marks is changed as a whole, because it can depend on what
        // stands around a letter.
        let mut copy = |end: usize, change: Option<Change>| loop {
            let mark = marks.next_if(|m| m.at as usize - from.text <= end);
            let to = mark.as_ref().map_or(end, |m| m.at as usize - from.text);
            let part = old.get(start..to).unwrap_or_default();
            start = to;
            match change {
                None => self.text.push_str(part),
                Some(change) => push_changed(&mut self.text, part, change, rules.turkic),
            }
            match mark {
                Some(mark) => mark.at = self.text.len() as u32,
                None => break,
            }
        };
        for (range, change) in changes {
            copy(range.start - from.text, None);
            copy(range.end - from.text, Some(*change));
        }
        copy(old.len(), None);
    }
}

fn push_changed(out: &mut String, part: &str, change: Change, turkic: bool) {
    let special = |c: char| match (c, change) {
        ('i', Change::Upper) => Some('İ'),
        ('I', Change::Lower) => Some('ı'),
        ('İ', Change::Lower) => Some('i'),
        _ => None,
    };
    let convert = |part: &str| match change {
        Change::Upper => part.to_uppercase(),
        Change::Lower => part.to_lowercase(),
    };
    if !turkic {
        out.push_str(&convert(part));
        return;
    }
    let mut rest = part;
    while let Some((at, c)) = rest
        .char_indices()
        .find_map(|(at, c)| special(c).map(|s| (at, s)))
    {
        out.push_str(&convert(rest.get(..at).unwrap_or_default()));
        out.push(c);
        let mut behind = rest.get(at..).unwrap_or_default().chars();
        behind.next();
        rest = behind.as_str();
    }
    out.push_str(&convert(rest));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::rich::Quotes;

    const ENGLISH: CaseRules = CaseRules {
        english: true,
        turkic: false,
        skip_words: None,
    };

    /// Changes the case and shows marks as `|`.
    fn change(text: &str, case: TextCase, rules: CaseRules) -> String {
        let quotes = Quotes {
            outer: ["“", "”"].map(str::to_owned),
            inner: ["‘", "’"].map(str::to_owned),
        };
        let mut buffer = Buffer::default();
        buffer.content("é ");
        let from = buffer.place();
        buffer.rich(text, &quotes);
        buffer.change_case(from, case, rules);
        let mut shown = String::new();
        let mut start = from.text;
        for mark in buffer.marks.iter().skip(from.marks + 1) {
            shown.push_str(&buffer.text[start..mark.at as usize]);
            shown.push('|');
            start = mark.at as usize;
        }
        shown + &buffer.text[start..]
    }

    #[test]
    fn word_lists_are_sorted() {
        assert!(STOP_WORDS.is_sorted());
        assert!(STOP_PHRASES.is_sorted());
    }

    #[test]
    fn styles_can_choose_the_small_words() {
        for (list, text, expected) in [
            ("", "a cat of the house", "A Cat Of The House"),
            (
                "Of, foo bar",
                "the cat of foo bar and foo",
                "The Cat of foo Bar And Foo",
            ),
            ("v.", "a v. b and v c", "A v. b And v c"),
        ] {
            let words = SkipWords::new(list);
            let rules = CaseRules {
                skip_words: Some(&words),
                ..ENGLISH
            };
            assert_eq!(change(text, TextCase::Title, rules), expected, "{list}");
        }
    }

    #[test]
    fn writes_titles() {
        for (text, title) in [
            ("the cat: a tale of an ox", "The Cat: A Tale of an Ox"),
            (
                "all for one. For all. what for",
                "All for One. For All. What For",
            ),
            (
                "employee pro-environmental up-to-date",
                "Employee Pro-Environmental Up-to-Date",
            ),
            (
                "a cat/mouse game—with 3d iPads",
                "A Cat/Mouse Game—with 3d iPads",
            ),
            ("saline of β-carotine", "Saline of β-Carotine"),
            ("cats And the Vitamin A", "Cats and the Vitamin A"),
            ("deaths due to élan? the end", "Deaths due to Élan? The End"),
            ("roe v. wade vs. them", "Roe v. Wade vs. Them"),
            ("UK", "UK"),
            ("THE CAT IN A HAT", "THE CAT IN A HAT"),
            (
                "Oxides of Ca in the ca 1850 map",
                "Oxides of Ca in the ca 1850 Map",
            ),
            ("john d'Doe", "John d’Doe"),
            ("07-x test", "07-x Test"),
            (
                "a 5 m wave, e.g. $x$ by Doe et al. for #metoo &amp; o'clock x",
                "A 5 m Wave, e.g. $x$ by Doe et al. for #metoo &amp; o’clock x",
            ),
            ("x-ray of l'eau: i am", "X-Ray of l’eau: I Am"),
            (
                "the ’twas 'cause of \"rock 'n roll\"",
                "The ’twas ’cause of |Rock ’n Roll|",
            ),
            ("a \"new career\"", "A |New Career|"),
            ("rock ‘n roll, ‘twas good", "Rock ‘n Roll, ‘twas Good"),
            ("the <span class=\"nocase\">x of</span> y", "The |x of| y"),
            (
                "my <sup>super script</sup> title",
                "My |super script| Title",
            ),
        ] {
            assert_eq!(change(text, TextCase::Title, ENGLISH), title);
        }
        let other = change("the cat", TextCase::Title, CaseRules::default());
        assert_eq!(other, "the cat");
    }

    #[test]
    fn capitalizes() {
        for (text, first, all) in [
            ("the cat's paw", "The cat’s paw", "The Cat’s Paw"),
            ("iPhone x-ray", "iPhone x-ray", "iPhone X-Ray"),
            ("(<i>é</i>a b)", "(|É|a b)", "(|É|a B)"),
            (
                "l'Europe d'Avignon",
                "L’Europe d’Avignon",
                "L’Europe D’Avignon",
            ),
            ("o.O. e.g. eBay.é", "O.O. e.g. eBay.é", "O.O. E.G. eBay.É"),
            ("<span class=\"nocase\">a</span> b", "|a| b", "|a| B"),
        ] {
            assert_eq!(change(text, TextCase::CapitalizeFirst, ENGLISH), first);
            assert_eq!(change(text, TextCase::CapitalizeAll, ENGLISH), all);
        }
    }

    #[test]
    fn changes_all_letters() {
        let text = "Straße <span class=\"nocase\">Xy</span> <b>ΟΔΟΣ</b> it";
        assert_eq!(
            change(text, TextCase::Uppercase, ENGLISH),
            "STRASSE |Xy| |ΟΔΟΣ| IT"
        );
        assert_eq!(
            change(text, TextCase::Lowercase, ENGLISH),
            "straße |Xy| |οδος| it"
        );
    }

    #[test]
    fn writes_sentences() {
        for (text, expected) in [
            ("the Cat In Rome", "The cat in rome"),
            ("THE CAT IN ROME", "The cat in rome"),
            ("THE <b>Cat</b> in Rome", "THE |cat| in rome"),
            ("PhD thesis", "PhD thesis"),
            ("iPhone Apps", "iPhone apps"),
            ("DNA", "DNA"),
            ("β-Carotene", "β-carotene"),
            ("{the} Thing", "{the} thing"),
            ("", ""),
        ] {
            assert_eq!(change(text, TextCase::Sentence, ENGLISH), expected);
        }
    }

    #[test]
    fn knows_the_turkish_i() {
        let turkish = CaseRules {
            skip_words: None,
            english: false,
            turkic: true,
        };
        assert_eq!(change("ic ıd", TextCase::Uppercase, turkish), "İC ID");
        assert_eq!(change("IC İD", TextCase::Lowercase, turkish), "ıc id");
    }
}
