//! Short forms of variables.

use super::Walker;
use super::title::Title;
use crate::abbreviations::{Category, split};
use crate::vocab::Variable;

impl<'a> Walker<'a> {
    /// Finds a short form in the lists of the user. It can start with a
    /// command, see [`split`](crate::abbreviations::split).
    pub(super) fn abbreviation(&self, category: Category, long: &str) -> Option<&'a str> {
        let lists = self.setup.abbreviations.as_ref()?;
        let jurisdiction = self.item.text(Variable::Jurisdiction).trim();
        let find = |long: &str| lists.find(jurisdiction, category, long);
        // The codes of jurisdictions are in upper case there.
        let upper = || find(&long.to_ascii_uppercase()).filter(|_| category == Category::Place);
        find(long).or_else(upper)
    }

    /// The text of a variable, or an empty one if it has none.
    pub(super) fn value(&self, variable: Variable) -> &'a str {
        let is_special = matches!(
            variable,
            Variable::CourtClass | Variable::Authority | Variable::TitleMain | Variable::TitleSub
        );
        if is_special || self.setup.abbreviations.is_some() {
            self.special_value(variable)
        } else {
            self.item.text(variable)
        }
    }

    #[inline(never)]
    fn special_value(&self, variable: Variable) -> &'a str {
        let of = |category, long| self.abbreviation(category, self.item.text(long));
        let found = match variable {
            Variable::CourtClass => Some(self.court_class()),
            // It is a name there and not meant for `cs:text`.
            Variable::Authority if self.setup.style.csl_m => Some(""),
            Variable::TitleMain | Variable::TitleSub if self.setup.style.csl_m => {
                let [title, short] = [Variable::Title, Variable::TitleShort];
                let title = Title::split(self.item.text(title), self.item.text(short));
                Some(if variable == Variable::TitleMain {
                    title.main
                } else {
                    title.sub
                })
            }
            _ if self.setup.abbreviations.is_none() => None,
            Variable::Hereinafter => {
                self.abbreviation(Category::Hereinafter, self.item.reference.id())
            }
            Variable::TitleShort => of(Category::Title, Variable::Title),
            Variable::ContainerTitleShort => of(Category::ContainerTitle, Variable::ContainerTitle),
            _ => Category::of_number(variable).and_then(|category| of(category, variable)),
        };
        found.unwrap_or_else(|| self.item.text(variable))
    }

    /// The short form of a variable, or its text if it has none.
    pub(super) fn short(&self, variable: Variable) -> &'a str {
        let category = Category::of(variable).filter(|_| self.setup.abbreviations.is_some());
        let found = category.and_then(|c| self.abbreviation(c, self.item.text(variable)));
        if let Some(short) = found {
            return short;
        }
        let short = match variable {
            Variable::Title => self.item.text(Variable::TitleShort),
            Variable::ContainerTitle => self.item.text(Variable::ContainerTitleShort),
            _ => "",
        };
        if short.is_empty() {
            self.value(variable)
        } else {
            short
        }
    }

    /// The number that the user has given to the short form of the title or of
    /// what contains it.
    pub(super) fn cite_form(&self) -> Option<u16> {
        [
            (Category::ContainerTitle, Variable::ContainerTitle),
            (Category::Title, Variable::Title),
            (Category::CollectionTitle, Variable::CollectionTitle),
        ]
        .into_iter()
        .find_map(|(category, variable)| {
            let short = self.abbreviation(category, self.item.text(variable))?;
            split(short).0.cite_form
        })
    }

    /// Leaves out these variables from now on. Their names are separated by
    /// commas.
    pub(super) fn leave_out(&mut self, variables: &str) {
        for name in variables.split(',').filter(|name| !name.is_empty()) {
            if let Some(variable) = Variable::parse(name.trim())
                && !self.memory.used.contains(&variable)
            {
                self.memory.used.push(variable);
            }
        }
    }
}
