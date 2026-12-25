//! Decides which branch of `cs:choose` is rendered.

use super::{BYTES_PER_STEP, Walker, language};
use crate::condition::{Condition, Context, Match, Position, Test};
use crate::date::DatePoint;
use crate::document::Standing;
use crate::error::Result;
use crate::lang::Lang;
use crate::reference::Field;
use crate::vocab::Variable;

/// Whether a test for a position is true. Some positions include others.
fn is_at(standing: Standing, tested: Position) -> bool {
    let is_repeated = standing.position != Position::First;
    match tested {
        Position::First => !is_repeated,
        Position::Subsequent => is_repeated,
        Position::Ibid => matches!(
            standing.position,
            Position::Ibid | Position::IbidWithLocator
        ),
        Position::IbidWithLocator => standing.position == Position::IbidWithLocator,
        Position::NearNote => is_repeated && standing.is_near,
        Position::FarNote => is_repeated && !standing.is_near,
        Position::ContainerSubsequent => standing.in_container.follows,
    }
}

impl Walker<'_> {
    pub(super) fn holds(&mut self, condition: Condition) -> Result<bool> {
        self.combine(condition, |walker, test| match test {
            Test::Nested(inner) => walker.combine(*inner, |walker, test| Ok(walker.test(test))),
            test => Ok(walker.test(test)),
        })
    }

    fn combine(
        &mut self,
        condition: Condition,
        test: impl Fn(&mut Self, &Test) -> Result<bool>,
    ) -> Result<bool> {
        let first = condition.first as usize;
        let tests = self.setup.style.tests.get(first..);
        let tests = tests.and_then(|tests| tests.get(..condition.count as usize));
        // One result ends the search. For `all` it is a test that fails.
        let ends_search = !matches!(condition.matches, Match::All | Match::Nand);
        let result = matches!(condition.matches, Match::Any | Match::Nand);
        for one in tests.unwrap_or_default() {
            self.charge(1)?;
            if test(self, one)? == ends_search {
                return Ok(result);
            }
        }
        Ok(!result)
    }

    fn test(&mut self, test: &Test) -> bool {
        let item = self.item;
        match *test {
            Test::Disambiguate => {
                let count = item.own_detail().map_or(0, |detail| detail.conditions);
                let is_met = self.memory.conditions < count;
                self.memory.conditions += 1;
                // An entry can have other tests, or the same ones in another
                // order. It shows all that could be needed to find it.
                is_met || (item.in_bibliography && count > 0)
            }
            // Not counted, so that it does not change which tests are true.
            Test::DisambiguateWithBackreference => {
                item.standing.is_some_and(|standing| standing.has_others)
                    && item.own_detail().is_some_and(|d| d.conditions > 0)
            }
            Test::Type(types) => item.reference.item_type.is_some_and(|t| types.contains(t)),
            Test::Variable(variable) => self.has(variable),
            Test::IsNumeric(variable) => self.is_numeric(variable),
            Test::IsUncertainDate(variable) => {
                let date = item.date(variable);
                date.is_some_and(|(date, _)| date.uncertain)
            }
            Test::Locator(label) => item.label == label,
            Test::Position(position) => {
                let standing = item.standing;
                standing.is_some_and(|standing| is_at(standing, position))
            }
            Test::IsPlural(variable) => matches!(
                item.reference.field(variable),
                Some(Field::Names { count: 2.., .. })
            ),
            _ => self.rare_test(*test),
        }
    }

    /// The tests that only CSL-M has. The function for the common ones is
    /// faster without them.
    #[inline(never)]
    fn rare_test(&mut self, test: Test) -> bool {
        let item = self.item;
        let strings = &self.setup.style.strings;
        match test {
            Test::IsMultiple(variable) => {
                let (_, text) = self.labeled(variable);
                text.trim().contains(char::is_whitespace)
            }
            Test::PageLabel(label) => {
                self.memory.knows_page_label = true;
                self.labeled(Variable::Page).0 == Some(label)
            }
            Test::NumberLabel(label) => self.labeled(Variable::Number).0 == Some(label),
            Test::HasSubunit(variable) => match item.reference.field(variable) {
                Some(&Field::Names { first, count }) => {
                    let names = item.reference.names(first, count);
                    let mut names = names.iter().map(|name| item.reference.get(name.literal));
                    names.any(|name| {
                        self.count(1 + name.len() / BYTES_PER_STEP);
                        name.contains('|')
                    })
                }
                _ => self.read(variable).contains('|'),
            },
            Test::Context(context) => match context {
                Context::Citation => !item.in_bibliography,
                Context::Bibliography => item.in_bibliography,
                Context::Alternative => self.in_alternative,
            },
            Test::HasYearOnly(variable) => {
                let date = self.date_point(variable);
                date.is_some_and(|date| date.month == 0 && date.season == 0)
            }
            Test::HasMonthOrSeasonOnly(variable) => {
                let date = self.date_point(variable);
                date.is_some_and(|date| (date.month > 0 || date.season > 0) && date.day == 0)
            }
            Test::HasDay(variable) => self.date_point(variable).is_some_and(|date| date.day > 0),
            Test::Country(country) => self.read(Variable::Country) == strings.get(country),
            Test::Jurisdiction(jurisdiction) => {
                self.read(Variable::Jurisdiction).trim() == strings.get(jurisdiction)
            }
            Test::Genre(genre) => self.read(Variable::Genre).trim() == strings.get(genre),
            Test::CourtClass(class) => self.court_class() == strings.get(class),
            Test::Locale(list) => {
                let lang = match self.read(Variable::Language) {
                    "" => self.setup.main.locale.lang().and_then(Lang::parse),
                    _ => language(item.reference),
                };
                let languages = &self.setup.style.languages;
                let found = lang.and_then(|lang| languages.find(list, &lang));
                self.found_language = found.or(self.found_language);
                found.is_some()
            }
            Test::ContainerMultiple(expected) => item.in_container.is_one_of_many == expected,
            Test::ContainerSubsequent(expected) => item.in_container.follows == expected,
            Test::CiteForm(number) => self.cite_form() == Some(number),
            _ => false,
        }
    }

    /// The start of a date that has at least a year.
    fn date_point(&self, variable: Variable) -> Option<DatePoint> {
        let (date, _) = self.item.date(variable)?;
        Some(date.start).filter(|start| !start.is_empty())
    }

    fn has(&self, variable: Variable) -> bool {
        match self.item.reference.field(variable) {
            Some(Field::Names { count, .. }) => *count > 0,
            field if matches!(field, Some(Field::Date(_))) || variable == Variable::LocatorDate => {
                let date = self.item.date(variable);
                date.is_some_and(|(date, text)| !date.start.is_empty() || !text.is_empty())
            }
            // It has no text, but it is there.
            _ if variable == Variable::Authority => !self.read(variable).is_empty(),
            _ => !self.value(variable).is_empty(),
        }
    }
}
