//! Finds out what a style asks for, so that nothing is done in vain.

use std::ops::Range;

use crate::condition::{Condition, Position, Test};
use crate::options::SortBy;
use crate::style::{Kind, Section, Style};
use crate::vocab::Variable;

/// What a part of a style can show or test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub citation_number: bool,
    pub year_suffix: bool,
    pub first_note: bool,
    pub locator: bool,
    /// Something depends on whether a cite is the first one of its reference.
    pub position: bool,
    /// CSL-M: something depends on other references from the same container.
    pub container: bool,
    /// Tests for `disambiguate`.
    pub conditions: bool,
    /// CSL-M: something depends on whether a reference has several cites.
    pub backreference: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    pub citation: Facts,
    pub bibliography: Facts,
    pub citation_keys: Facts,
    pub bibliography_keys: Facts,
    /// Years get a suffix without an element for it.
    pub has_implicit_suffix: bool,
    /// CSL-M: cites depend on the ones next to them.
    pub near: bool,
    /// The style removes periods somewhere.
    pub strips_periods: bool,
    /// CSL-M: the style shows references that belong together as a series.
    pub series: bool,
}

impl Needs {
    pub fn of(style: &Style) -> Self {
        let bibliography = style.bibliography.as_ref();
        let citation = layouts(style, &style.citation);
        let entry = bibliography.map_or(Facts::default(), |b| layouts(style, b));
        Needs {
            citation,
            bibliography: entry,
            // An element in one of the sections turns it off for both.
            has_implicit_suffix: style.citation_options.disambiguate_add_year_suffix
                && !citation.year_suffix
                && !entry.year_suffix,
            near: style.extras.iter().any(|(_, extra)| extra.is_about_near()),
            strips_periods: style.nodes.iter().any(|node| node.format.strip_periods),
            series: style.extras.iter().any(|(_, e)| e.is_about_series()),
            citation_keys: keys(style, &style.citation),
            bibliography_keys: bibliography.map_or(Facts::default(), |b| keys(style, b)),
        }
    }
}

fn layouts(style: &Style, section: &Section) -> Facts {
    facts(style, &mut section.layouts.iter().map(|l| l.nodes.clone()))
}

fn keys(style: &Style, section: &Section) -> Facts {
    let mut macros = section.sort.iter().filter_map(|key| match key.by {
        SortBy::Macro(index) => Some(index),
        _ => None,
    });
    let by_names = section.sort.iter().any(|key| key.by == SortBy::Names);
    let layouts = section.layouts.iter().filter(|_| by_names);
    let layouts = layouts.map(|layout| layout.nodes.clone());
    let modules = || style.modules.iter().map(Some).chain([None]);
    let nodes = |index| modules().filter_map(move |module| style.macro_nodes(index, module));
    facts(style, &mut macros.by_ref().flat_map(nodes).chain(layouts))
}

/// Looks at elements and at all macros that they call.
fn facts(style: &Style, parts: &mut dyn Iterator<Item = Range<u32>>) -> Facts {
    let mut facts = Facts::default();
    let mut is_known = vec![false; style.macros.len()];
    let mut open: Vec<Range<u32>> = parts.collect();
    while let Some(nodes) = open.pop() {
        let nodes = nodes.start as usize..nodes.end as usize;
        for node in style.nodes.get(nodes).unwrap_or_default() {
            match node.kind {
                Kind::Macro(index) => {
                    let known = is_known.get_mut(index as usize);
                    let is_new = known.is_some_and(|known| !std::mem::replace(known, true));
                    if is_new {
                        // Each reference can have another module.
                        let modules = style.modules.iter().map(Some);
                        let nodes = modules.chain([None]).map(|m| style.macro_nodes(index, m));
                        open.extend(nodes.flatten());
                    }
                }
                Kind::Variable { variable, .. }
                | Kind::Number { variable, .. }
                | Kind::Label { variable, .. } => facts.add(variable),
                Kind::Names(index) => {
                    let names = style.names.get(index as usize);
                    // The first options are those for citations.
                    facts.position |= names.is_some_and(|names| {
                        let [options, _] = &names.options;
                        options.et_al_subsequent_min.is_some()
                            || options.et_al_subsequent_use_first.is_some()
                    });
                }
                Kind::Branch(Some(condition)) => {
                    add_tests(style, condition, true, &mut facts);
                }
                _ => {}
            }
        }
    }
    facts
}

fn add_tests(style: &Style, condition: Condition, is_outer: bool, facts: &mut Facts) {
    let first = condition.first as usize;
    let tests = style.tests.get(first..first + condition.count as usize);
    for test in tests.unwrap_or_default() {
        match *test {
            Test::Disambiguate => facts.conditions = true,
            Test::DisambiguateWithBackreference => facts.backreference = true,
            Test::Position(Position::ContainerSubsequent)
            | Test::ContainerSubsequent(_)
            | Test::ContainerMultiple(_) => facts.container = true,
            Test::Position(_) => facts.position = true,
            Test::Locator(_) => facts.locator = true,
            Test::Variable(variable) | Test::IsNumeric(variable) | Test::IsMultiple(variable) => {
                facts.add(variable);
            }
            // Conditions are only nested once.
            Test::Nested(inner) if is_outer => add_tests(style, inner, false, facts),
            _ => {}
        }
    }
}

impl Facts {
    fn add(&mut self, variable: Variable) {
        match variable {
            Variable::CitationNumber => self.citation_number = true,
            Variable::YearSuffix => self.year_suffix = true,
            Variable::FirstReferenceNoteNumber => self.first_note = true,
            Variable::FirstContainerReferenceNoteNumber => self.container = true,
            Variable::Locator | Variable::LocatorExtra | Variable::LocatorDate => {
                self.locator = true;
            }
            _ => {}
        }
    }
}
