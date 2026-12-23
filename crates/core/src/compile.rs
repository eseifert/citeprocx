//! Turns the XML of a style into its compiled form.

use crate::date_format::add;
use crate::error::{Error, Limits, Result, quote};
use crate::format::{Format, flag, word};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::names::NameOptions;
use crate::strings::{Interner, Strings, Sym};
use crate::style::{
    DependentStyle, Kind, Layout, Node, NumberForm, Plural, Section, Style, StyleClass, StyleFile,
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
        name_options: NameOptions::default(),
        strings: Strings::default(),
        nodes: Vec::new(),
        citation: Section::default(),
        bibliography: None,
        locales: Vec::new(),
        warnings: Vec::new(),
    };
    Compiler {
        reader,
        strings: Interner::default(),
        style,
    }
    .file()
}

struct Compiler<'a> {
    reader: Reader<'a>,
    strings: Interner<'a>,
    style: Style,
}

/// What an open element may contain.
#[derive(Clone, Copy, PartialEq)]
enum Content {
    /// Any rendering element.
    Elements,
    /// The branches of `cs:choose`.
    Branches { first: bool, closed: bool },
}

struct Open {
    content: Content,
    node: Option<u32>,
}

impl<'a> Compiler<'a> {
    fn file(mut self) -> Result<StyleFile> {
        let mut class = None;
        let mut attributes = self.reader.take_attributes();
        for a in &mut attributes {
            match a.name {
                "class" => class = Some(word(a, StyleClass::parse)?),
                // Unusable codes occur in practice. They select no locale.
                "default-locale" => self.style.default_locale = Lang::parse(&a.value),
                "version" => {
                    self.style.csl_m = word(a, |version| match version {
                        "1.1mlz1" => Some(true),
                        _ => version.starts_with("1.0").then_some(false),
                    })?;
                }
                _ => {
                    _ = self
                        .style
                        .name_options
                        .read_inherited(a, &mut self.strings)?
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
                Event::Start(name @ "citation") if has_citation => {
                    return Err(self.reader.unexpected(name));
                }
                Event::Start("citation") => {
                    has_citation = true;
                    self.style.citation = self.section()?;
                }
                Event::Start("bibliography") if self.style.bibliography.is_none() => {
                    let section = self.section()?;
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
        if !has_citation {
            return Err(Error::invalid(
                0,
                "the style has neither a citation nor a parent style",
            ));
        }
        self.style.class = class.ok_or_else(|| Error::invalid(0, "the style has no class"))?;
        self.finish()
    }

    fn finish(self) -> Result<StyleFile> {
        let mut style = self.style;
        style.strings = self.strings.finish();
        style.nodes.shrink_to_fit();
        Ok(StyleFile::Independent(Box::new(style)))
    }

    /// Notes a problem that does not keep the style from working.
    fn warn(&mut self, offset: usize, message: String) {
        if self.style.warnings.len() < MAX_WARNINGS {
            self.style.warnings.push(Error::invalid(offset, message));
        }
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
                Event::Start(_) => self.reader.skip()?,
                Event::Text(_) => {}
                Event::End | Event::Eof => return Ok(parent),
            }
        }
    }

    /// Reads `cs:citation` or `cs:bibliography`.
    fn section(&mut self) -> Result<Section> {
        let mut section = Section::default();
        let start = self.reader.offset();
        loop {
            match self.reader.next()? {
                Event::Start("layout") if section.layouts.is_empty() => {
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
        if section.layouts.is_empty() {
            return Err(Error::invalid(start, "the element has no layout"));
        }
        Ok(section)
    }

    fn layout(&mut self) -> Result<Layout> {
        let mut layout = Layout {
            nodes: 0..0,
            delimiter: Sym::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
            format: Format::default(),
        };
        let mut attributes = self.reader.take_attributes();
        for a in &mut attributes {
            match a.name {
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
                    if top.content
                        == (Content::Branches {
                            first: true,
                            closed: false,
                        })
                    {
                        return Err(Error::invalid(offset, "cs:choose has no branch"));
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
            let content = match &mut top.content {
                Content::Elements => self.element(name)?,
                Content::Branches { first, closed } => {
                    let allowed = match name {
                        "if" => *first,
                        "else-if" | "else" => !*first && !*closed,
                        _ => false,
                    };
                    if !allowed {
                        return Err(self.reader.unexpected(name));
                    }
                    *first = false;
                    *closed = name == "else";
                    self.push(Kind::Branch, Format::default());
                    Some(Content::Elements)
                }
            };
            match content {
                Some(content) => {
                    let node = (self.style.nodes.len() as u32).checked_sub(1);
                    open.push(Open { content, node });
                }
                None => self.reader.skip()?,
            }
        }
        Ok(start..self.style.nodes.len() as u32)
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

    /// Reads the start tag of a rendering element and adds its node. Returns
    /// what the element may contain, or `None` if it has no content.
    fn element(&mut self, name: &'a str) -> Result<Option<Content>> {
        let offset = self.reader.offset();
        let mut attributes = self.reader.take_attributes();
        let mut node = Node {
            kind: Kind::Unknown,
            end: 0,
            format: Format::default(),
            prefix: Sym::default(),
            suffix: Sym::default(),
        };
        let mut content = None;
        node.kind = match name {
            "text" => self.text(&mut attributes, offset)?,
            "number" => self.number(&attributes, offset)?,
            "label" => self.label(&attributes, offset)?,
            "group" => {
                content = Some(Content::Elements);
                let delimiter = attributes.iter_mut().find(|a| a.name == "delimiter");
                Kind::Group {
                    delimiter: delimiter
                        .map(|a| add(a, &mut self.strings))
                        .unwrap_or_default(),
                }
            }
            "choose" => {
                content = Some(Content::Branches {
                    first: true,
                    closed: false,
                });
                Kind::Choose
            }
            _ => return Err(self.reader.unexpected(name)),
        };
        for a in &mut attributes {
            match a.name {
                "prefix" => node.prefix = add(a, &mut self.strings),
                "suffix" => node.suffix = add(a, &mut self.strings),
                _ => _ = node.format.read(a)?,
            }
        }
        self.reader.recycle(attributes);
        self.push_node(node);
        Ok(content)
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

    fn text(&mut self, attributes: &mut [Attribute<'a>], offset: usize) -> Result<Kind> {
        let mut form = TermForm::Long;
        let mut plural = false;
        let mut source = None;
        for (i, a) in attributes.iter().enumerate() {
            match a.name {
                "variable" | "term" | "value" => {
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
