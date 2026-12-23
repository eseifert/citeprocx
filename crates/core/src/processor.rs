//! The interface for rendering citations and bibliographies.

use crate::error::{Error, Limits, Result};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::output::write::{OutputFormat, write};
use crate::output::{Buffer, Place, join};
use crate::reference::Reference;
use crate::render::{Item, Memory, Setup, render};
use crate::style::{Layout, Section, Style};
use crate::vocab::Term;

/// A reference in a citation.
#[derive(Clone, Copy, Debug)]
pub struct Cite<'a> {
    pub reference: &'a Reference,
    /// The place in the source, for example a page. It may start with an
    /// abbreviated label, as in "vol. 3".
    pub locator: &'a str,
    /// The kind of locator, for example `chapter`. Pages if it is empty.
    pub label: &'a str,
    /// Text around the cite. It may contain the same markup as a title.
    pub prefix: &'a str,
    pub suffix: &'a str,
    /// The number of the reference in the bibliography, starting with one.
    pub number: Option<u32>,
}

impl<'a> Cite<'a> {
    pub fn new(reference: &'a Reference) -> Self {
        Cite {
            reference,
            locator: "",
            label: "",
            prefix: "",
            suffix: "",
            number: None,
        }
    }
}

/// Renders citations and bibliography entries, each one for itself.
#[derive(Debug)]
pub struct Processor<'a> {
    setup: Setup<'a>,
    format: OutputFormat,
    memory: Memory,
    buffer: Buffer,
    joined: Buffer,
}

impl<'a> Processor<'a> {
    /// `lang` overrides the language of the style. `locales` holds the files
    /// that [`Style::locales`] asks for, in any order.
    pub fn new(
        style: &'a Style,
        lang: Option<&str>,
        locales: &[&Locale],
        format: OutputFormat,
        limits: Limits,
    ) -> Self {
        let lang = lang
            .and_then(Lang::parse)
            .or_else(|| style.default_locale.clone())
            .unwrap_or_default();
        let locale = Locale::merge(&lang, &style.locales, locales);
        Processor {
            setup: Setup::new(style, locale, limits),
            format,
            memory: Memory::default(),
            buffer: Buffer::default(),
            joined: Buffer::default(),
        }
    }

    /// Renders one citation. The result is empty if the style has nothing to
    /// show for any of the references.
    pub fn citation(&mut self, cites: &[Cite]) -> Result<String> {
        let style = self.setup.style;
        let Some(layout) = style.citation.layouts.last() else {
            return Ok(String::new());
        };
        self.start(layout);
        let first = self.buffer.place();
        let mut before: Option<&Cite> = None;
        for cite in cites {
            let start = self.buffer.place();
            if let Some(before) = before {
                let delimiter = style.strings.get(layout.delimiter);
                self.buffer
                    .affix(delimiter_between(before, cite, delimiter));
            }
            let content = self.buffer.place();
            self.affix(cite.prefix)?;
            if needs_space_behind(cite.prefix) {
                self.buffer.affix(" ");
            }
            let prefix = cite.prefix.trim_end();
            let starts_sentence = if prefix.is_empty() {
                before.is_none()
            } else {
                // A single word is more likely an abbreviation such as "cf.".
                prefix.ends_with(['.', '!', '?']) && prefix.contains(' ')
            };
            self.item(cite, layout, false, starts_sentence && style.uses_notes())?;
            if needs_space_before(cite.suffix) {
                self.buffer.affix(" ");
            }
            self.affix(cite.suffix)?;
            if self.buffer.has_text_since(content) {
                before = Some(cite);
            } else {
                self.buffer.cut(start);
            }
        }
        if !self.buffer.has_text_since(first) {
            return Ok(String::new());
        }
        Ok(self.finish(layout, true))
    }

    /// Renders one entry of the bibliography. The result is empty if the style
    /// has no bibliography or nothing to show for the reference.
    pub fn bibliography_entry(
        &mut self,
        reference: &Reference,
        number: Option<u32>,
    ) -> Result<String> {
        let section = self.setup.style.bibliography.as_ref();
        let Some(layout) = section.and_then(|Section { layouts, .. }| layouts.last()) else {
            return Ok(String::new());
        };
        let start = self.start(layout);
        let first = self.buffer.place();
        let cite = Cite {
            number,
            ..Cite::new(reference)
        };
        let first_field_end = self.item(&cite, layout, true, false)?;
        if !self.buffer.has_text_since(first) {
            return Ok(String::new());
        }
        let options = &self.setup.style.bibliography_options;
        let is_aligned = options.second_field_align.is_some();
        if is_aligned {
            self.buffer.align_second_field(start, first_field_end);
        }
        Ok(self.finish(layout, is_aligned))
    }

    /// Returns the place behind the format and in front of the prefix.
    fn start(&mut self, layout: &Layout) -> Place {
        self.buffer.clear();
        self.buffer.open(&layout.format, "");
        let start = self.buffer.place();
        let prefix = self.setup.style.strings.get(layout.prefix);
        self.buffer.affix(prefix);
        start
    }

    /// `trim` removes spaces at the end.
    fn finish(&mut self, layout: &Layout, trim: bool) -> String {
        let suffix = self.setup.style.strings.get(layout.suffix);
        self.buffer.layout_suffix(suffix);
        if trim {
            self.buffer.trim_end();
        }
        self.buffer.close(&layout.format, "");
        let in_quote = self.setup.locale.punctuation_in_quote();
        join(&self.buffer, &mut self.joined, in_quote);
        let mut out = String::with_capacity(self.joined.text.len() * 2);
        write(&self.joined, &self.setup.quotes, self.format, &mut out);
        out
    }

    fn item(
        &mut self,
        cite: &Cite,
        layout: &Layout,
        in_bibliography: bool,
        capitalize: bool,
    ) -> Result<Place> {
        let (label, locator) = split_locator(cite.locator.trim());
        let label = label.or_else(|| Term::locator(cite.label.trim()));
        let number = cite.number.map(|n| n.to_string()).unwrap_or_default();
        let item = Item {
            locator,
            label: label.unwrap_or(Term::Page),
            citation_number: &number,
            in_bibliography,
            capitalize,
            ..Item::new(cite.reference)
        };
        let nodes = layout.nodes.clone();
        render(
            &self.setup,
            &item,
            nodes,
            &mut self.memory,
            &mut self.buffer,
        )
    }

    /// Adds the prefix or suffix of a cite, which come from the user.
    fn affix(&mut self, text: &str) -> Result<()> {
        let most = self.setup.limits.output_bytes;
        if self.buffer.text.len().saturating_add(text.len()) > most {
            return Err(Error::rendering(format!(
                "more than {most} bytes of output"
            )));
        }
        self.buffer.rich(text, &self.setup.quotes);
        Ok(())
    }
}

/// Users continue a sentence with affixes such as ", and ". Then the delimiter
/// of the style would be one too many.
fn delimiter_between<'a>(before: &Cite, cite: &Cite, delimiter: &'a str) -> &'a str {
    if cite.prefix.starts_with([',', ';', ':', '.', '!', '?']) {
        ""
    } else if before.suffix.ends_with([',', ';']) {
        " "
    } else {
        delimiter
    }
}

fn needs_space_behind(prefix: &str) -> bool {
    let last = prefix.chars().next_back();
    last.is_some_and(|c| c.is_alphanumeric() || ".,:;!?)]>”’\"'".contains(c))
}

fn needs_space_before(suffix: &str) -> bool {
    let first = suffix.chars().next();
    first.is_some_and(|c| c.is_alphanumeric() || "([<“‘\"".contains(c))
}

/// Takes the label off a locator such as "vol. 3".
fn split_locator(locator: &str) -> (Option<Term>, &str) {
    let Some((label, rest)) = locator.split_once(". ") else {
        return (None, locator);
    };
    let term = match label {
        "app" => Term::Appendix,
        "art" => Term::ArticleLocator,
        "bk" => Term::Book,
        "ch" => Term::Chapter,
        "col" => Term::Column,
        "fig" => Term::Figure,
        "fol" => Term::Folio,
        "l" => Term::Line,
        "n" => Term::Note,
        "no" => Term::Issue,
        "op" => Term::Opus,
        "p" | "pp" => Term::Page,
        "para" => Term::Paragraph,
        "pt" => Term::Part,
        "r" => Term::Rule,
        "sec" => Term::Section,
        "supp" => Term::Supplement,
        "sv" => Term::SubVerbo,
        "tbl" => Term::Table,
        "tit" => Term::TitleLocator,
        "vol" => Term::Volume,
        "vrs" => Term::Verse,
        _ => return (None, locator),
    };
    (Some(term), rest.trim_start())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::StyleFile;

    const NAMESPACE: &str = "xmlns='http://purl.org/net/xbiblio/csl'";

    /// Renders one citation. The function changes the cites before.
    fn citation(class: &str, layout: &str, change: impl Fn(&mut [Cite])) -> String {
        let bibliography = "<bibliography><layout><text variable='title'/></layout></bibliography>";
        render(class, layout, bibliography, change).0
    }

    /// Renders the second reference as an entry of the bibliography.
    fn entry(options: &str, layout: &str) -> String {
        let bibliography = format!("<bibliography {options}>{layout}</bibliography>");
        let citation = "<layout><text variable='title'/></layout>";
        render("note", citation, &bibliography, |_| ()).1
    }

    fn render(
        class: &str,
        layout: &str,
        bibliography: &str,
        change: impl Fn(&mut [Cite]),
    ) -> (String, String) {
        let limits = Limits::default();
        let style = format!(
            "<style {NAMESPACE} class='{class}' version='1.0'><info><title>T</title><id>i</id></info>\
             <locale><style-options punctuation-in-quote='true'/></locale>\
             <citation>{layout}</citation>{bibliography}</style>"
        );
        let locale = format!(
            "<locale {NAMESPACE} xml:lang='en-US'><terms><term name='ibid'>ibid.</term>\
             <term name='open-quote'>“</term><term name='close-quote'>”</term>\
             <term name='volume' form='short'>vol.</term></terms></locale>"
        );
        let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
            panic!("bad style");
        };
        let locale = Locale::parse(locale.as_bytes(), &limits).unwrap();
        let json = br#"[{"id": "1", "title": "A & B"}, {"id": "2", "title": "C"}, {"id": "3"}]"#;
        let references = Reference::parse_all(json, &limits).unwrap();
        let mut cites: Vec<Cite> = references.iter().map(Cite::new).collect();
        change(&mut cites);
        let format = OutputFormat::Html;
        let mut processor = Processor::new(&style, None, &[&locale], format, limits);
        let entry = processor.bibliography_entry(&references[1], Some(2));
        (processor.citation(&cites).unwrap(), entry.unwrap())
    }

    const TITLE: &str =
        "<layout prefix='(' suffix=')' delimiter='; '><text variable='title'/></layout>";

    #[test]
    fn joins_cites() {
        assert_eq!(citation("in-text", TITLE, |_| ()), "(A &#38; B; C)");
        let quoted = TITLE.replace("/></layout>", " quotes='true'/></layout>");
        let quoted = quoted.replace("suffix=')'", "suffix='.'");
        assert_eq!(citation("in-text", &quoted, |_| ()), "(“A &#38; B”; “C.”");
        let nothing = "<layout prefix='('><text variable='scale'/></layout>";
        assert_eq!(citation("in-text", nothing, |_| ()), "");
    }

    #[test]
    fn aligns_the_second_field() {
        let number = "<text variable='citation-number' suffix='. '/>";
        let title = "<text variable='title'/>";
        let left = "<div class=\"csl-left-margin\">";
        let right = "<div class=\"csl-right-inline\">";
        let aligned = format!("{left}2. </div>{right}C.</div>");
        let choose = format!("<choose><if type='book' match='none'>{number}{title}</if></choose>");
        for (content, expected) in [
            (format!("{number}{title}"), aligned.clone()),
            (choose, aligned),
            (
                format!("<group>{number}{title}</group>"),
                format!("{left}2. C</div>."),
            ),
            (
                format!("<text variable='volume'/>{number}{title}"),
                format!("{right}2. C.</div>"),
            ),
            (
                format!("{number}<text variable='title' display='right-inline'/>"),
                format!("2. {right}C.</div>"),
            ),
            (
                format!("{number}<text variable='title' display='block'/>"),
                "2. <div class=\"csl-block\">C</div>.".to_owned(),
            ),
        ] {
            let layout = format!("<layout suffix='. '>{content}</layout>");
            assert_eq!(entry("second-field-align='flush'", &layout), expected);
        }
        let layout =
            format!("<layout prefix='(' suffix=') ' font-weight='bold'>{number}{title}</layout>");
        assert_eq!(entry("", &layout), "<b>(2. C) </b>");
        assert_eq!(
            entry("second-field-align='margin'", &layout),
            format!("<b>{left}(2. </div>{right}C)</div></b>")
        );
    }

    #[test]
    fn entries_have_no_position() {
        let position = "<choose><if position='first'><text value='a'/></if>\
                        <else><text value='b'/></else></choose>";
        let layout = format!("<layout>{position}</layout>");
        assert_eq!(entry("", &layout), "b");
        assert_eq!(citation("note", &layout, |_| ()), "aaa");
    }

    #[test]
    fn sets_space_around_the_affixes_of_cites() {
        for (prefix, suffix, expected) in [
            ("see", "passim", "(see A &#38; B passim; C)"),
            ("<i>see</i> ", ", x", "(<i>see</i> A &#38; B, x; C)"),
            ("(", ")", "((A &#38; B); C)"),
            ("", " is one,", "(A &#38; B is one, C)"),
        ] {
            let change = |cites: &mut [Cite]| {
                cites[0].prefix = prefix;
                cites[0].suffix = suffix;
            };
            assert_eq!(citation("in-text", TITLE, change), expected);
        }
        let expected = "(A &#38; B, and C)";
        assert_eq!(
            citation("in-text", TITLE, |c| c[1].prefix = ", and "),
            expected
        );
    }

    #[test]
    fn footnotes_start_with_a_capital() {
        let layout = "<layout delimiter=' '><text term='ibid'/></layout>";
        assert_eq!(citation("note", layout, |_| ()), "Ibid. ibid. ibid.");
        assert_eq!(citation("in-text", layout, |_| ()), "ibid. ibid. ibid.");
        let change =
            |c: &mut [Cite]| (c[0].prefix, c[1].prefix, c[2].prefix) = ("see", "So it is.", "cf.");
        assert_eq!(
            citation("note", layout, change),
            "see ibid. So it is. Ibid. cf. ibid."
        );
    }

    #[test]
    fn finds_labels_in_locators() {
        let layout = "<layout><label variable='locator' form='short'/>\
                      <text variable='locator' prefix=' '/></layout>";
        for (label, locator, expected) in [
            ("volume", " 3 ", "vol. 3"),
            ("", "vol. 3", "vol. 3"),
            ("", "3", " 3"),
        ] {
            let change = |c: &mut [Cite]| (c[0].label, c[0].locator) = (label, locator);
            assert_eq!(citation("in-text", layout, change), expected);
        }
    }
}
