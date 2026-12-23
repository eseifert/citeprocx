//! Turns the XML of a style into its compiled form.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::condition::{self, Condition, Match, Test};
use crate::csl_m::{self, Extra, Institution};
use crate::date_format::{Date, DateForm, DatePart, DateParts, add};
use crate::error::{Error, Limits, Result, quote};
use crate::format::{Format, count, flag, word};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::names::{Affixed, NameLabel, NameOptions, Names};
use crate::options::{BibliographyOptions, CitationOptions, SortBy, SortKey, StyleOptions};
use crate::strings::{Interner, Strings, Sym};
use crate::style::{
    DependentStyle, Kind, Layout, Macro, Node, NumberForm, Plural, Section, Style, StyleClass,
    StyleFile,
};
use crate::vocab::{Term, TermForm, Variable, VariableKind};
use crate::xml::{Attribute, Event, Reader};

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

/// What an open element may contain.
#[derive(Clone, Copy, PartialEq)]
enum Content {
    /// Any rendering element.
    Elements,
    /// The branches of `cs:choose`.
    Branches { first: bool, closed: bool },
    /// The parts of `cs:names`.
    Names {
        index: u32,
        /// The names around the `cs:substitute` that this element stands in.
        outer: Option<u32>,
        bare: bool,
    },
    /// Rendering elements that can replace the names with this index.
    Substitute(u32),
}

/// What is left to do after the start of an element was read.
enum Step {
    /// Read the content.
    Open(Content),
    /// Skip the content.
    Skip,
    /// Nothing, the content was read as well.
    Done,
}

struct Open {
    content: Content,
    node: Option<u32>,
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
                    if section.layouts.last().is_none_or(|l| !l.locales.is_empty()) =>
                {
                    let layout = self.layout()?;
                    section.layouts.push(layout);
                }
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => break,
            }
        }
        if section.layouts.last().is_none_or(|l| !l.locales.is_empty()) {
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
            locales: Sym::default(),
            nodes: 0..0,
            delimiter: Sym::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
            format: Format::default(),
        };
        let mut attributes = self.reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "locale" if self.style.csl_m => layout.locales = add(a, &mut self.strings),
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

    /// Reads the content of the current element including its end and returns
    /// the range of its nodes. Open elements are kept in a list instead of
    /// recursing, so nesting cannot exhaust the stack.
    fn elements(&mut self) -> Result<std::ops::Range<u32>> {
        let start = self.style.nodes.len() as u32;
        let mut open = vec![Open {
            content: Content::Elements,
            node: None,
        }];
        while let Some(top) = open.last_mut() {
            let event = self.reader.next()?;
            let offset = self.reader.offset();
            let name = match event {
                Event::Start(name) => name,
                Event::Text(_) => return Err(Error::invalid(offset, "unexpected text")),
                Event::End | Event::Eof => {
                    match top.content {
                        Content::Branches { first: true, .. } => {
                            return Err(Error::invalid(offset, "cs:choose has no branch"));
                        }
                        Content::Names {
                            index,
                            outer: Some(outer),
                            bare: true,
                        } => {
                            let outer = self.style.names.get(outer as usize).copied();
                            let names = self.style.names.get_mut(index as usize);
                            if let (Some(names), Some(outer)) = (names, outer) {
                                names.inherit(&outer);
                            }
                        }
                        _ => {}
                    }
                    let end = self.style.nodes.len() as u32;
                    if let Some(node) = top.node.and_then(|i| self.style.nodes.get_mut(i as usize))
                    {
                        node.end = end;
                    }
                    open.pop();
                    continue;
                }
            };
            let step = match &mut top.content {
                Content::Elements => self.element(name, None)?,
                Content::Substitute(names) => {
                    let names = *names;
                    self.element(name, Some(names))?
                }
                Content::Names { index, bare, .. } => {
                    *bare = false;
                    let index = *index;
                    self.names_child(name, index)?
                }
                Content::Branches { first, closed } => {
                    let allowed = match name {
                        "if" if self.style.csl_m => !*closed,
                        "if" => *first,
                        "else-if" | "else" => !*first && !*closed,
                        _ => false,
                    };
                    if !allowed {
                        return Err(self.reader.unexpected(name));
                    }
                    if name == "if" && !*first {
                        // A published style does this. citeproc-js reads it so.
                        self.warn(offset, "a second cs:if counts as cs:else-if".to_owned());
                    }
                    *first = false;
                    *closed = name == "else";
                    let condition = if name == "else" {
                        None
                    } else {
                        Some(self.branch_condition()?)
                    };
                    self.push(Kind::Branch(condition), Format::default());
                    Step::Open(Content::Elements)
                }
            };
            match step {
                Step::Open(content) => {
                    let node = (self.style.nodes.len() as u32).checked_sub(1);
                    open.push(Open { content, node });
                }
                Step::Skip => self.reader.skip()?,
                Step::Done => {}
            }
        }
        Ok(start..self.style.nodes.len() as u32)
    }

    /// Reads the conditions of a branch. In CSL-M they can also stand in a
    /// child element, which must come first.
    fn branch_condition(&mut self) -> Result<Condition> {
        let has_tests = self.reader.attributes().iter().any(|a| a.name != "match");
        if has_tests || !self.style.csl_m {
            return self.condition();
        }
        match self.reader.next()? {
            Event::Start("conditions") => {}
            _ => {
                return Err(Error::invalid(
                    self.reader.offset(),
                    "the branch has no condition",
                ));
            }
        }
        let matches = match self.reader.attributes().iter().find(|a| a.name == "match") {
            Some(a) => word(a, Match::parse)?,
            None => Match::All,
        };
        let mut nested = Vec::new();
        loop {
            match self.reader.next()? {
                Event::Start("condition") => nested.push(Test::Nested(self.condition()?)),
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => break,
            }
            self.reader.skip()?;
        }
        if nested.is_empty() {
            return Err(Error::invalid(
                self.reader.offset(),
                "cs:conditions is empty",
            ));
        }
        let first = self.style.tests.len() as u32;
        let count = nested.len() as u32;
        self.style.tests.append(&mut nested);
        Ok(Condition {
            matches,
            first,
            count,
        })
    }

    /// Reads the conditions of the element that was just opened.
    fn condition(&mut self) -> Result<Condition> {
        let offset = self.reader.offset();
        let warnings = &mut self.style.warnings;
        condition::read(
            self.reader.attributes(),
            offset,
            &mut self.style.tests,
            self.style.csl_m.then_some(&mut self.strings),
            |offset, message| {
                warn(warnings, offset, message);
            },
        )
    }

    fn push(&mut self, kind: Kind, format: Format) {
        self.push_node(Node {
            kind,
            end: 0,
            format,
            prefix: Sym::default(),
            suffix: Sym::default(),
        });
    }

    /// Adds a node without children. If it is a container, `elements` corrects
    /// the end later.
    fn push_node(&mut self, mut node: Node) {
        node.end = self.style.nodes.len() as u32 + 1;
        self.style.nodes.push(node);
    }

    /// Reads the start tag of a rendering element and adds its node. `outer`
    /// is set for the direct children of `cs:substitute`.
    fn element(&mut self, name: &'a str, outer: Option<u32>) -> Result<Step> {
        let offset = self.reader.offset();
        let mut attributes = self.reader.take_attributes();
        let mut node = Node {
            kind: Kind::Unknown,
            end: 0,
            format: Format::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
        };
        let mut step = Step::Skip;
        node.kind = match name {
            "text" => self.text(&mut attributes, offset)?,
            "number" => self.number(&attributes, offset)?,
            "label" => self.label(&attributes, offset)?,
            "group" => {
                step = Step::Open(Content::Elements);
                let delimiter = attributes.iter_mut().find(|a| a.name == "delimiter");
                Kind::Group {
                    delimiter: delimiter
                        .map(|a| add(a, &mut self.strings))
                        .unwrap_or_default(),
                }
            }
            "choose" => {
                step = Step::Open(Content::Branches {
                    first: true,
                    closed: false,
                });
                Kind::Choose
            }
            "names" => {
                let index = self.names(&mut attributes, offset)?;
                step = Step::Open(Content::Names {
                    index,
                    outer,
                    bare: true,
                });
                Kind::Names(index)
            }
            "date" => {
                step = Step::Done;
                self.date(&mut attributes, offset)?
            }
            "alternative" if self.style.csl_m => {
                step = Step::Open(Content::Elements);
                Kind::Alternative
            }
            "alternative-text" if self.style.csl_m => Kind::AlternativeText,
            _ => return Err(self.reader.unexpected(name)),
        };
        for a in &mut attributes {
            match a.name {
                "prefix" => node.prefix = add(a, &mut self.strings),
                "suffix" => node.suffix = add(a, &mut self.strings),
                _ if node.format.read(a)? => {}
                _ => {
                    if let Some(extra) = self.extra(a)? {
                        self.style
                            .extras
                            .push((self.style.nodes.len() as u32, extra));
                    }
                }
            }
        }
        self.reader.recycle(attributes);
        self.push_node(node);
        if matches!(step, Step::Done) {
            self.date_parts()?;
        }
        Ok(step)
    }

    /// Reads an attribute that only CSL-M has.
    fn extra(&mut self, a: &mut Attribute<'a>) -> Result<Option<Extra>> {
        if self.style.csl_m {
            Extra::read(a, &mut self.strings)
        } else {
            Ok(None)
        }
    }

    /// Finds a variable. Unknown ones may come from a newer version of CSL
    /// and count as never set.
    fn variable(&mut self, name: &str, offset: usize) -> Option<Variable> {
        let variable = Variable::parse(name);
        if variable.is_none() {
            self.warn(offset, format!("unknown variable {}", quote(name)));
        }
        variable
    }

    /// In CSL-M, `authority` holds names.
    fn kind(&self, variable: Variable) -> VariableKind {
        match variable {
            Variable::Authority if self.style.csl_m => VariableKind::Names,
            _ => variable.kind(),
        }
    }

    fn text(&mut self, attributes: &mut [Attribute<'a>], offset: usize) -> Result<Kind> {
        let mut form = TermForm::Long;
        let mut plural = false;
        let mut source = None;
        for (i, a) in attributes.iter().enumerate() {
            match a.name {
                "variable" | "macro" | "term" | "value" => {
                    if source.replace(i).is_some() {
                        return Err(Error::invalid(a.offset, "cs:text has more than one source"));
                    }
                }
                "form" => form = word(a, TermForm::parse)?,
                "plural" => plural = flag(a)?,
                _ => {}
            }
        }
        let Some(a) = source.and_then(|i| attributes.get_mut(i)) else {
            return Err(Error::invalid(offset, "cs:text has no source"));
        };
        Ok(match a.name {
            "value" => Kind::Value(add(a, &mut self.strings)),
            "macro" => {
                let name = std::mem::take(&mut a.value);
                Kind::Macro(self.call(name, a.offset))
            }
            "term" => match Term::parse(a.value.trim()).or_else(|| Term::locator(a.value.trim())) {
                Some(term) => Kind::Term { term, form, plural },
                None => {
                    self.warn(a.offset, format!("unknown term {}", quote(&a.value)));
                    Kind::Unknown
                }
            },
            _ => match self.variable(a.value.trim(), a.offset) {
                Some(variable) => {
                    if matches!(variable.kind(), VariableKind::Date | VariableKind::Names) {
                        self.warn(
                            a.offset,
                            format!("cs:text cannot render {}", quote(&a.value)),
                        );
                    }
                    Kind::Variable {
                        variable,
                        short: form == TermForm::Short,
                    }
                }
                None => Kind::Unknown,
            },
        })
    }

    fn number(&mut self, attributes: &[Attribute<'a>], offset: usize) -> Result<Kind> {
        let mut form = NumberForm::Numeric;
        for a in attributes {
            if a.name == "form" {
                form = word(a, NumberForm::parse)?;
            }
        }
        let variable = self.required_variable(attributes, offset)?;
        Ok(variable.map_or(Kind::Unknown, |variable| Kind::Number { variable, form }))
    }

    fn label(&mut self, attributes: &[Attribute<'a>], offset: usize) -> Result<Kind> {
        let mut form = TermForm::Long;
        let mut plural = Plural::Contextual;
        for a in attributes {
            match a.name {
                "form" => form = word(a, TermForm::parse)?,
                "plural" => plural = word(a, Plural::parse)?,
                _ => {}
            }
        }
        let variable = self.required_variable(attributes, offset)?;
        Ok(variable.map_or(Kind::Unknown, |variable| Kind::Label {
            variable,
            form,
            plural,
        }))
    }

    /// Reads the attributes of `cs:names`.
    fn names(&mut self, attributes: &mut [Attribute<'a>], offset: usize) -> Result<u32> {
        let first = self.style.name_variables.len() as u32;
        let Some(a) = attributes.iter().find(|a| a.name == "variable") else {
            return Err(Error::invalid(offset, "cs:names has no variable"));
        };
        for name in a.value.split_ascii_whitespace() {
            if let Some(variable) = self.variable(name, a.offset) {
                if self.kind(variable) == VariableKind::Names {
                    self.style.name_variables.push(variable);
                } else {
                    self.warn(a.offset, format!("cs:names cannot render {}", quote(name)));
                }
            }
        }
        let count = self.style.name_variables.len() as u32 - first;
        let mut names = Names::new(first, count);
        if let Some(a) = attributes.iter_mut().find(|a| a.name == "delimiter") {
            let [own, _] = &mut names.options;
            own.names_delimiter = Some(add(a, &mut self.strings));
        }
        self.style.names.push(names);
        Ok(self.style.names.len() as u32 - 1)
    }

    /// Reads a child of the `cs:names` with this index.
    fn names_child(&mut self, name: &str, index: u32) -> Result<Step> {
        let mut attributes = self.reader.take_attributes();
        let Some(names) = self.style.names.get_mut(index as usize) else {
            return Ok(Step::Skip);
        };
        match name {
            "name" => {
                let [own, _] = &mut names.options;
                for a in &mut attributes {
                    if !names.name.read(a, &mut self.strings)? {
                        own.read_own(a, &mut self.strings)?;
                    }
                }
                self.reader.recycle(attributes);
                // A label that was read before the name also stands before it.
                names.label_before = names.label_after.take();
                self.name_parts(index)?;
                return Ok(Step::Done);
            }
            "et-al" => {
                for a in &attributes {
                    if a.name == "term" {
                        names.et_al.term = word(a, |term| match term {
                            "et-al" => Some(Term::EtAl),
                            "and others" => Some(Term::AndOthers),
                            _ => None,
                        })?;
                    } else {
                        names.et_al.format.read(a)?;
                    }
                }
            }
            "label" => {
                let mut label = NameLabel {
                    form: TermForm::Long,
                    plural: Plural::Contextual,
                    look: Affixed::default(),
                };
                for a in &mut attributes {
                    match a.name {
                        "form" => label.form = word(a, TermForm::parse)?,
                        "plural" => label.plural = word(a, Plural::parse)?,
                        _ => _ = label.look.read(a, &mut self.strings)?,
                    }
                }
                names.label_after = Some(label);
            }
            "institution" if self.style.csl_m => {
                self.reader.recycle(attributes);
                let institution = Institution::read(&mut self.reader, &mut self.strings)?;
                names.institution = Some(self.style.institutions.len() as u32);
                self.style.institutions.push(institution);
                return Ok(Step::Done);
            }
            "substitute" => {
                self.reader.recycle(attributes);
                self.push(Kind::Substitute, Format::default());
                return Ok(Step::Open(Content::Substitute(index)));
            }
            _ => return Err(self.reader.unexpected(name)),
        }
        self.reader.recycle(attributes);
        Ok(Step::Skip)
    }

    /// Reads the content of `cs:name` including its end.
    fn name_parts(&mut self, index: u32) -> Result<()> {
        loop {
            match self.reader.next()? {
                Event::Start("name-part") => {}
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => return Ok(()),
            }
            let offset = self.reader.offset();
            let mut attributes = self.reader.take_attributes();
            let mut look = Affixed::default();
            let mut name = None;
            for a in &mut attributes {
                if a.name == "name" {
                    name = Some(word(a, |value| {
                        ["family", "given"].iter().position(|n| *n == value)
                    })?);
                } else {
                    look.read(a, &mut self.strings)?;
                }
            }
            self.reader.recycle(attributes);
            if let Some(names) = self.style.names.get_mut(index as usize) {
                match name {
                    Some(0) => names.family = look,
                    Some(_) => names.given = look,
                    None => return Err(Error::invalid(offset, "a name-part has no name")),
                }
            }
            self.reader.skip()?;
        }
    }

    /// Reads the attributes of `cs:date`.
    fn date(&mut self, attributes: &mut [Attribute<'a>], offset: usize) -> Result<Kind> {
        let first_part = self.style.date_parts.len() as u32;
        let mut date = Date {
            form: None,
            shown: DateParts::YearMonthDay,
            delimiter: Sym::default(),
            first_part,
            part_count: 0,
        };
        for a in attributes.iter_mut() {
            match a.name {
                "form" => date.form = Some(word(a, DateForm::parse)?),
                "date-parts" => date.shown = word(a, DateParts::parse)?,
                "delimiter" => date.delimiter = add(a, &mut self.strings),
                _ => {}
            }
        }
        let variable = self.required_variable(attributes, offset)?;
        self.style.dates.push(date);
        let date = self.style.dates.len() as u32 - 1;
        Ok(match variable {
            Some(variable) if variable.kind() == VariableKind::Date => {
                Kind::Date { variable, date }
            }
            Some(variable) => {
                self.warn(
                    offset,
                    format!("cs:date cannot render {}", quote(variable.as_str())),
                );
                Kind::Unknown
            }
            None => Kind::Unknown,
        })
    }

    /// Reads the content of the last `cs:date` including its end.
    fn date_parts(&mut self) -> Result<()> {
        loop {
            match self.reader.next()? {
                Event::Start("date-part") => {
                    let part = DatePart::read(&mut self.reader, &mut self.strings)?;
                    self.style.date_parts.push(part);
                    if let Some(date) = self.style.dates.last_mut() {
                        date.part_count += 1;
                    }
                }
                Event::Start(name) => return Err(self.reader.unexpected(name)),
                Event::Text(_) => {
                    return Err(Error::invalid(self.reader.offset(), "unexpected text"));
                }
                Event::End | Event::Eof => return Ok(()),
            }
        }
    }

    fn required_variable(
        &mut self,
        attributes: &[Attribute<'a>],
        offset: usize,
    ) -> Result<Option<Variable>> {
        match attributes.iter().find(|a| a.name == "variable") {
            Some(a) => Ok(self.variable(a.value.trim(), a.offset)),
            None => Err(Error::invalid(offset, "the element has no variable")),
        }
    }
}

#[cfg(test)]
mod tests;
