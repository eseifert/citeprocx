//! Compiles rendering elements.

use crate::condition::{self, Condition, CslM, Match, Test};
use crate::csl_m::{Extra, Institution};
use crate::date_format::{Date, DateForm, DatePart, DateParts, add};
use crate::error::{Error, Result, quote};
use crate::format::{Format, flag, word};
use crate::names::{Affixed, And, NameLabel, Names};
use crate::strings::Sym;
use crate::style::{Kind, Node, NumberForm, Plural};
use crate::vocab::{Term, TermForm, Variable, VariableKind};
use crate::xml::{Attribute, Event};

use super::{Compiler, warn};

/// What an open element may contain.
#[derive(Clone, Copy, PartialEq)]
enum Content {
    /// Any rendering element.
    Elements { outer: Option<Outer> },
    /// The branches of `cs:choose`.
    Branches {
        outer: Option<Outer>,
        first: bool,
        closed: bool,
    },
    /// The parts of `cs:names`.
    Names {
        index: u32,
        outer: Option<Outer>,
        bare: bool,
    },
}

/// The `cs:names` around the `cs:substitute` in which an element stands.
#[derive(Clone, Copy, PartialEq)]
struct Outer {
    names: u32,
    node: u32,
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
    /// Reads the content of the current element including its end and returns
    /// the range of its nodes. Open elements are kept in a list instead of
    /// recursing, so nesting cannot exhaust the stack.
    pub(super) fn elements(&mut self) -> Result<std::ops::Range<u32>> {
        let start = self.style.nodes.len() as u32;
        let mut open = vec![Open {
            content: Content::Elements { outer: None },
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
                            let others = self.style.names.get(outer.names as usize).copied();
                            let names = self.style.names.get_mut(index as usize);
                            if let (Some(names), Some(others)) = (names, others) {
                                names.inherit(&others, outer.node);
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
                Content::Elements { outer } => {
                    let outer = *outer;
                    self.element(name, outer)?
                }
                Content::Names { index, bare, .. } => {
                    *bare = false;
                    let outer = Outer {
                        names: *index,
                        node: top.node.unwrap_or_default(),
                    };
                    self.names_child(name, outer)?
                }
                Content::Branches {
                    outer,
                    first,
                    closed,
                } => {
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
                    let outer = *outer;
                    let condition = if name == "else" {
                        None
                    } else {
                        Some(self.branch_condition()?)
                    };
                    self.push(Kind::Branch(condition), Format::default());
                    Step::Open(Content::Elements { outer })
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
    /// is set within `cs:substitute`.
    fn element(&mut self, name: &'a str, outer: Option<Outer>) -> Result<Step> {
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
                step = Step::Open(Content::Elements { outer });
                let delimiter = attributes.iter_mut().find(|a| a.name == "delimiter");
                Kind::Group {
                    delimiter: delimiter
                        .map(|a| add(a, &mut self.strings))
                        .unwrap_or_default(),
                }
            }
            "choose" => {
                step = Step::Open(Content::Branches {
                    outer,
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
                step = Step::Open(Content::Elements { outer });
                Kind::Alternative
            }
            "alternative-text" if self.style.csl_m => Kind::AlternativeText,
            _ => return Err(self.reader.unexpected(name)),
        };
        for a in &mut attributes {
            match a.name {
                "prefix" => node.prefix = add(a, &mut self.strings),
                "suffix" => node.suffix = add(a, &mut self.strings),
                "and" if self.style.csl_m && matches!(node.kind, Kind::Group { .. }) => {
                    let and = Extra::SubgroupAnd(word(a, And::parse)?);
                    self.style.extras.push((self.style.nodes.len() as u32, and));
                }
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
        let csl_m = CslM {
            strings: &mut self.strings,
            languages: &mut self.style.languages,
        };
        condition::read(
            self.reader.attributes(),
            offset,
            &mut self.style.tests,
            self.style.csl_m.then_some(csl_m),
            |offset, message| {
                warn(warnings, offset, message);
            },
        )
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
                    let name = a.value.trim();
                    if !self.style.locales.iter().any(|l| l.has_own_term(name)) {
                        self.warn(a.offset, format!("unknown term {}", quote(name)));
                    }
                    let name = self.strings.add(name.to_owned());
                    Kind::OwnTerm { name, form, plural }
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
        let mut form = None;
        let mut plural = Plural::Contextual;
        for a in attributes {
            match a.name {
                "form" => form = Some(word(a, TermForm::parse)?),
                "plural" => plural = word(a, Plural::parse)?,
                _ => {}
            }
        }
        let variable = self.required_variable(attributes, offset)?;
        Ok(variable.map_or(Kind::Unknown, |variable| Kind::Label {
            variable,
            form: form.unwrap_or(TermForm::Long),
            has_form: form.is_some(),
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

    /// Finds a variable. Unknown ones may come from a newer version of CSL
    /// and count as never set.
    pub(super) fn variable(&mut self, name: &str, offset: usize) -> Option<Variable> {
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

    /// Reads the attributes of `cs:names`.
    fn names(&mut self, attributes: &mut [Attribute<'a>], offset: usize) -> Result<u32> {
        let first = self.style.name_variables.len() as u32;
        let Some(a) = attributes.iter().find(|a| a.name == "variable") else {
            return Err(Error::invalid(offset, "cs:names has no variable"));
        };
        for name in a.value.split_ascii_whitespace() {
            if let Some(variable) = self.variable(name, a.offset) {
                let kind = self.kind(variable);
                // CSL-M takes a text for the name of an institution.
                let is_text = self.style.csl_m && kind != VariableKind::Date;
                if kind == VariableKind::Names || is_text {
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

    /// Reads a child of `cs:names`.
    fn names_child(&mut self, name: &str, outer: Outer) -> Result<Step> {
        let index = outer.names;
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
                return Ok(Step::Open(Content::Elements { outer: Some(outer) }));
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
}
