//! Renders citations and bibliography entries and finishes their text.

mod citation;

use crate::document::{Authors, Standing};
use crate::error::{Error, Limits, Result};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::multilingual::{Multilingual, Wanted};
use crate::number::labels;
use crate::output::write::{OutputFormat, Scratch, write};
use crate::output::{Buffer, Place, join};
use crate::reference::Reference;
use crate::render::detail::{Detail, NameList};
use crate::render::parallel::Near;
use crate::render::sort::Keys;
use crate::render::substitute::{EntryNames, Substitute};
use crate::render::{Item, Memory, Setup, render, too_much_output};
use crate::strings::Sym;
use crate::style::{Layout, Section, Style};
use crate::vocab::Term;

/// A cite with everything that its place in the document adds to it.
#[derive(Clone, Copy, Debug)]
pub struct Cite<'a> {
    pub reference: &'a Reference,
    /// Tells references apart.
    pub source: u32,
    /// The same for all sections of one law in CSL-M, otherwise the source.
    pub work: u32,
    /// CSL-M: the section of a law, which belongs to the locator.
    pub section: &'a str,
    pub standing: Standing,
    pub locator: &'a str,
    pub label: Term,
    /// CSL-M: what stands behind the "|" of the locator.
    pub locator_extra: &'a str,
    pub prefix: &'a str,
    pub suffix: &'a str,
    pub authors: Authors,
    /// The number of the reference in the bibliography, starting with one.
    pub number: u32,
    pub detail: Option<&'a Detail>,
    /// CSL-M: a number for the container of the reference.
    pub container: Option<u32>,
    /// CSL-M: set by [`Renderer::citation`].
    pub near: Near<'a>,
}

impl<'a> Cite<'a> {
    pub fn new(reference: &'a Reference) -> Self {
        Cite {
            reference,
            source: 0,
            work: 0,
            section: "",
            standing: Standing::FIRST,
            locator: "",
            label: Term::Page,
            locator_extra: "",
            prefix: "",
            suffix: "",
            authors: Authors::Shown,
            number: 0,
            detail: None,
            container: None,
            near: Near::default(),
        }
    }

    fn has_locator(&self) -> bool {
        [self.locator, self.locator_extra, self.section]
            .iter()
            .any(|text| !text.is_empty())
    }
}

/// Splits the cites of a citation behind those that only show names.
pub fn split_names_mut<'c, 'a>(
    cites: &'c mut [Cite<'a>],
) -> (&'c mut [Cite<'a>], &'c mut [Cite<'a>]) {
    let count = cites.partition_point(|cite| cite.authors == Authors::Only);
    cites.split_at_mut(count)
}

/// Renders citations and bibliography entries, each one for itself.
#[derive(Debug)]
pub struct Renderer<'a> {
    pub setup: Setup<'a>,
    format: OutputFormat,
    memory: Memory,
    /// The cites of a citation, each one for itself.
    cites: Buffer,
    buffer: Buffer,
    joined: Buffer,
    /// The text in the output format.
    written: String,
    scratch: Scratch,
    /// The steps that are left for everything.
    steps_left: usize,
    /// How often an item was rendered.
    #[cfg(test)]
    pub count: usize,
}

/// The text of an entry, with its label behind it, so that both together take
/// one piece of memory.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EntryText {
    whole: Box<str>,
    /// Where the label starts. The limit on the size of the output is far below
    /// 4 GiB.
    label: u32,
}

impl EntryText {
    pub fn text(&self) -> &str {
        self.whole.get(..self.label as usize).unwrap_or_default()
    }

    /// See [`Entry::label`](crate::Entry::label).
    pub fn label(&self) -> &str {
        self.whole.get(self.label as usize..).unwrap_or_default()
    }

    /// The number of bytes that it takes.
    pub fn len(&self) -> usize {
        self.whole.len()
    }
}

/// See [`Renderer::short_form`].
pub struct ShortForm<'r> {
    pub text: &'r str,
    pub lists: &'r [NameList],
    /// The number of tests for `disambiguate`.
    pub conditions: usize,
    /// The steps that it took to render it.
    pub work: usize,
}

/// The part of the document for which something is rendered.
enum Part<'p> {
    Cite {
        capitalize: bool,
        authors: Authors,
    },
    Entry {
        substitute: Option<Substitute<'p>>,
        /// CSL-M: something stands in front of it.
        continues: bool,
    },
    /// See [`Renderer::short_form`].
    ShortForm,
}

impl<'a> Renderer<'a> {
    pub fn new(
        style: &'a Style,
        lang: &Lang,
        locales: &[&Locale],
        format: OutputFormat,
        limits: Limits,
    ) -> Self {
        let merge = |lang: &Lang| Locale::merge(lang, &style.locales, locales);
        Renderer {
            steps_left: limits.render_steps,
            setup: Setup::new(style, lang, merge, limits),
            format,
            memory: Memory::default(),
            cites: Buffer::default(),
            buffer: Buffer::default(),
            joined: Buffer::default(),
            written: String::new(),
            scratch: Scratch::default(),
            #[cfg(test)]
            count: 0,
        }
    }

    /// Changes the style, but keeps the output format, the limits and the short
    /// forms.
    pub fn set_style(&mut self, style: &'a Style, lang: &Lang, locales: &[&Locale]) {
        let merge = |lang: &Lang| Locale::merge(lang, &style.locales, locales);
        let abbreviations = self.setup.abbreviations.take();
        let multilingual = self.setup.multilingual.take();
        self.setup = Setup {
            abbreviations,
            wanted: Wanted::new(multilingual.as_ref(), &style.tags, lang),
            multilingual,
            links: self.setup.links,
            ..Setup::new(style, lang, merge, self.setup.limits.clone())
        };
    }

    pub fn set_multilingual(&mut self, multilingual: Multilingual) {
        let setup = &mut self.setup;
        let lang = setup.main.locale.lang().and_then(Lang::parse);
        let lang = lang.unwrap_or_default();
        setup.wanted = Wanted::new(Some(&multilingual), &setup.style.tags, &lang);
        setup.multilingual = Some(multilingual);
    }

    /// Sets how much work is allowed from now on, for this number of cites and
    /// entries.
    pub fn allow(&mut self, items: usize) {
        let limits = &self.setup.limits;
        let average = limits.average_render_steps.saturating_mul(items);
        self.steps_left = limits.render_steps.saturating_add(average);
    }

    fn spend(&mut self, work: usize) -> Result<()> {
        let Some(left) = self.steps_left.checked_sub(work) else {
            let most = self.setup.limits.average_render_steps;
            let message = format!("the cites need more than {most} steps on average");
            return Err(Error::rendering(message));
        };
        self.steps_left = left;
        Ok(())
    }

    /// Renders one entry of the bibliography. The result is empty if the style
    /// has no bibliography or nothing to show for the reference.
    ///
    /// Names that `before` has as well are replaced if the style wants that.
    /// Pass the names that come with the text to the next entry.
    ///
    /// In CSL-M, `others` belong to the same series and share the entry.
    pub fn entry(
        &mut self,
        cite: &Cite,
        others: &[Cite],
        before: &EntryNames,
    ) -> Result<(EntryText, EntryNames)> {
        let section = self.setup.style.bibliography.as_ref();
        let layout = section.and_then(|section| self.setup.layout(section, cite.reference));
        let Some((layout, language)) = layout else {
            return Ok(Default::default());
        };
        self.buffer.clear();
        let start = self.start(layout);
        let first = self.buffer.place();
        let options = &self.setup.style.bibliography_options;
        let substitute = options.subsequent_author_substitute.map(|with| Substitute {
            with: self.setup.style.strings.get(with),
            rule: options.substitute_rule,
            before,
        });
        self.memory.start_cite(&cite.near);
        let part = Part::Entry {
            substitute,
            continues: false,
        };
        let first_field_end = self.item(cite, (layout, language), part)?;
        let names = std::mem::take(&mut self.memory.entry_names);
        self.cites.clear();
        for other in others {
            self.add_to_entry(other, first)?;
        }
        if !self.buffer.has_text_since(first) {
            return Ok((EntryText::default(), names));
        }
        if substitute.is_some_and(|substitute| substitute.with.is_empty()) {
            // What separated the names from the rest would stand alone.
            self.buffer.trim_start();
        }
        let is_aligned = options.second_field_align.is_some();
        if is_aligned {
            self.buffer.align_second_field(start, first_field_end);
        }
        self.finish(layout, layout.suffix, is_aligned);
        let label = self.written.len() as u32;
        self.add_label();
        // The caller keeps the text, so it gets no more memory than it needs.
        let whole = self.written.as_str().into();
        Ok((EntryText { whole, label }, names))
    }

    /// CSL-M: adds another member of a series to an entry that began at `first`.
    fn add_to_entry(&mut self, cite: &Cite, first: Place) -> Result<()> {
        let section = self.setup.style.bibliography.as_ref();
        let Some(layout) = section.and_then(|section| self.setup.layout(section, cite.reference))
        else {
            return Ok(());
        };
        // The delimiter depends on what the cite leaves out. The other buffer
        // keeps the texts of all members, so that their sum is limited.
        std::mem::swap(&mut self.cites, &mut self.buffer);
        let start = self.buffer.place();
        self.memory.start_cite(&cite.near);
        let part = Part::Entry {
            substitute: None,
            continues: true,
        };
        let result = self.item(cite, layout, part);
        std::mem::swap(&mut self.cites, &mut self.buffer);
        result?;
        if self.cites.has_text_since(start) {
            if self.buffer.has_text_since(first) {
                let own = self.memory.series.delimiter;
                let delimiter = own.map_or(", ", |own| self.setup.style.strings.get(own));
                self.buffer.affix(delimiter);
            }
            let end = self.cites.place();
            self.buffer.append(&self.cites, start..end);
        }
        Ok(())
    }

    /// Renders a cite in its shortest form, which shows whether it can be
    /// confused with others. The text has no format and no affixes.
    pub fn short_form(&mut self, cite: &Cite) -> Result<ShortForm<'_>> {
        self.buffer.clear();
        let section = &self.setup.style.citation;
        if let Some(layout) = self.setup.layout(section, cite.reference) {
            self.item(cite, layout, Part::ShortForm)?;
        }
        Ok(ShortForm {
            text: &self.buffer.text,
            lists: &self.memory.lists,
            conditions: self.memory.conditions,
            work: self.memory.work,
        })
    }

    /// Adds the first `count` sort keys that a section of the style has for a
    /// reference to those that are known. They do not depend on the detail,
    /// which is only known after sorting.
    pub fn add_keys(
        &mut self,
        keys: &mut Keys,
        count: usize,
        (section, in_bibliography): (&Section, bool),
        cite: &Cite,
    ) -> Result<()> {
        let mut number = [0; 10];
        // Names that are told apart in the whole document are sorted that way.
        let expands_all = self.setup.style.citation_options.expands_all_names();
        let item = Item {
            citation_number: digits(cite.number, &mut number),
            in_bibliography,
            detail: cite.detail.filter(|_| expands_all),
            ..Item::new(cite.reference)
        };
        let work = keys.add(
            count,
            &self.setup,
            section,
            &item,
            &mut self.memory,
            &mut self.buffer,
        )?;
        self.spend(work)
    }

    /// Returns the place behind the format and in front of the prefix.
    fn start(&mut self, layout: &Layout) -> Place {
        self.buffer.open(&layout.format, "");
        let start = self.buffer.place();
        let prefix = self.setup.style.strings.get(layout.prefix);
        self.buffer.affix(prefix);
        start
    }

    /// `trim` removes spaces at the end. The suffix can come from another
    /// layout than the format.
    fn finish(&mut self, layout: &Layout, suffix: Sym, trim: bool) {
        let suffix = self.setup.style.strings.get(suffix);
        self.buffer.layout_suffix(suffix);
        if trim {
            self.buffer.trim_end();
        }
        self.buffer.close(&layout.format, "");
        self.write();
    }

    /// Turns the buffer into the text of a citation or an entry.
    fn write(&mut self) {
        let in_quote = self.setup.main.locale.punctuation_in_quote();
        join(&self.buffer, &mut self.joined, in_quote);
        self.written.clear();
        write(
            &self.joined,
            |language| &self.setup.localized(language).quotes,
            self.format,
            &mut self.scratch,
            &mut self.written,
        );
    }

    /// Adds what stands in the left margin of the entry that was just written.
    fn add_label(&mut self) {
        let Some(part) = self.joined.left_margin() else {
            return;
        };
        self.buffer.clear();
        self.buffer.append(&self.joined, part);
        write(
            &self.buffer,
            |language| &self.setup.localized(language).quotes,
            OutputFormat::Plain,
            &mut self.scratch,
            &mut self.written,
        );
    }

    fn item(
        &mut self,
        cite: &Cite,
        (layout, language): (&Layout, u8),
        part: Part,
    ) -> Result<Place> {
        let first_note = cite.standing.first_note;
        let first_container_note = cite.standing.in_container.first_note;
        let [mut a, mut b, mut c] = [[0; 10]; 3];
        let is_entry = matches!(part, Part::Entry { .. });
        let joined = (!cite.section.is_empty() && !is_entry)
            .then(|| labels::join(cite.section, cite.label, cite.locator));
        let (label, locator) = match &joined {
            Some((label, text)) => (*label, text.as_str()),
            None => (cite.label, cite.locator),
        };
        let item = Item {
            locator,
            label,
            locator_extra: cite.locator_extra,
            citation_number: digits(cite.number, &mut a),
            first_note: note(first_note, &mut b),
            first_container_note: note(first_container_note, &mut c),
            in_container: cite.standing.in_container,
            detail: cite.detail,
            language,
            ..Item::new(cite.reference)
        };
        let item = match part {
            Part::Cite {
                capitalize,
                authors,
            } => Item {
                standing: Some(cite.standing),
                near: cite.near,
                capitalize,
                authors,
                ..item
            },
            Part::ShortForm => Item {
                standing: Some(cite.standing),
                is_compared: true,
                ..item
            },
            Part::Entry {
                substitute,
                continues,
            } => Item {
                near: cite.near,
                in_bibliography: true,
                capitalize: !continues,
                substitute,
                ..item
            },
        };
        #[cfg(test)]
        {
            self.count += 1;
        }
        let nodes = layout.nodes.clone();
        let place = render(
            &self.setup,
            &item,
            nodes,
            &mut self.memory,
            &mut self.buffer,
        )?;
        // Forms with a detail are limited where cites are told apart.
        if !matches!(part, Part::ShortForm) || cite.detail.is_none() {
            self.spend(self.memory.work)?;
        }
        Ok(place)
    }

    /// Adds the prefix or suffix of a cite, which come from the user.
    fn affix(&mut self, text: &str) -> Result<()> {
        let most = self.setup.limits.output_bytes;
        if self.buffer.text.len().saturating_add(text.len()) > most {
            return Err(too_much_output(most));
        }
        self.buffer.rich(text, &self.setup.main.quotes);
        Ok(())
    }
}

/// Writes a number as text. Every cite has some, so they stay off the heap.
fn digits(number: u32, out: &mut [u8; 10]) -> &str {
    let mut start = out.len();
    let mut rest = number;
    for (index, digit) in out.iter_mut().enumerate().rev() {
        *digit = b'0' + (rest % 10) as u8;
        rest /= 10;
        start = index;
        if rest == 0 {
            break;
        }
    }
    let digits = out.get(start..).unwrap_or_default();
    str::from_utf8(digits).unwrap_or_default()
}

/// The same for the number of a note, which is empty if there is none.
fn note(number: u32, out: &mut [u8; 10]) -> &str {
    if number == 0 { "" } else { digits(number, out) }
}

#[cfg(test)]
mod languages;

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
        let mut renderer = Renderer::new(&style, &Lang::default(), &[&locale], format, limits);
        let cite = Cite {
            number: 2,
            ..Cite::new(&references[1])
        };
        let entry = renderer.entry(&cite, &[], &EntryNames::default());
        let entry = entry.unwrap().0.text().to_owned();
        (renderer.citation(&cites).unwrap(), entry)
    }

    const TITLE: &str =
        "<layout prefix='(' suffix=')' delimiter='; '><text variable='title'/></layout>";

    #[test]
    fn writes_numbers() {
        for number in [0, 7, 10, 4_294, u32::MAX] {
            assert_eq!(digits(number, &mut [0; 10]), number.to_string());
        }
    }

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
                format!("{left}2. C.</div>"),
            ),
            (
                "<text value='[2]'/><text variable='title' prefix=', '/>".to_owned(),
                format!("{left}[2],</div>{right} C.</div>"),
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
                "2. <div class=\"csl-block\">C.</div>".to_owned(),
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
    fn blocks_contain_the_affixes() {
        let layout = "<layout><text value='a' prefix='[' suffix=']' display='block'/></layout>";
        assert_eq!(entry("", layout), "<div class=\"csl-block\">[a]</div>");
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
        assert_eq!(entry("", layout), "Ibid.");
        let number = "<text variable='citation-number' suffix='. '/>";
        for (content, expected) in [
            ("<group prefix='('><text term='ibid'/></group>", "(Ibid."),
            ("<text term='ibid' text-case='lowercase'/>", "ibid."),
            ("<text value='x '/><text term='ibid'/>", "x ibid."),
        ] {
            let layout = format!("<layout>{number}{content}</layout>");
            assert_eq!(entry("", &layout), format!("2. {expected}"));
        }
        let change =
            |c: &mut [Cite]| (c[0].prefix, c[1].prefix, c[2].prefix) = ("see", "So it is.", "cf.");
        assert_eq!(
            citation("note", layout, change),
            "see ibid. So it is. Ibid. cf. ibid."
        );
        let change = |c: &mut [Cite]| c[1].prefix = "He said “no.”";
        assert_eq!(
            citation("note", layout, change),
            "Ibid. He said “no.” Ibid. ibid."
        );
    }
}
