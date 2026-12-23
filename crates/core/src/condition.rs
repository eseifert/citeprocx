//! The conditions of `cs:if` and `cs:else-if`.

use crate::error::{Error, Result, quote};
use crate::format::word;
use crate::lang::Languages;
use crate::strings::{Interner, Sym};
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
    /// CSL-M: at least one test fails.
    Nand = "nand",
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
    /// CSL-M: an earlier cite exists, but not near enough.
    FarNote = "far-note",
    /// CSL-M: something from the same container was cited before.
    ContainerSubsequent = "container-subsequent",
}
}

words! {
/// CSL-M: the part of the style that is being rendered.
Context {
    Citation = "citation",
    Bibliography = "bibliography",
    Alternative = "alternative",
}
}

/// A list of tests that are combined by one rule. The specification applies
/// `match` to every value of every attribute alike, so there is no level of
/// attributes in between. Only the values of `type` are always one test,
/// because a reference never has more than one type.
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

    // The other tests belong to CSL-M.
    /// A `cs:condition` inside `cs:conditions`. Its own tests are never of
    /// this kind, so the depth is fixed.
    Nested(Condition),
    /// Like `Disambiguate`, but also in back-references.
    DisambiguateWithBackreference,
    Context(Context),
    HasYearOnly(Variable),
    HasMonthOrSeasonOnly(Variable),
    HasDay(Variable),
    /// The variable has more than one name.
    IsPlural(Variable),
    /// The variable has more than one number.
    IsMultiple(Variable),
    HasSubunit(Variable),
    /// The label inside the page or the number variable.
    PageLabel(Term),
    NumberLabel(Term),
    Jurisdiction(Sym),
    Country(Sym),
    CourtClass(Sym),
    /// Index of a list of languages. The rest of the branch follows the one
    /// that is found.
    Locale(u32),
    Genre(Sym),
    ContainerMultiple(bool),
    ContainerSubsequent(bool),
    /// The number that an abbreviation list gives to the reference.
    CiteForm(u16),
}

/// Reads a test that only CSL-M has.
fn csl_m_test(name: &str, value: &str, strings: &mut Interner) -> Option<Test> {
    let variable = Variable::parse(value);
    // Copied, because the list that contains the value is given up.
    let mut sym = || strings.add(value.to_owned());
    let flag = || value.parse().ok();
    match name {
        "disambiguate" => (value == "check-ambiguity-and-backreference")
            .then_some(Test::DisambiguateWithBackreference),
        "context" => Context::parse(value).map(Test::Context),
        "has-year-only" => date(value).map(Test::HasYearOnly),
        "has-to-month-or-season" => date(value).map(Test::HasMonthOrSeasonOnly),
        "has-day" => date(value).map(Test::HasDay),
        "is-plural" => variable.map(Test::IsPlural),
        // Not in the schema, but used by published modules.
        "is-multiple" => variable.map(Test::IsMultiple),
        "has-subunit" => variable.map(Test::HasSubunit),
        "page" => Term::locator(value).map(Test::PageLabel),
        "number" => Term::locator(value).map(Test::NumberLabel),
        "jurisdiction" => Some(Test::Jurisdiction(sym())),
        "country" => Some(Test::Country(sym())),
        "court-class" => Some(Test::CourtClass(sym())),
        "genre" => Some(Test::Genre(sym())),
        "container-multiple" => flag().map(Test::ContainerMultiple),
        "container-subsequent" => flag().map(Test::ContainerSubsequent),
        "cite-form" => value.parse().ok().map(Test::CiteForm),
        _ => None,
    }
}

/// What the tests of CSL-M add to a style.
pub struct CslM<'a, 'x> {
    pub strings: &'a mut Interner<'x>,
    pub languages: &'a mut Languages,
}

/// Reads conditions from the attributes of an element. `csl_m` is set if the
/// style may use the tests of CSL-M. Problems that do not keep the style from
/// working are passed to `warn`.
pub fn read(
    attributes: &[Attribute],
    offset: usize,
    tests: &mut Vec<Test>,
    mut csl_m: Option<CslM>,
    mut warn: impl FnMut(usize, String),
) -> Result<Condition> {
    let first = tests.len() as u32;
    let rule =
        |value: &str| Match::parse(value).filter(|rule| csl_m.is_some() || *rule != Match::Nand);
    let matches = match attributes.iter().find(|a| a.name == "match") {
        Some(a) => word(a, rule)?,
        None => Match::All,
    };
    let (mut types, mut has_unknown_type) = (ItemTypes::default(), false);
    for a in attributes.iter().filter(|a| a.name != "match") {
        if let ("locale", Some(csl_m)) = (a.name, &mut csl_m) {
            let list = csl_m.languages.read(a, &mut warn)?;
            tests.push(Test::Locale(list));
            continue;
        }
        for value in a.value.split_ascii_whitespace() {
            let test = match a.name {
                "type" => {
                    if let Some(item_type) = ItemType::parse(value) {
                        types.insert(item_type);
                        continue;
                    }
                    None
                }
                "variable" => Variable::parse(value).map(Test::Variable),
                "is-numeric" => Variable::parse(value).map(Test::IsNumeric),
                "is-uncertain-date" => date(value).map(Test::IsUncertainDate),
                "locator" => Term::locator(value).map(Test::Locator),
                "position" => Position::parse(value).map(Test::Position),
                "disambiguate" => (value == "true").then_some(Test::Disambiguate),
                _ => None,
            };
            let test = test.or_else(|| csl_m_test(a.name, value, csl_m.as_mut()?.strings));
            if test.is_none() {
                warn(
                    a.offset,
                    format!("unknown condition {} for {}", quote(value), quote(a.name)),
                );
            }
            if test.is_none() && a.name == "type" {
                has_unknown_type = true;
                continue;
            }
            tests.push(test.unwrap_or(Test::Never));
        }
    }
    if types != ItemTypes::default() {
        tests.push(Test::Type(types));
    } else if has_unknown_type {
        tests.push(Test::Never);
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
        let condition = read(&attributes, 5, &mut tests, None, |_, _| warnings += 1);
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
    fn one_of_several_types_is_enough() {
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
            check(&[("type", "book map"), ("variable", "title")]).1,
            [Test::Variable(Variable::Title), types(&[Book, Map])]
        );
        let (_, tests, warnings) = check(&[("type", "book hologram")]);
        assert_eq!((&tests[..], warnings), (&[types(&[Book])][..], 1));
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
