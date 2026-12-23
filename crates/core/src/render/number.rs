//! `cs:number` and `cs:label`.

use std::fmt::Write;

use super::{BYTES_PER_STEP, Walker};
use crate::error::Result;
use crate::number::{self, Joiner};
use crate::options::PageRangeFormat;
use crate::style::{Node, NumberForm, Plural};
use crate::vocab::{Term, TermForm, Variable, VariableKind};

/// Whether hyphens in a variable stand for ranges, unlike in a version or in
/// the name of an edition.
pub(super) fn can_have_ranges(variable: Variable) -> bool {
    variable.kind() == VariableKind::Number
        && !matches!(
            variable,
            Variable::Edition | Variable::Section | Variable::Version
        )
}

impl Walker<'_> {
    /// Renders a number variable for `cs:number`, or for `cs:text` if there is
    /// no form.
    pub(super) fn number(
        &mut self,
        node: &Node,
        variable: Variable,
        form: Option<NumberForm>,
    ) -> Result<()> {
        let is_text = form.is_none();
        let form = form.unwrap_or(NumberForm::Numeric);
        let text = self.item.text(variable);
        if !self.call(variable, !text.is_empty()) {
            return Ok(());
        }
        self.charge(text.len() / BYTES_PER_STEP)?;
        let locale = &self.setup.locale;
        let term = |term, form| locale.term(term, form, false);
        let is_page = variable == Variable::Page
            || (variable == Variable::Locator && self.item.label == Term::Page);
        let format = match self.setup.style.options.page_range_format {
            _ if !is_page || form != NumberForm::Numeric => None,
            // The test suite completes the pages of locators in any case.
            None if variable == Variable::Locator => Some(PageRangeFormat::Expanded),
            format => format,
        };
        let or = |text: &'static str, term| if str::is_empty(term) { text } else { term };
        let joiner = Joiner {
            and: self.setup.and(),
            ampersand: or("&", term(Term::And, TermForm::Symbol)),
            dash: if is_page {
                or("–", term(Term::PageRangeDelimiter, TermForm::Long))
            } else {
                "–"
            },
            format,
        };
        let gender = self.label_term(variable).and_then(|t| locale.gender(t));
        let write = |text: &str, out: &mut String| {
            let start = out.len();
            match (number::value(text), form) {
                (Some(value), NumberForm::Ordinal) => {
                    // Writing to a string cannot fail.
                    _ = write!(out, "{value}{}", locale.ordinal(value, gender));
                }
                (Some(value), NumberForm::LongOrdinal) => {
                    out.push_str(locale.long_ordinal(value, gender));
                    if out.len() == start {
                        _ = write!(out, "{value}{}", locale.ordinal(value, gender));
                    }
                }
                (Some(value), NumberForm::Roman) if number::write_roman(value, out) => {}
                _ => out.push_str(text),
            }
        };
        let mut buffer = std::mem::take(&mut self.memory.text);
        buffer.clear();
        joiner.write(text, write, &mut buffer);
        let is_first_number =
            variable == Variable::CitationNumber && !self.out.has_content_since(self.first_word);
        // Only `cs:text` reads markup, as the test suite expects.
        let result = if is_text {
            self.leaf(node, &buffer)
        } else {
            self.plain(node, &buffer)
        };
        self.memory.text = buffer;
        if is_first_number {
            self.first_word = self.out.place();
        }
        result
    }

    /// The term that names a number variable.
    fn label_term(&self, variable: Variable) -> Option<Term> {
        match variable {
            Variable::Locator => Some(self.item.label),
            _ => Term::parse(variable.as_str()),
        }
    }

    pub(super) fn label(
        &mut self,
        node: &Node,
        variable: Variable,
        form: TermForm,
        plural: Plural,
    ) -> Result<()> {
        let text = self.item.text(variable);
        let Some(term) = self.label_term(variable).filter(|_| !text.is_empty()) else {
            return Ok(());
        };
        self.charge(text.len() / BYTES_PER_STEP)?;
        let is_count = matches!(
            variable,
            Variable::NumberOfPages | Variable::NumberOfVolumes
        );
        let plural = match plural {
            Plural::Always => true,
            Plural::Never => false,
            Plural::Contextual => {
                number::is_plural(text, self.setup.and())
                    || (is_count && number::is_more_than_one(text))
            }
        };
        self.leaf(node, self.setup.locale.term(term, form, plural))
    }
}
