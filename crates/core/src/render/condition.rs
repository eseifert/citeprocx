//! Decides which branch of `cs:choose` is rendered.

use super::Walker;
use crate::condition::{Condition, Match, Position, Test};
use crate::document::Standing;
use crate::error::Result;
use crate::reference::Field;
use crate::vocab::{Variable, VariableKind};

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
        Position::ContainerSubsequent => false,
    }
}

impl Walker<'_> {
    pub(super) fn holds(&mut self, condition: Condition) -> Result<bool> {
        self.combine(condition, |walker, test| match test {
            Test::Nested(inner) => walker.combine(inner, |walker, test| Ok(walker.test(test))),
            test => Ok(walker.test(test)),
        })
    }

    fn combine(
        &mut self,
        condition: Condition,
        test: impl Fn(&mut Self, Test) -> Result<bool>,
    ) -> Result<bool> {
        let first = condition.first as usize;
        let tests = self.setup.style.tests.get(first..);
        let tests = tests.and_then(|tests| tests.get(..condition.count as usize));
        // One result ends the search. For `all` it is a test that fails.
        let ends_search = condition.matches != Match::All;
        for &one in tests.unwrap_or_default() {
            self.charge(1)?;
            if test(self, one)? == ends_search {
                return Ok(condition.matches == Match::Any);
            }
        }
        Ok(condition.matches != Match::Any)
    }

    fn test(&mut self, test: Test) -> bool {
        let item = self.item;
        match test {
            Test::Disambiguate => {
                let count = item.detail.map_or(0, |detail| detail.conditions);
                let is_met = self.memory.conditions < count;
                self.memory.conditions += 1;
                // An entry can have other tests, or the same ones in another
                // order. It shows all that could be needed to find it.
                is_met || (item.in_bibliography && count > 0)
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
            Test::IsMultiple(variable) => {
                let (_, text) = self.labeled(variable);
                text.trim().contains(char::is_whitespace)
            }
            Test::PageLabel(label) => {
                self.memory.knows_page_label = true;
                self.labeled(Variable::Page).0 == Some(label)
            }
            Test::NumberLabel(label) => self.labeled(Variable::Number).0 == Some(label),
            Test::IsPlural(variable) => matches!(
                item.reference.field(variable),
                Some(Field::Names { count: 2.., .. })
            ),
            // Most of CSL-M follows.
            _ => false,
        }
    }

    fn has(&self, variable: Variable) -> bool {
        match self.item.reference.field(variable) {
            Some(Field::Names { count, .. }) => *count > 0,
            _ if variable.kind() == VariableKind::Date => {
                let date = self.item.date(variable);
                date.is_some_and(|(date, text)| !date.start.is_empty() || !text.is_empty())
            }
            _ => !self.item.text(variable).is_empty(),
        }
    }
}
