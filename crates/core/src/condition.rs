//! The conditions of `cs:if` and `cs:else-if`.

use crate::error::{Error, Result, quote};
use crate::format::word;
use crate::vocab::{ItemType, ItemTypes, Term, Variable, VariableKind, words};
use crate::xml::Attribute;

words! {
/// How the results of several tests are combined.
Match {
    /// Every test succeeds. This is also true if there are no tests.
    All = "all",
    /// At least one test succeeds.
    Any = "any",
    /// No test succeeds.
    None = "none",
}
}

words! {
/// Where a cite stands in relation to earlier cites of the same reference.
Position {
    First = "first",
    Subsequent = "subsequent",
    Ibid = "ibid",
    IbidWithLocator = "ibid-with-locator",
    NearNote = "near-note",
}
}

/// A list of tests that are combined by one rule. The specification applies
/// `match` to every value of every attribute alike, so there is no level of
/// attributes in between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condition {
    pub matches: Match,
    /// Index of the first test and the number of tests.
    pub first: u32,
    pub count: u32,
}

/// A test with a single yes or no answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Test {
    /// The reference has one of these types.
    Type(ItemTypes),
    /// The variable has a value.
    Variable(Variable),
    IsNumeric(Variable),
    IsUncertainDate(Variable),
    /// The locator has this label.
    Locator(Term),
    Position(Position),
    Disambiguate,
    /// Tests for something unknown never succeed.
    Never,
}

/// Reads conditions from the attributes of an element. Problems that do not
/// keep the style from working are passed to `warn`.
pub fn read(
    attributes: &[Attribute],
    offset: usize,
    tests: &mut Vec<Test>,
    mut warn: impl FnMut(usize, String),
) -> Result<Condition> {
    let first = tests.len() as u32;
    let matches = match attributes.iter().find(|a| a.name == "match") {
        Some(a) => word(a, Match::parse)?,
        None => Match::All,
    };
    let mut types = ItemTypes::default();
    for a in attributes.iter().filter(|a| a.name != "match") {
        for value in a.value.split_ascii_whitespace() {
            let test = match a.name {
                // One test can cover several types unless all must match.
                "type" => match ItemType::parse(value) {
                    Some(item_type) if matches == Match::All => {
                        let mut single = ItemTypes::default();
                        single.insert(item_type);
                        Some(Test::Type(single))
                    }
                    Some(item_type) => {
                        types.insert(item_type);
                        continue;
                    }
                    None => None,
                },
                "variable" => Variable::parse(value).map(Test::Variable),
                "is-numeric" => Variable::parse(value).map(Test::IsNumeric),
                "is-uncertain-date" => date(value).map(Test::IsUncertainDate),
                "locator" => Term::locator(value).map(Test::Locator),
                "position" => Position::parse(value).map(Test::Position),
                "disambiguate" => (value == "true").then_some(Test::Disambiguate),
                _ => None,
            };
            if test.is_none() {
                warn(
                    a.offset,
                    format!("unknown condition {} for {}", quote(value), quote(a.name)),
                );
            }
            tests.push(test.unwrap_or(Test::Never));
        }
    }
    if types != ItemTypes::default() {
        tests.push(Test::Type(types));
    }
    let count = tests.len() as u32 - first;
    if count == 0 {
        return Err(Error::invalid(offset, "the element has no condition"));
    }
    Ok(Condition {
        matches,
        first,
        count,
    })
}

fn date(name: &str) -> Option<Variable> {
    Variable::parse(name).filter(|v| v.kind() == VariableKind::Date)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(attributes: &[(&str, &str)]) -> (Result<Condition>, Vec<Test>, usize) {
        let attributes: Vec<_> = attributes
            .iter()
            .map(|&(name, value)| Attribute {
                name,
                value: value.into(),
                offset: 0,
            })
            .collect();
        let (mut tests, mut warnings) = (vec![Test::Never], 0);
        let condition = read(&attributes, 5, &mut tests, |_, _| warnings += 1);
        (condition, tests.split_off(1), warnings)
    }

    fn types(list: &[ItemType]) -> Test {
        let mut types = ItemTypes::default();
        list.iter().for_each(|&t| types.insert(t));
        Test::Type(types)
    }

    #[test]
    fn puts_all_values_on_one_level() {
        let (condition, tests, warnings) = check(&[
            ("variable", "title  volume"),
            ("is-numeric", "volume"),
            ("locator", "sub-verbo"),
            ("position", "ibid"),
        ]);
        assert_eq!(
            condition,
            Ok(Condition {
                matches: Match::All,
                first: 1,
                count: 5
            })
        );
        let expected = [
            Test::Variable(Variable::Title),
            Test::Variable(Variable::Volume),
            Test::IsNumeric(Variable::Volume),
            Test::Locator(Term::SubVerbo),
            Test::Position(Position::Ibid),
        ];
        assert_eq!((&tests[..], warnings), (&expected[..], 0));
    }

    #[test]
    fn combines_types_only_where_that_keeps_the_meaning() {
        use ItemType::{Book, Map};
        assert_eq!(
            check(&[("match", "any"), ("type", "book map")]).1,
            [types(&[Book, Map])]
        );
        assert_eq!(
            check(&[("type", "book map"), ("match", "none")]).1,
            [types(&[Book, Map])]
        );
        assert_eq!(
            check(&[("type", "book map")]).1,
            [types(&[Book]), types(&[Map])]
        );
    }

    #[test]
    fn unknown_words_never_match() {
        let (condition, tests, warnings) = check(&[
            ("type", "hologram"),
            ("shape", "round"),
            ("is-uncertain-date", "title"),
        ]);
        assert_eq!((condition.unwrap().count, warnings), (3, 3));
        assert_eq!(tests, [Test::Never; 3]);
    }

    #[test]
    fn refuses_empty_conditions() {
        assert!(check(&[]).0.is_err());
        assert!(check(&[("match", "any"), ("type", " ")]).0.is_err());
        assert!(check(&[("match", "some"), ("type", "book")]).0.is_err());
    }
}
