//! `cs:number` and `cs:label`.

use std::fmt::Write;

use super::trial::Lead;
use super::{BYTES_PER_STEP, Labels, Walker, typeset};
use crate::error::Result;
use crate::format::TextCase;
use crate::number::labels::{self, Label, Section};
use crate::number::{self, Joiner};
use crate::options::PageRangeFormat;
use crate::style::{Kind, Node, NumberForm, Plural};
use crate::vocab::{ItemType, Term, TermForm, Variable, VariableKind};

/// Whether hyphens in a variable stand for ranges, unlike in a version or in
/// the name of an edition.
pub(super) fn can_have_ranges(variable: Variable) -> bool {
    variable.kind() == VariableKind::Number
        && !matches!(
            variable,
            Variable::Edition | Variable::Section | Variable::Version
        )
}

/// CSL-M: whether the text of a variable can contain labels.
fn can_have_labels(variable: Variable) -> bool {
    matches!(
        variable,
        Variable::Issue
            | Variable::Locator
            | Variable::Number
            | Variable::Page
            | Variable::PageFirst
            | Variable::Section
            | Variable::Supplement
            | Variable::Volume
    )
}

/// CSL-M: whether the first label in the text can be another one than that of
/// the variable, so that `cs:label` shows it. A volume is always a volume.
fn can_replace_label(variable: Variable) -> bool {
    matches!(
        variable,
        Variable::Number | Variable::Page | Variable::PageFirst
    )
}

fn or<'t>(text: &'t str, term: &'t str) -> &'t str {
    if term.is_empty() { text } else { term }
}

/// The form of a label next to a number, and whether the style mentions it.
#[derive(Clone, Copy, Debug)]
pub(super) struct NearLabel {
    variable: Variable,
    form: TermForm,
    has_form: bool,
}

impl NearLabel {
    fn new(variable: Variable, (form, has_form): (TermForm, bool), labels: Labels) -> Self {
        NearLabel {
            variable,
            form: labels.form_for(form),
            has_form: has_form || labels.form.is_some(),
        }
    }
}

impl<'a> Walker<'a> {
    /// Notes the number of a volume of case reports, which can be its year.
    fn note_year(&mut self, number: &str) {
        let item = self.item;
        let style = self.setup.style;
        let disabled = style.csl_m_options.disable_duplicate_year_suppression;
        let mut disabled = style.strings.get(disabled).split_ascii_whitespace();
        let country = self.read(Variable::Country);
        if item.reference.item_type == Some(ItemType::LegalCase)
            && !disabled.any(|code| code.eq_ignore_ascii_case(country))
        {
            self.year_of_volume = number.trim().parse().ok();
        }
    }

    /// CSL-M: renders a part of a number, such as the last three digits.
    #[inline(never)]
    pub(super) fn part_of_number(
        &mut self,
        node: &Node,
        variable: Variable,
        start: i16,
    ) -> Result<()> {
        let text = self.value(variable).trim();
        self.charge(text.len() / BYTES_PER_STEP)?;
        let count = usize::from(start.unsigned_abs());
        let first = if start < 0 {
            // Without so many characters the text stays whole.
            let last = text.char_indices().rev().take(count).last();
            last.map_or(0, |(at, _)| at)
        } else {
            let mut all = text.char_indices().skip(count);
            all.next().map_or(text.len(), |(at, _)| at)
        };
        let part = text.get(first..).unwrap_or_default().trim_start();
        if self.call(variable, !part.is_empty()) {
            self.plain(node, part)?;
        }
        Ok(())
    }

    /// CSL-M: renders a number within its term. The two parts of the term are
    /// affixes, so that their spaces merge with those around the element.
    fn surrounded(
        &mut self,
        node: &Node,
        (before, behind): (&str, &str),
        text: &str,
    ) -> Result<()> {
        let piece = self.begin(node);
        self.check_size(before.len() + behind.len())?;
        self.out.affix(before);
        self.text(text)?;
        self.out.affix(behind);
        self.end(node, piece);
        Ok(())
    }

    /// Renders a number variable for `cs:number`, or for `cs:text` if there is
    /// no form.
    pub(super) fn number(
        &mut self,
        node: &Node,
        variable: Variable,
        form: Option<NumberForm>,
    ) -> Result<()> {
        let is_text = form.is_none();
        let form_of_labels = self.memory.form_in_number.take();
        let form = form.unwrap_or(NumberForm::Numeric);
        let (label, text) = self.labeled(variable);
        let text = text.trim();
        if !self.call(variable, !text.is_empty()) {
            return Ok(());
        }
        let csl_m = self.setup.style.csl_m;
        if csl_m && !is_text && variable == Variable::CollectionNumber {
            self.note_year(text);
        }
        if variable == Variable::Locator {
            // A cite shows it only once.
            self.memory.used.push(variable);
        }
        self.charge(text.len() / BYTES_PER_STEP)?;
        let mut buffer = std::mem::take(&mut self.memory.text);
        buffer.clear();
        let mut around = ("", "");
        // Docket numbers such as "12-345" are no ranges.
        let is_docket = variable == Variable::Number
            && self.item.reference.item_type == Some(ItemType::LegalCase);
        if is_docket && text.contains('-') {
            buffer.push_str(text);
        } else if csl_m && can_have_labels(variable) {
            self.labeled_number(variable, (form, form_of_labels), label, text, &mut buffer)?;
        } else {
            let mut joiner = self.joiner(variable, form, label);
            if csl_m
                && let Some(term) = label
                && let near = self.near_label(variable)?
                && (near.is_some() || !is_text)
            {
                // It also stands around a number without a label.
                let form = near.map_or(TermForm::Long, |near| near.form);
                let term = self.locale.term(term, form, false);
                let affixes = term.split_once("%s").unwrap_or_default();
                // "2–3 edn." names the editions as a whole.
                match variable {
                    Variable::Edition => around = affixes,
                    _ => joiner.affixes = affixes,
                }
            }
            let write = |text: &str, out: &mut String| self.write_number(form, label, text, out);
            joiner.write(text, write, &mut buffer);
        }
        let is_first_number =
            variable == Variable::CitationNumber && !self.out.has_content_since(self.first_word);
        // Only `cs:text` reads markup behind a number, as the test suite expects.
        let has_number = |walker: &Self| {
            !csl_m && text.starts_with(|c: char| c.is_ascii_digit()) || walker.is_numeric(variable)
        };
        let result = if around != ("", "") {
            self.surrounded(node, around, &buffer)
        } else if is_text || !has_number(self) {
            self.leaf(node, &buffer)
        } else {
            // An ordinal is a word of the locale.
            self.in_own_case(|own| own.plain(node, &buffer))
        };
        self.memory.text = buffer;
        if csl_m && self.is_numeric(variable) {
            let has_affix = !node.suffix.is_empty() || node.format.vertical_align.is_some();
            self.note_number(text, has_affix);
        }
        if is_first_number {
            self.first_word = self.out.place();
        }
        result
    }

    fn joiner(&self, variable: Variable, form: NumberForm, label: Option<Term>) -> Joiner<'a> {
        let locale = self.locale;
        let term = |term, form| locale.term(term, form, false);
        let is_page =
            label == Some(Term::Page) && matches!(variable, Variable::Page | Variable::Locator);
        let format = match self.setup.style.options.page_range_format {
            _ if !is_page || form != NumberForm::Numeric => None,
            // The test suite completes the pages of locators in any case.
            None if variable == Variable::Locator => Some(PageRangeFormat::Expanded),
            format => format,
        };
        Joiner {
            and: self.locale.and(),
            ampersand: or("&", term(Term::And, TermForm::Symbol)),
            dash: or("–", term(Term::PageRangeDelimiter, TermForm::Long)),
            format,
            affixes: ("", ""),
            closes_dashes: self.setup.style.csl_m,
        }
    }

    /// Writes one number in a form, if it has only digits.
    fn write_number(&self, form: NumberForm, label: Option<Term>, text: &str, out: &mut String) {
        let locale = self.locale;
        let gender = || {
            let own = self.memory.gender;
            own.or_else(|| locale.gender(label?))
        };
        let start = out.len();
        match (number::value(text), form) {
            (Some(value), NumberForm::Ordinal) => {
                // Writing to a string cannot fail.
                _ = write!(out, "{value}{}", typeset(locale.ordinal(value, gender())));
            }
            (Some(value), NumberForm::LongOrdinal) => {
                out.push_str(&typeset(locale.long_ordinal(value, gender())));
                if out.len() == start {
                    _ = write!(out, "{value}{}", typeset(locale.ordinal(value, gender())));
                }
            }
            (Some(value), NumberForm::Roman) if number::write_roman(value, out) => {}
            _ => out.push_str(text),
        }
    }

    /// CSL-M: writes numbers together with the labels between them, as in
    /// "10 paras. 1–6". A label with "%s" stands around each number instead.
    fn labeled_number(
        &mut self,
        variable: Variable,
        (form, form_of_labels): (NumberForm, Option<TermForm>),
        main: Option<Term>,
        text: &str,
        out: &mut String,
    ) -> Result<()> {
        // The labels of pages always have their short form.
        let near = match variable {
            Variable::Page => None,
            _ => self.near_label(variable)?,
        };
        let main_form = near.map(|near| near.form);
        let other_form = near.filter(|near| near.has_form).map(|near| near.form);
        let other_form = form_of_labels.or(other_form).unwrap_or(TermForm::Short);
        let joiner = self.joiner(variable, form, main);
        let and = joiner.and;
        let locale = self.locale;
        // Nothing else would tell that these are no pages.
        let shows_first =
            variable == Variable::Page && main != Some(Term::Page) && !self.memory.knows_page_label;
        if !labels::is_labeled_numeric(text, and) {
            if let (true, Some(term)) = (shows_first, main) {
                out.push_str(locale.term(term, other_form, false));
                out.push(' ');
            }
            joiner.write(text, |text, out| out.push_str(text), out);
            return Ok(());
        }
        let mut before = None;
        let mut rest = labels::sections(text);
        loop {
            let all = rest.clone();
            let Some(section) = rest.next() else {
                return Ok(());
            };
            self.charge(1)?;
            let own = section.label.or(main);
            let is_new = before != Some(own);
            let is_first = before.is_none();
            if !is_first {
                match section.gap {
                    "," => out.push_str(", "),
                    "&" => {
                        out.push(' ');
                        out.push_str(joiner.ampersand);
                        out.push(' ');
                    }
                    "and" => out.push_str(" and "),
                    dash if !dash.is_empty() => out.push_str(joiner.dash),
                    _ => out.push(' '),
                }
            }
            before = Some(own);
            let is_main = main.is_some_and(|main| own == Label::Known(main));
            let form_here = match main_form {
                Some(form) if is_main => form,
                None if is_main && is_first && !shows_first => TermForm::Long,
                _ => other_form,
            };
            let mut affixes = ("", "");
            if let Label::Known(term) = own {
                let same = all.take_while(|section| section.label.or(main) == own);
                let term = locale.term(term, form_here, labels::is_plural(same, and));
                if let Some(around) = term.split_once("%s") {
                    affixes = around;
                } else if is_new && (!is_first || shows_first) && !term.is_empty() {
                    out.push_str(term);
                    out.push(' ');
                }
            } else if let (Label::Other(word), true) = (own, is_new) {
                out.push_str(word);
                out.push_str(". ");
            }
            let joiner = Joiner { affixes, ..joiner };
            // Only the numbers of the variable itself have its form.
            let form = if is_main { form } else { NumberForm::Numeric };
            let write = |text: &str, out: &mut String| self.write_number(form, main, text, out);
            joiner.write(section.text, write, out);
            self.check_size(out.len())?;
        }
    }

    /// The label that was rendered last for a variable, or the one that
    /// follows next to the number.
    fn near_label(&mut self, variable: Variable) -> Result<Option<NearLabel>> {
        let known = self
            .memory
            .near_label
            .filter(|near| near.variable == variable);
        let Some(frame) = self.memory.frames.last().copied() else {
            return Ok(known);
        };
        let mut index = frame.next;
        while let Some(node) = self.setup.style.nodes.get(index as usize)
            && index < frame.end
            && known.is_none()
        {
            self.charge(1)?;
            match node.kind {
                Kind::Label {
                    variable: other,
                    form,
                    has_form,
                    ..
                } if other == variable => {
                    let form = (form, has_form);
                    return Ok(Some(NearLabel::new(variable, form, frame.labels)));
                }
                _ => index = node.end.max(index + 1),
            }
        }
        Ok(known)
    }

    /// The label of a number variable and its text without this label.
    pub(super) fn labeled(&self, variable: Variable) -> (Option<Term>, &'a str) {
        let default = match variable {
            Variable::Locator => Some(self.item.label),
            _ => variable.term(),
        };
        let text = self.value(variable);
        if !self.setup.style.csl_m || !can_have_labels(variable) || variable == Variable::Locator {
            return (default, text);
        }
        if variable == Variable::PageFirst
            && let (own @ Some(_), pages) = labels::split_first(self.read(Variable::Page), true)
        {
            return (own, number::first_page(pages));
        }
        let (own, rest) = labels::split_first(text, true);
        if own.is_some() && own != default && !can_replace_label(variable) {
            return (default, text);
        }
        (own.or(default), rest)
    }

    /// Whether a variable consists of numbers.
    pub(super) fn is_numeric(&self, variable: Variable) -> bool {
        let and = self.locale.and();
        if self.setup.style.csl_m && can_have_labels(variable) {
            labels::is_labeled_numeric(self.labeled(variable).1, and)
        } else {
            number::is_numeric(self.value(variable), and)
        }
    }

    pub(super) fn label(
        &mut self,
        node: &Node,
        variable: Variable,
        (form, has_form): (TermForm, bool),
        plural: Plural,
    ) -> Result<()> {
        let (term, text) = self.labeled(variable);
        let Some(term) = term.filter(|_| !text.is_empty()) else {
            return Ok(());
        };
        self.charge(text.len() / BYTES_PER_STEP)?;
        let and = self.locale.and();
        let csl_m = self.setup.style.csl_m;
        let is_count = matches!(
            variable,
            Variable::NumberOfPages | Variable::NumberOfVolumes
        );
        let is_plural = match plural {
            Plural::Always => true,
            Plural::Never => false,
            Plural::Contextual if csl_m && can_have_labels(variable) => {
                let mut sections = labels::sections(text);
                let first = sections.next();
                let is_first = |section: &Section| section.label == Label::Known(term);
                let same = first.into_iter().chain(sections.take_while(is_first));
                match labels::is_labeled_numeric(text, and) {
                    true => labels::is_plural(same, and),
                    false => first.is_some_and(|first| number::is_plural(first.text, and)),
                }
            }
            Plural::Contextual => {
                number::is_plural(text, and) || (is_count && number::is_more_than_one(text))
            }
        };
        let labels = self.current_labels();
        if csl_m {
            let near = NearLabel::new(variable, (form, has_form), labels);
            self.memory.near_label = Some(near);
        }
        let form = labels.form_for(form);
        let term = self.locale.term(term, form, is_plural);
        if csl_m && !term.is_empty() {
            self.lead(Lead::of_term(term));
        }
        if csl_m && term.contains("%s") {
            // It stands around the numbers instead.
            return Ok(());
        }
        let start = self.out.place();
        self.in_own_case(|own| {
            own.leaf(node, term)?;
            if labels.capitalize {
                let case = TextCase::CapitalizeFirst;
                own.out.change_case(start, case, own.case_rules);
            }
            Ok(())
        })
    }
}
