//! Turns the XML of a style into its compiled form.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Range;

use crate::csl_m;
use crate::date_format::add;
use crate::error::{Error, Limits, Result, quote};
use crate::format::{Format, count, flag, word};
use crate::lang::{Lang, Languages};
use crate::locale::Locale;
use crate::names::NameOptions;
use crate::options::{BibliographyOptions, CitationOptions, SortBy, SortKey, StyleOptions};
use crate::strings::{Interner, Strings, Sym};
use crate::style::{DependentStyle, Kind, Layout, Macro, Section, Style, StyleClass, StyleFile};
use crate::xml::{Attribute, Event, Reader};

mod elements;

const MAX_WARNINGS: usize = 100;

pub fn compile(xml: &[u8], limits: &Limits) -> Result<StyleFile> {
    let mut reader = Reader::new(xml, limits)?;
    match reader.next()? {
        Event::Start("style") => {}
        _ => return Err(Error::invalid(reader.offset(), "the file is not a style")),
    }
    let style = Style {
        id: String::new(),
        title: String::new(),
        default_locale: None,
        class: StyleClass::InText,
        csl_m: false,
        law_module: None,
        options: StyleOptions::default(),
        name_options: NameOptions::default(),
        strings: Strings::default(),
        nodes: Vec::new(),
        macros: Vec::new(),
        tests: Vec::new(),
        dates: Vec::new(),
        date_parts: Vec::new(),
        names: Vec::new(),
        name_variables: Vec::new(),
        institutions: Vec::new(),
        extras: Vec::new(),
        csl_m_options: csl_m::Options::default(),
        citation: Section::default(),
        citation_options: CitationOptions::default(),
        bibliography: None,
        bibliography_options: BibliographyOptions::default(),
        locales: Vec::new(),
        languages: Languages::default(),
        warnings: Vec::new(),
    };
    Compiler {
        reader,
        strings: Interner::default(),
        style,
        macros: BTreeMap::new(),
        current_macro: None,
        calls: Vec::new(),
        max_macro_depth: limits.macro_depth,
    }
    .file()
}

fn warn(warnings: &mut Vec<Error>, offset: usize, message: String) {
    if warnings.len() < MAX_WARNINGS {
        warnings.push(Error::invalid(offset, message));
    }
}

struct Compiler<'a> {
    reader: Reader<'a>,
    strings: Interner<'a>,
    style: Style,
    /// Index of every macro that was defined or called so far.
    macros: BTreeMap<Cow<'a, str>, u32>,
    current_macro: Option<u32>,
    calls: Vec<Call>,
    max_macro_depth: usize,
}

struct Call {
    /// `None` for calls from a layout or a sort key.
    caller: Option<u32>,
    callee: u32,
    offset: usize,
}

impl<'a> Compiler<'a> {
    fn file(mut self) -> Result<StyleFile> {
        let mut class = None;
        let mut attributes = self.reader.take_attributes();
        // The version decides which other attributes exist.
        if let Some(a) = attributes.iter().find(|a| a.name == "version") {
            self.style.csl_m = word(a, |version| match version {
                "1.1mlz1" => Some(true),
                _ => version.starts_with("1.0").then_some(false),
            })?;
        }
        for a in &mut attributes {
            match a.name {
                "class" => class = Some(word(a, StyleClass::parse)?),
                // Unusable codes occur in practice. They select no locale.
                "default-locale" => self.style.default_locale = Lang::parse(&a.value),
                _ => {
                    if !self
                        .style
                        .name_options
                        .read_inherited(a, &mut self.strings)?
                    {
                        self.style.options.read(a)?;
                        self.csl_m_option(a)?;
                    }
                }
            }
        }
        self.reader.recycle(attributes);

        let mut parent = None;
        let mut has_citation = false;
        loop {
            let event = self.reader.next()?;
            let offset = self.reader.offset();
            match event {
                Event::Start("info") => parent = self.info()?,
                Event::Start("locale") => self.style.locales.push(Locale::read(&mut self.reader)?),
                Event::Start("macro") => self.macro_definition()?,
                Event::Start(name @ "citation") if has_citation => {
                    return Err(self.reader.unexpected(name));
                }
                Event::Start("citation") => {
                    has_citation = true;
                    self.style.citation = self.section(false)?;
                }
                Event::Start("bibliography") if self.style.bibliography.is_none() => {
                    let section = self.section(true)?;
                    self.style.bibliography = Some(section);
                }
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => return Err(Error::invalid(offset, "unexpected text")),
                Event::End | Event::Eof => break,
            }
        }
        self.reader.next()?;
        if let (false, Some(parent)) = (has_citation, parent) {
            return Ok(StyleFile::Dependent(DependentStyle {
                id: self.style.id,
                title: self.style.title,
                parent,
                default_locale: self.style.default_locale,
            }));
        }
        if !has_citation && !(self.style.csl_m && self.style.law_module.is_some()) {
            return Err(Error::invalid(
                0,
                "the style has neither a citation nor a parent style",
            ));
        }
        self.style.class = class.ok_or_else(|| Error::invalid(0, "the style has no class"))?;
        self.finish()
    }

    fn finish(mut self) -> Result<StyleFile> {
        self.check_macros()?;
        let mut style = self.style;
        let inherited = |section: Option<&Section>| {
            section.map_or(style.name_options, |s| {
                s.name_options.or(&style.name_options)
            })
        };
        let levels = [
            inherited(Some(&style.citation)),
            inherited(style.bibliography.as_ref()),
        ];
        for names in &mut style.names {
            let [own, _] = names.options;
            names.options = levels.map(|level| own.or(&level));
        }
        style.strings = self.strings.finish();
        style.nodes.shrink_to_fit();
        style.macros.shrink_to_fit();
        style.tests.shrink_to_fit();
        style.names.shrink_to_fit();
        style.dates.shrink_to_fit();
        style.date_parts.shrink_to_fit();
        Ok(StyleFile::Independent(Box::new(style)))
    }

    fn csl_m_option(&mut self, a: &mut Attribute<'a>) -> Result<()> {
        if self.style.csl_m {
            self.style.csl_m_options.read(a, &mut self.strings)?;
        }
        Ok(())
    }

    /// Notes a problem that does not keep the style from working.
    fn warn(&mut self, offset: usize, message: String) {
        warn(&mut self.style.warnings, offset, message);
    }

    /// Reads the metadata. Returns the parent of a dependent style.
    fn info(&mut self) -> Result<Option<String>> {
        let mut parent = None;
        loop {
            match self.reader.next()? {
                Event::Start("id") => self.style.id = self.reader.text()?.trim().to_owned(),
                Event::Start("title") => self.style.title = self.reader.text()?.trim().to_owned(),
                Event::Start("link") => {
                    let get = |name| self.reader.attributes().iter().find(|a| a.name == name);
                    if get("rel").is_some_and(|rel| rel.value.trim() == "independent-parent") {
                        parent = get("href").map(|href| href.value.trim().to_owned());
                    }
                    self.reader.skip()?;
                }
                Event::Start("law-module") => {
                    let mut attributes = self.reader.take_attributes();
                    let types = attributes.iter_mut().find(|a| a.name == "types");
                    self.style.law_module =
                        Some(types.map(|a| add(a, &mut self.strings)).unwrap_or_default());
                    self.reader.recycle(attributes);
                    self.reader.skip()?;
                }
                Event::Start(_) => self.reader.skip()?,
                Event::Text(_) => {}
                Event::End | Event::Eof => return Ok(parent),
            }
        }
    }

    /// Reads `cs:citation` or `cs:bibliography`.
    fn section(&mut self, is_bibliography: bool) -> Result<Section> {
        let mut section = Section::default();
        let start = self.reader.offset();
        let mut attributes = self.reader.take_attributes();
        for a in &mut attributes {
            if section.name_options.read_inherited(a, &mut self.strings)? {
                continue;
            }
            if is_bibliography {
                self.style.bibliography_options.read(a, &mut self.strings)?;
                self.csl_m_option(a)?;
            } else {
                self.style.citation_options.read(a, &mut self.strings)?;
            }
        }
        self.reader.recycle(attributes);
        loop {
            match self.reader.next()? {
                Event::Start("sort") if section.sort.is_empty() => {
                    section.sort = self.sort_keys()?;
                }
                // The layout for all languages comes last.
                Event::Start("layout")
                    if section.layouts.last().is_none_or(|l| l.languages.is_some()) =>
                {
                    let layout = self.layout()?;
                    if is_bibliography {
                        self.remove_nested_display(layout.nodes.clone());
                    } else {
                        self.remove_display(layout.nodes.clone());
                    }
                    section.layouts.push(layout);
                }
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => break,
            }
        }
        if section.layouts.last().is_none_or(|l| l.languages.is_some()) {
            return Err(Error::invalid(
                start,
                "the element has no layout for all languages",
            ));
        }
        Ok(section)
    }

    /// Reads the content of `cs:sort` including its end.
    fn sort_keys(&mut self) -> Result<Vec<SortKey>> {
        let mut keys = Vec::new();
        loop {
            match self.reader.next()? {
                Event::Start("key") => {}
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => return Ok(keys),
            }
            let offset = self.reader.offset();
            let mut attributes = self.reader.take_attributes();
            let mut by = None;
            let mut key = SortKey {
                by: SortBy::Unknown,
                descending: false,
                names_min: None,
                names_use_first: None,
                names_use_last: None,
            };
            for a in &mut attributes {
                match a.name {
                    "variable" => {
                        by = Some(
                            self.variable(a.value.trim(), a.offset)
                                .map_or(SortBy::Unknown, SortBy::Variable),
                        )
                    }
                    "macro" => {
                        by = Some(SortBy::Macro(
                            self.call(std::mem::take(&mut a.value), a.offset),
                        ))
                    }
                    "sort" => {
                        key.descending = word(a, |order| match order {
                            "ascending" => Some(false),
                            "descending" => Some(true),
                            _ => None,
                        })?;
                    }
                    "names-min" => key.names_min = Some(count(a)?),
                    "names-use-first" => key.names_use_first = Some(count(a)?),
                    "names-use-last" => key.names_use_last = Some(flag(a)?),
                    _ => {}
                }
            }
            self.reader.recycle(attributes);
            key.by = by.ok_or_else(|| {
                Error::invalid(offset, "a sort key has neither a variable nor a macro")
            })?;
            keys.push(key);
            self.reader.skip()?;
        }
    }

    fn layout(&mut self) -> Result<Layout> {
        let mut layout = Layout {
            languages: None,
            nodes: 0..0,
            delimiter: Sym::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
            format: Format::default(),
        };
        let mut attributes = self.reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "locale" if self.style.csl_m => {
                    let warnings = &mut self.style.warnings;
                    let list = self.style.languages.add(&a.value, |code| {
                        let message = format!("unknown language {}", quote(code));
                        warn(warnings, a.offset, message);
                    });
                    let error = || Error::invalid(a.offset, "the style has too many languages");
                    layout.languages = Some(list.ok_or_else(error)?);
                }
                "delimiter" => layout.delimiter = add(a, &mut self.strings),
                "prefix" => layout.prefix = add(a, &mut self.strings),
                "suffix" => layout.suffix = add(a, &mut self.strings),
                _ => _ = layout.format.read(a)?,
            }
        }
        self.reader.recycle(attributes);
        layout.nodes = self.elements()?;
        Ok(layout)
    }

    /// Leaves `display` only on the outermost elements of a layout. They split
    /// an entry into blocks, and a block within a line of text makes no sense.
    fn remove_nested_display(&mut self, layout: Range<u32>) {
        let mut index = layout.start;
        while index < layout.end {
            let Some(node) = self.style.nodes.get(index as usize) else {
                return;
            };
            let end = node.end.max(index + 1);
            index += 1;
            if !matches!(node.kind, Kind::Choose | Kind::Branch(_)) {
                self.remove_display(index..end);
                index = end;
            }
        }
    }

    fn remove_display(&mut self, nodes: Range<u32>) {
        let nodes = nodes.start as usize..nodes.end as usize;
        for node in self.style.nodes.get_mut(nodes).unwrap_or_default() {
            node.format.display = None;
        }
    }

    /// The index of a macro, which may be defined later.
    fn macro_index(&mut self, name: Cow<'a, str>) -> u32 {
        if let Some(&index) = self.macros.get(&name) {
            return index;
        }
        let index = self.style.macros.len() as u32;
        let sym = self.strings.add(name.clone());
        self.style.macros.push(Macro {
            name: sym,
            nodes: None,
        });
        self.macros.insert(name, index);
        index
    }

    fn macro_definition(&mut self) -> Result<()> {
        let offset = self.reader.offset();
        let mut attributes = self.reader.take_attributes();
        let name = attributes
            .iter_mut()
            .find(|a| a.name == "name")
            .map(|a| std::mem::take(&mut a.value));
        self.reader.recycle(attributes);
        let name = name.ok_or_else(|| Error::invalid(offset, "a macro has no name"))?;
        let index = self.macro_index(name.clone());
        let get = |style: &mut Style| {
            style
                .macros
                .get_mut(index as usize)
                .map(|m| m.nodes.is_some())
        };
        if get(&mut self.style) == Some(true) {
            let message = format!("macro {} is defined more than once", quote(&name));
            if !self.style.csl_m {
                return Err(Error::invalid(offset, message));
            }
            // Published CSL-M styles do this. citeproc-js uses the first one.
            self.warn(offset, message);
            return self.reader.skip();
        }
        self.current_macro = Some(index);
        let nodes = self.elements()?;
        self.current_macro = None;
        self.remove_display(nodes.clone());
        if let Some(definition) = self.style.macros.get_mut(index as usize) {
            definition.nodes = Some(nodes);
        }
        Ok(())
    }

    fn call(&mut self, name: Cow<'a, str>, offset: usize) -> u32 {
        let callee = self.macro_index(name);
        self.calls.push(Call {
            caller: self.current_macro,
            callee,
            offset,
        });
        callee
    }

    /// Refuses undefined macros, circular calls and deeply nested calls.
    fn check_macros(&mut self) -> Result<()> {
        let count = self.style.macros.len();
        let calls = std::mem::take(&mut self.calls);
        for call in &calls {
            let callee = self.style.macros.get(call.callee as usize);
            if let Some(Macro { name, nodes: None }) = callee {
                let message = format!("macro {} is not defined", quote(self.strings.get(*name)));
                if !self.style.csl_m {
                    return Err(Error::invalid(call.offset, message));
                }
                self.warn(call.offset, message);
            }
        }
        // Visits a macro once all of its callers were visited. The macros of
        // a circle always wait for each other and are left over.
        let mut callees = vec![Vec::new(); count];
        let mut waiting = vec![0_u32; count];
        for call in &calls {
            if let (Some(caller), Some(callee)) =
                (call.caller, waiting.get_mut(call.callee as usize))
            {
                *callee += 1;
                if let Some(list) = callees.get_mut(caller as usize) {
                    list.push(call.callee);
                }
            }
        }
        let mut ready: Vec<u32> = (0..count as u32)
            .filter(|&i| waiting.get(i as usize) == Some(&0))
            .collect();
        let mut depths = vec![1_usize; count];
        while let Some(caller) = ready.pop() {
            let depth = depths.get(caller as usize).map_or(1, |d| d + 1);
            for &callee in callees.get(caller as usize).into_iter().flatten() {
                let callee_index = callee as usize;
                if let (Some(waiting), Some(known)) =
                    (waiting.get_mut(callee_index), depths.get_mut(callee_index))
                {
                    *known = depth.max(*known);
                    *waiting -= 1;
                    if *waiting == 0 {
                        ready.push(callee);
                    }
                }
            }
        }
        let is = |macros: &dyn Fn(usize) -> bool, call: &Call| macros(call.callee as usize);
        let circular = |i: usize| waiting.get(i).is_some_and(|&w| w > 0);
        if let Some(call) = calls.iter().find(|c| is(&circular, c)) {
            return Err(Error::invalid(
                call.offset,
                "macros call each other in a circle",
            ));
        }
        let deep = |i: usize| depths.get(i).is_some_and(|&d| d > self.max_macro_depth);
        if let Some(call) = calls.iter().find(|c| is(&deep, c)) {
            let message = format!("more than {} nested macro calls", self.max_macro_depth);
            return Err(Error::limit(call.offset, message));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
