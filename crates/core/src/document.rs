//! Documents with citations and a bibliography.

mod ambiguity;
mod arrange;
mod container;
mod each;
mod position;
mod series;

use std::collections::BTreeMap;

pub use container::InContainer;
pub use each::Rendered;
pub use position::Standing;
use position::{Cited, Tracker, split_locator};

use crate::abbreviations::Abbreviations;
use crate::error::{Error, Limits, Result, quote};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::multilingual::Multilingual;
use crate::needs::Facts;
use crate::output::write::OutputFormat;
use crate::reference::Reference;
use crate::render::detail::Detail;
use crate::render::sort::{Keys, Sorter};
use crate::render::substitute::EntryNames;
use crate::renderer::{EntryText, Renderer};
use crate::style::Style;
use crate::vocab::Term;

/// A reference in a citation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cite {
    /// The `id` of the reference.
    pub id: String,
    /// The place in the source, for example a page. It may start with an
    /// abbreviated label, as in "vol. 3".
    pub locator: String,
    /// The kind of locator, for example `chapter`. Pages if it is empty.
    pub label: String,
    /// Text in front of the cite. It may contain the same markup as a title.
    pub prefix: String,
    /// Text behind the cite, also with markup.
    pub suffix: String,
    /// Whether the names of the authors are shown.
    pub authors: Authors,
}

/// What a cite shows of the authors, or of what the style puts in their place.
///
/// For "Doe (1999)", cite the reference twice in one citation: first with
/// `Only`, then with `Hidden`. In a style with notes, the names belong into the
/// text, so they are a citation of their own with the note number zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Authors {
    /// As the style wants it.
    #[default]
    Shown,
    /// Leaves out the first names of the cite, as in "(1999)". They are
    /// expected to stand in the text.
    Hidden,
    /// Shows nothing but the first names, in front of the other cites and
    /// without the affixes of the style. The result is empty in styles that
    /// cite with numbers.
    Only,
}

impl Cite {
    /// Cites a reference without a locator or any text around it.
    pub fn new(id: impl Into<String>) -> Self {
        Cite {
            id: id.into(),
            ..Cite::default()
        }
    }
}

/// One or more references that are cited at the same place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Citation {
    /// The cites in the order of the user. The style can sort them.
    pub cites: Vec<Cite>,
    /// The number of the footnote or endnote, or zero in the text.
    pub note: u32,
}

/// What an update has changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Changes {
    /// The indices of all citations with a new text.
    pub citations: Vec<usize>,
    /// The positions of all bibliography entries with a new text.
    pub entries: Vec<usize>,
    /// Entries were added, removed or moved.
    pub order: bool,
}

/// An entry of the bibliography.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry<'a> {
    /// The `id` of the reference.
    pub id: &'a str,
    /// Empty if the style renders nothing for the reference.
    pub text: &'a str,
    /// What stands in the left margin, for example `[1] `, or empty if the style
    /// has no such part. It has no markup and nothing is escaped, so its length
    /// tells how wide the column has to be. The text contains it as well.
    pub label: &'a str,
}

/// Renders the citations and the bibliography of a document.
///
/// Edits only take effect with [`Document::update`], which renders everything
/// that they change. So a whole document costs one update, and so does every
/// single edit while somebody is writing.
#[derive(Debug)]
pub struct Document<'a> {
    style: &'a Style,
    renderer: Renderer<'a>,
    sorter: Sorter,
    /// Places in this list never change. Removed references leave a gap.
    sources: Vec<Option<Source>>,
    gaps: Vec<u32>,
    series: series::AllSeries,
    /// The numbers of all short forms and of the names in them.
    texts: ambiguity::Texts,
    /// The known forms of the reference at each place.
    forms: Vec<Vec<ambiguity::Form>>,
    /// The place of every reference by its id. A search tree gives hostile
    /// input no way to cause collisions.
    ids: BTreeMap<Box<str>, u32>,
    citations: Vec<Placed>,
    uncited: Vec<u32>,
    /// The bibliography.
    order: Vec<u32>,
    /// The last revision that was given to a reference.
    revision: u64,
}

/// A reference with everything that is known about it.
#[derive(Debug)]
struct Source {
    reference: Reference,
    /// Changes with the reference and with its detail.
    revision: u64,
    /// The number in the bibliography, or zero if it does not belong to it.
    number: u32,
    /// The sort keys for citations and for the bibliography.
    keys: [Option<Box<Keys>>; 2],
    /// Where the keys for the bibliography stood among all others when it was
    /// sorted last. Equal keys have equal ranks. Unset for new keys.
    rank: Option<u32>,
    /// The short form without any detail, if it is known.
    short_form: Option<Box<ambiguity::ShortForm>>,
    /// What tells its cites from others, if anything is needed.
    detail: Option<Box<Detail>>,
    /// The entry of the bibliography.
    text: Option<EntryText>,
    made_from: Option<EntryInput>,
    /// The names of the entry, for the next one.
    names: EntryNames,
    /// CSL-M: the place of the first reference from the same container, if
    /// the style can ask for it.
    container: Option<u32>,
    /// CSL-M: the place of the first section of the same law. Unset if the
    /// reference is no law.
    law: Option<u32>,
    in_container: InContainer,
    /// The note with its first cite, if the style shows it. Otherwise zero.
    first_note: u32,
}

/// Everything that the text of an entry depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EntryInput {
    revision: u64,
    /// Zero if the style does not show it.
    number: u32,
    /// Place, revision and number of the entry before, if its names matter.
    before: Option<(u32, u64, u32)>,
    /// Empty if the style does not ask for it.
    in_container: InContainer,
}

/// Everything that the text of a cite depends on, except what the user has
/// written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CiteInput {
    source: u32,
    revision: u64,
    standing: Standing,
    /// Zero if the style does not show it.
    number: u32,
}

impl CiteInput {
    /// Leaves out what the style does not use.
    fn used(self, facts: Facts) -> Self {
        CiteInput {
            standing: Standing {
                first_note: used(facts.first_note, self.standing.first_note),
                ..self.standing
            },
            number: used(facts.citation_number, self.number),
            ..self
        }
    }
}

/// A cite of the document. Most cites are nothing but a reference, so the rest
/// only takes memory where the user has written something.
#[derive(Debug)]
struct Known {
    /// The place of the reference.
    source: u32,
    label: Term,
    written: Option<Box<Written>>,
}

#[derive(Debug)]
struct Written {
    /// Without the id.
    cite: Cite,
    /// The parts of the locator without its label: the locator itself and, in
    /// CSL-M, the text behind the first "|".
    locator: [(usize, usize); 2],
}

impl Known {
    fn new(source: u32, cite: &Cite, csl_m: bool) -> Self {
        let (label, locator) = split_locator(&cite.locator, &cite.label, csl_m);
        // It is the end of the text, apart from spaces.
        let end = cite.locator.trim_end().len();
        let start = end - locator.len();
        let bar = locator.find('|').filter(|_| csl_m);
        let locator = match bar.map(|bar| start + bar) {
            Some(bar) => [(start, bar), (bar + 1, end)],
            None => [(start, end), (end, end)],
        };
        let cite = Cite {
            id: String::new(),
            ..cite.clone()
        };
        let written = (cite != Cite::default()).then(|| Box::new(Written { cite, locator }));
        Known {
            source,
            label,
            written,
        }
    }

    /// The locator, the text behind its "|", the prefix and the suffix.
    fn texts(&self) -> [&str; 4] {
        let Some(written) = &self.written else {
            return [""; 4];
        };
        let cite = &written.cite;
        let part = |(start, end)| cite.locator.get(start..end).unwrap_or_default();
        let [locator, extra] = written.locator.map(part);
        [locator, extra, &cite.prefix, &cite.suffix]
    }

    /// What its position depends on in a plain style.
    fn cited(&self) -> Cited<'_> {
        let [locator, locator_extra, ..] = self.texts();
        Cited {
            work: self.source,
            label: self.label,
            locator,
            locator_extra,
            section: "",
        }
    }

    fn authors(&self) -> Authors {
        let written = self.written.as_ref();
        written.map_or(Authors::Shown, |written| written.cite.authors)
    }
}

/// The index of a citation, its new text and what it was made from.
type NewCitation = (usize, String, Box<[CiteInput]>);

/// Counts the bytes that a document keeps.
#[derive(Debug)]
struct Room {
    most: usize,
    used: usize,
}

impl Room {
    fn new(limits: &Limits) -> Self {
        Room {
            most: limits.document_bytes,
            used: 0,
        }
    }

    fn add(&mut self, bytes: usize) -> Result<()> {
        self.used = self.used.saturating_add(bytes);
        if self.used > self.most {
            let most = self.most;
            let message = format!("the document has more than {most} bytes of output");
            return Err(Error::rendering(message));
        }
        Ok(())
    }
}

/// A citation at its place.
#[derive(Debug)]
struct Placed {
    cites: Box<[Known]>,
    note: u32,
    text: Option<Box<str>>,
    /// Unset if the user has changed the citation.
    made_from: Option<Box<[CiteInput]>>,
}

impl<'a> Document<'a> {
    /// `lang` overrides the language of the style. `locales` holds the files
    /// that [`Style::locales`] asks for, in any order.
    pub fn new(
        style: &'a Style,
        lang: Option<&str>,
        locales: &[&Locale],
        format: OutputFormat,
        limits: Limits,
    ) -> Self {
        let lang = language(style, lang);
        Document {
            style,
            renderer: Renderer::new(style, &lang, locales, format, limits),
            sorter: Sorter::new(lang.as_str()),
            sources: Vec::new(),
            gaps: Vec::new(),
            series: series::AllSeries::default(),
            texts: ambiguity::Texts::default(),
            forms: Vec::new(),
            ids: BTreeMap::new(),
            citations: Vec::new(),
            uncited: Vec::new(),
            order: Vec::new(),
            revision: 0,
        }
    }

    /// Changes the style and the language, but keeps the references, the
    /// citations, the short forms and the other settings. The next update
    /// renders everything again.
    ///
    /// This also adds modules to the style of an open document: add them to a
    /// copy of the style, and pass the copy.
    pub fn set_style(&mut self, style: &'a Style, lang: Option<&str>, locales: &[&Locale]) {
        let lang = language(style, lang);
        let csl_m = style.csl_m;
        if csl_m != self.style.csl_m {
            // The locators have another form.
            for known in self.citations.iter_mut().flat_map(|c| &mut c.cites) {
                if let Some(written) = known.written.take() {
                    *known = Known::new(known.source, &written.cite, csl_m);
                }
            }
        }
        self.style = style;
        self.renderer.set_style(style, &lang, locales);
        self.choose_names();
        self.sorter = Sorter::new(lang.as_str());
        self.forget();
    }

    /// Sets the short forms that the user has chosen. They replace those from
    /// an earlier call.
    pub fn set_abbreviations(&mut self, abbreviations: Abbreviations) {
        self.renderer.setup.abbreviations = Some(abbreviations);
        self.forget();
    }

    /// Sets which versions are shown of fields that the data has in several
    /// languages.
    pub fn set_multilingual(&mut self, multilingual: Multilingual) {
        self.renderer.set_multilingual(multilingual);
        self.choose_names();
        self.forget();
    }

    /// Sets whether the addresses and identifiers of works become links, in the
    /// citations and in the bibliography. These are the variables `URL`, `DOI`,
    /// `PMID` and `PMCID`. Every link starts with `http://` or `https://`.
    /// [`OutputFormat::Plain`] has no links.
    ///
    /// Documents have no links unless this is called.
    pub fn set_links(&mut self, links: bool) {
        if self.renderer.setup.links != links {
            self.renderer.setup.links = links;
            self.forget();
        }
    }

    fn choose_names(&mut self) {
        let wanted = self.renderer.setup.wanted.as_ref();
        for source in self.sources.iter_mut().flatten() {
            source.reference.choose_names(wanted);
        }
    }

    /// Lets the next update render everything again.
    fn forget(&mut self) {
        for source in self.sources.iter_mut().flatten() {
            self.revision += 1;
            source.revision = self.revision;
            source.keys = [None, None];
            source.rank = None;
            source.short_form = None;
            source.law = None;
            source.detail = None;
            source.made_from = None;
        }
        self.forms.iter_mut().for_each(Vec::clear);
        for citation in &mut self.citations {
            citation.made_from = None;
        }
    }

    /// Adds references. One with a known `id` replaces the old one. They only
    /// appear in the bibliography if they are cited or listed as uncited.
    pub fn add_references(&mut self, references: impl IntoIterator<Item = Reference>) {
        let references = references.into_iter();
        self.sources.reserve(references.size_hint().0);
        for mut reference in references {
            // It may come from another document.
            reference.choose_names(self.renderer.setup.wanted.as_ref());
            let id: Box<str> = reference.id().into();
            self.revision += 1;
            let mut source = Source {
                reference,
                revision: self.revision,
                number: 0,
                keys: [None, None],
                rank: None,
                short_form: None,
                detail: None,
                text: None,
                made_from: None,
                names: EntryNames::default(),
                container: None,
                law: None,
                first_note: 0,
                in_container: InContainer::default(),
            };
            if let Some(&place) = self.ids.get(&id) {
                if let Some(Some(old)) = self.sources.get_mut(place as usize) {
                    source.text = old.text.take();
                    *old = source;
                    if let Some(forms) = self.forms.get_mut(place as usize) {
                        forms.clear();
                    }
                }
                continue;
            }
            // The size of the input keeps this far below four billion.
            let place = self.gaps.pop().unwrap_or(self.sources.len() as u32);
            match self.sources.get_mut(place as usize) {
                Some(gap) => *gap = Some(source),
                None => self.sources.push(Some(source)),
            }
            self.ids.insert(id, place);
        }
    }

    /// Removes a reference that is no longer cited.
    pub fn remove_reference(&mut self, id: &str) -> Result<()> {
        let place = self.find(id)?;
        if self
            .citations
            .iter()
            .any(|c| c.cites.iter().any(|cite| cite.source == place))
        {
            let message = format!("the reference {} is still cited", quote(id));
            return Err(Error::request(message));
        }
        self.ids.remove(id);
        self.uncited.retain(|&p| p != place);
        self.order.retain(|&p| p != place);
        self.series.set_made_from(place, Vec::new());
        if let Some(source) = self.sources.get_mut(place as usize) {
            *source = None;
            self.gaps.push(place);
            if let Some(forms) = self.forms.get_mut(place as usize) {
                forms.clear();
            }
        }
        Ok(())
    }

    /// Sets the references that stand in the bibliography without a citation.
    /// They follow the cited ones if the style does not sort.
    pub fn set_uncited<'i>(&mut self, ids: impl IntoIterator<Item = &'i str>) -> Result<()> {
        let places: Result<Vec<u32>> = ids.into_iter().map(|id| self.find(id)).collect();
        self.uncited = places?;
        Ok(())
    }

    /// How many citations the document has.
    pub fn citation_count(&self) -> usize {
        self.citations.len()
    }

    /// Adds a citation in front of the one with this index, or at the end if
    /// the index is the number of citations.
    pub fn insert_citation(&mut self, index: usize, citation: Citation) -> Result<()> {
        if index > self.citations.len() {
            return Err(no_citation(index));
        }
        let placed = Placed {
            cites: self.find_all(&citation)?,
            note: citation.note,
            text: None,
            made_from: None,
        };
        self.citations.insert(index, placed);
        Ok(())
    }

    /// Adds a citation at the end.
    pub fn push_citation(&mut self, citation: Citation) -> Result<()> {
        self.insert_citation(self.citations.len(), citation)
    }

    /// Puts another citation at the place of the one with this index.
    pub fn replace_citation(&mut self, index: usize, citation: Citation) -> Result<()> {
        let cites = self.find_all(&citation)?;
        let placed = self.placed(index)?;
        placed.note = citation.note;
        placed.cites = cites;
        placed.made_from = None;
        Ok(())
    }

    /// Removes a citation and returns it as it was added.
    pub fn remove_citation(&mut self, index: usize) -> Result<Citation> {
        self.placed(index)?;
        let placed = self.citations.remove(index);
        let cites = placed.cites.into_iter().map(|known| Cite {
            id: source_at(&self.sources, known.source)
                .map(|source| source.reference.id().to_owned())
                .unwrap_or_default(),
            ..known
                .written
                .map(|written| written.cite)
                .unwrap_or_default()
        });
        Ok(Citation {
            cites: cites.collect(),
            note: placed.note,
        })
    }

    /// Moves a citation, so that it has the index `to` afterwards.
    pub fn move_citation(&mut self, from: usize, to: usize) -> Result<()> {
        self.placed(from)?;
        self.placed(to)?;
        let placed = self.citations.remove(from);
        self.citations.insert(to, placed);
        Ok(())
    }

    /// Changes the number of the note in which a citation stands.
    pub fn set_note(&mut self, index: usize, note: u32) -> Result<()> {
        self.placed(index)?.note = note;
        Ok(())
    }

    /// The text of a citation as of the last update.
    pub fn citation(&self, index: usize) -> Option<&str> {
        self.citations.get(index)?.text.as_deref()
    }

    /// The entries of the bibliography as of the last update.
    /// There are none if the style has no bibliography.
    pub fn bibliography(&self) -> impl Iterator<Item = Entry<'_>> {
        let sources = self.order.iter();
        let sources = sources.filter_map(|&place| source_at(&self.sources, place));
        let sources = sources.filter(|_| self.style.has_bibliography());
        sources.map(|source| {
            let text = source.text.as_ref();
            Entry {
                id: source.reference.id(),
                text: text.map_or("", EntryText::text),
                label: text.map_or("", EntryText::label),
            }
        })
    }

    /// Renders everything that has changed since the last update.
    ///
    /// If one citation or entry exceeds a limit, the error names it, and all
    /// texts stay as they were. The document can be used again after the cause
    /// is corrected.
    pub fn update(&mut self) -> Result<Changes> {
        let cites: usize = self.citations.iter().map(|c| c.cites.len()).sum();
        // Every cite can add an entry.
        self.renderer.allow(2 * cites + self.uncited.len());
        self.refresh()
    }

    /// The same without allowing any more work.
    fn refresh(&mut self) -> Result<Changes> {
        let mut room = Room::new(&self.renderer.setup.limits);
        let mut cited = self.find_cited();
        let by_names = self.disambiguate_names(&cited)?;
        let listed = self.arrange(&mut cited, &mut room)?;
        self.disambiguate(by_names, &cited)?;
        let citations = self.new_citations(&mut room)?;
        let order = listed.unwrap_or(cited);
        let entries = self.new_entries(&order, &mut room)?;

        // Nothing below can fail.
        let mut changes = Changes {
            order: self.style.has_bibliography() && order != self.order,
            ..Changes::default()
        };
        self.order = order;
        for (index, text, input) in citations {
            if let Some(placed) = self.citations.get_mut(index) {
                placed.made_from = Some(input);
                if placed.text.as_deref() != Some(&*text) {
                    placed.text = Some(text.into());
                    changes.citations.push(index);
                }
            }
        }
        for entry in entries {
            let place = self.order.get(entry.index).copied();
            if let Some(place) = place {
                self.series.set_made_from(place, entry.others);
            }
            let source = place.and_then(|place| self.sources.get_mut(place as usize));
            if let Some(Some(source)) = source {
                source.made_from = Some(entry.input);
                source.names = entry.names;
                if source.text.as_ref() != Some(&entry.text) {
                    source.text = Some(entry.text);
                    changes.entries.push(entry.index);
                }
            }
        }
        Ok(changes)
    }

    /// How often each work is cited.
    fn count_cites(&self) -> Vec<u32> {
        let mut counts = vec![0_u32; self.sources.len()];
        for cite in self.citations.iter().flat_map(|placed| &placed.cites) {
            let law = source_at(&self.sources, cite.source).and_then(|source| source.law);
            if let Some(count) = counts.get_mut(law.unwrap_or(cite.source) as usize) {
                *count = count.saturating_add(1);
            }
        }
        counts
    }

    /// Whether a citation surely has the same input as before, in a style where
    /// it does not depend on others. This is faster than collecting the input
    /// and holds for nearly all citations after an edit.
    fn is_as_before(&self, placed: &Placed) -> bool {
        let Some(made_from) = &placed.made_from else {
            return false;
        };
        let has_number = self.renderer.setup.needs.citation.citation_number;
        let is_same = |(known, input): (&Known, &CiteInput)| {
            source_at(&self.sources, known.source).is_some_and(|source| {
                *input
                    == CiteInput {
                        source: known.source,
                        revision: source.revision,
                        standing: source.standing(),
                        number: used(has_number, source.number),
                    }
            })
        };
        // The order can change without a change of any input.
        let is_sorted = made_from.len() > 1 && !self.style.citation.sort.is_empty();
        !is_sorted
            && placed.cites.len() == made_from.len()
            && placed.cites.iter().zip(made_from).all(is_same)
    }

    /// Renders the citations of which some input has changed.
    fn new_citations(&mut self, room: &mut Room) -> Result<Vec<NewCitation>> {
        let facts = self.renderer.setup.needs.citation;
        let near = self.style.citation_options.near_note_distance;
        let mut tracker = Tracker::new(self.sources.len(), near);
        let has_standing = facts.position || facts.first_note || facts.container;
        let counts = facts.backreference.then(|| self.count_cites());
        let mut new = Vec::new();
        let section = (&self.style.citation, self.renderer.setup.needs.near);
        let mut cites = Vec::new();
        let is_simple = !has_standing && counts.is_none();
        // Only CSL-M knows containers, laws and series.
        let is_plain = has_standing && !self.style.csl_m;
        for (index, placed) in self.citations.iter().enumerate() {
            if is_simple && self.is_as_before(placed) {
                room.add(placed.text.as_ref().map_or(0, |text| text.len()))?;
                continue;
            }
            let only = match &*placed.cites {
                [known] if is_plain && known.authors() != Authors::Only => {
                    source_at(&self.sources, known.source).map(|source| (known, source))
                }
                _ => None,
            };
            let only = only.map(|(known, source)| {
                let input = CiteInput {
                    source: known.source,
                    revision: source.revision,
                    standing: tracker.assign_only(placed.note, known.cited()),
                    number: source.number,
                };
                input.used(facts)
            });
            if let (Some(input), Some(&[before])) = (only, placed.made_from.as_deref())
                && input == before
            {
                room.add(placed.text.as_ref().map_or(0, |text| text.len()))?;
                continue;
            }
            arrange::cites(section, &self.sources, &self.sorter, placed, &mut cites);
            if let (Some(input), [cite]) = (only, &mut *cites) {
                cite.standing = input.standing;
            } else if has_standing {
                tracker.assign(placed.note, &mut cites);
            }
            if let Some(counts) = &counts {
                for cite in &mut cites {
                    let count = counts.get(cite.work as usize);
                    cite.standing.has_others = count.is_some_and(|&count| count > 1);
                }
            }
            let input = cites.iter().map(|cite| {
                let input = CiteInput {
                    source: cite.source,
                    revision: source_at(&self.sources, cite.source).map_or(0, |s| s.revision),
                    standing: cite.standing,
                    number: cite.number,
                };
                input.used(facts)
            });
            let made_from = placed
                .made_from
                .iter()
                .flat_map(|input| input.iter().copied());
            if placed.made_from.is_some() && input.clone().eq(made_from) {
                room.add(placed.text.as_ref().map_or(0, |text| text.len()))?;
                continue;
            }
            let input = input.collect();
            let text = self.renderer.citation(&cites);
            let text = text.map_err(|e| e.within("citation", &index.to_string()))?;
            room.add(text.len())?;
            new.push((index, text, input));
        }
        Ok(new)
    }

    /// Renders the entries of which some input has changed.
    fn new_entries(&mut self, order: &[u32], room: &mut Room) -> Result<Vec<NewEntry>> {
        let mut new: Vec<NewEntry> = Vec::new();
        if !self.style.has_bibliography() {
            return Ok(new);
        }
        let facts = self.renderer.setup.needs.bibliography;
        let options = &self.style.bibliography_options;
        let compares_names = options.subsequent_author_substitute.is_some();
        let has_series = self.renderer.setup.needs.series;
        let nothing = EntryNames::default();
        let mut before: Option<(u32, &Source)> = None;
        for (index, &place) in order.iter().enumerate() {
            let Some(source) = source_at(&self.sources, place) else {
                continue;
            };
            let number = |source: &Source| used(facts.citation_number, source.number);
            let compared = before.filter(|_| compares_names);
            let input_of = |source: &Source, before| EntryInput {
                revision: source.revision,
                number: number(source),
                before,
                in_container: if facts.container {
                    source.in_container
                } else {
                    InContainer::default()
                },
            };
            let before_it =
                compared.map(|(place, source)| (place, source.revision, number(source)));
            let input = input_of(source, before_it);
            let others = match has_series {
                true => self.series.others(place),
                false => &[],
            };
            let mut input_of_others = Vec::new();
            for &place in others {
                if let Some(source) = source_at(&self.sources, place) {
                    input_of_others.push((place, input_of(source, None)));
                }
            }
            let is_same = source.made_from == Some(input)
                && (!has_series || self.series.is_made_from(place, &input_of_others));
            if !is_same {
                let last = new.last().filter(|last| last.index + 1 == index);
                let names = match (last, before) {
                    (Some(last), _) => &last.names,
                    (None, Some((_, before))) => &before.names,
                    (None, None) => &nothing,
                };
                let entry = if others.is_empty() {
                    self.renderer.entry(&source.cite(), &[], names)
                } else {
                    let cites = series::cites(&self.sources, place, others);
                    let Some((first, others)) = cites.split_first() else {
                        continue;
                    };
                    self.renderer.entry(first, others, names)
                };
                let (text, names) =
                    entry.map_err(|e| e.within("reference", source.reference.id()))?;
                room.add(text.len() + names.len())?;
                new.push(NewEntry {
                    index,
                    text,
                    names,
                    input,
                    others: input_of_others,
                });
            } else {
                room.add(source.text.as_ref().map_or(0, EntryText::len) + source.names.len())?;
            }
            before = Some((place, source));
        }
        Ok(new)
    }

    /// Renders a citation without adding it to the document, for example for a
    /// preview or for a page without any other citations. The references must
    /// belong to the bibliography since the last update. The citation counts as
    /// the first one.
    pub fn render_citation(&mut self, citation: &Citation) -> Result<String> {
        let placed = Placed {
            cites: self.find_all(citation)?,
            note: citation.note,
            text: None,
            made_from: None,
        };
        let mut numbers = placed.cites.iter().map(|cite| {
            let source = source_at(&self.sources, cite.source);
            source.map_or(0, |source| source.number)
        });
        if numbers.any(|number| number == 0) {
            let message = "a reference is neither cited nor listed as uncited";
            return Err(Error::request(message));
        }
        let section = &self.style.citation;
        self.renderer.allow(placed.cites.len());
        let mut room = Room::new(&self.renderer.setup.limits);
        let keys = (&mut self.renderer, section);
        arrange::add_cite_keys(&mut self.sources, keys, &placed, &mut room)?;
        let section = (section, self.renderer.setup.needs.near);
        let mut cites = Vec::new();
        arrange::cites(section, &self.sources, &self.sorter, &placed, &mut cites);
        let near = self.style.citation_options.near_note_distance;
        Tracker::new(self.sources.len(), near).assign(citation.note, &mut cites);
        self.renderer.citation(&cites)
    }

    fn find(&self, id: &str) -> Result<u32> {
        let place = self.ids.get(id).copied();
        place.ok_or_else(|| Error::request(format!("there is no reference {}", quote(id))))
    }

    fn find_all(&self, citation: &Citation) -> Result<Box<[Known]>> {
        let csl_m = self.style.csl_m;
        let known = |cite: &Cite| Ok(Known::new(self.find(&cite.id)?, cite, csl_m));
        citation.cites.iter().map(known).collect()
    }

    fn placed(&mut self, index: usize) -> Result<&mut Placed> {
        let placed = self.citations.get_mut(index);
        placed.ok_or_else(|| no_citation(index))
    }
}

/// The language of a document, which can be another one than that of its style.
fn language(style: &Style, lang: Option<&str>) -> Lang {
    let lang = lang.and_then(Lang::parse);
    let lang = lang.or_else(|| style.default_locale.clone());
    lang.unwrap_or_default()
}

/// An entry that has to replace the one at this position.
struct NewEntry {
    index: usize,
    text: EntryText,
    names: EntryNames,
    input: EntryInput,
    /// CSL-M: the other members of the series.
    others: Vec<(u32, EntryInput)>,
}

/// A number that only counts as input if the style can show it.
fn used(is_used: bool, number: u32) -> u32 {
    if is_used { number } else { 0 }
}

fn source_at(sources: &[Option<Source>], place: u32) -> Option<&Source> {
    sources.get(place as usize)?.as_ref()
}

fn no_citation(index: usize) -> Error {
    Error::request(format!("there is no citation with the index {index}"))
}

#[cfg(test)]
mod tests;
