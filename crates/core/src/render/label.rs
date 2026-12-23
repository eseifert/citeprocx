//! Labels such as "RoNo78", which are made from the data of a reference.

use std::fmt::Write;

use crate::date::Date;
use crate::person::Person;
use crate::reference::{Field, Reference};
use crate::vocab::Variable;

/// Writes the first letters of up to four names and two digits of the year.
/// This is how citeproc-js makes labels. A work without an author gets its
/// letters from the editors or from the title.
pub fn write(reference: &Reference, out: &mut String) {
    let names = [Variable::Author, Variable::Editor].map(|v| match reference.field(v) {
        Some(&Field::Names { first, count }) => reference.names(first, count),
        _ => &[],
    });
    let names = names.into_iter().find(|names| !names.is_empty());
    let names = names.unwrap_or_default();
    // The number of letters that each name gives.
    let lengths: &[usize] = match names.len() {
        0 | 1 => &[4],
        2 => &[2, 2],
        3 => &[2, 1, 1],
        _ => &[1, 1, 1, 1],
    };
    for (name, &length) in names.iter().zip(lengths) {
        write_letters(Person::new(reference, name).family, length, out);
    }
    if names.is_empty()
        && let Some(Field::Text(title)) = reference.field(Variable::Title)
    {
        write_letters(reference.get(*title), 4, out);
    }
    if let Some(Field::Date {
        date: Date { start, .. },
        ..
    }) = reference.field(Variable::Issued)
        && start.year != 0
    {
        // Writing to a string cannot fail.
        _ = write!(out, "{:02}", start.year.unsigned_abs() % 100);
    }
}

/// Writes the first letters of a word or a name, of which only the first is a
/// capital.
fn write_letters(text: &str, count: usize, out: &mut String) {
    let letters = text.chars().filter(|c| c.is_alphanumeric()).take(count);
    for (i, letter) in letters.enumerate() {
        if i == 0 {
            out.extend(letter.to_uppercase());
        } else {
            out.extend(letter.to_lowercase());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Limits;

    fn label(fields: &str) -> String {
        let json = format!(r#"{{"id": 1, {fields}}}"#);
        let references = Reference::parse_all(json.as_bytes(), &Limits::default());
        let mut out = String::new();
        write(&references.unwrap()[0], &mut out);
        out
    }

    #[test]
    fn makes_labels() {
        let year = r#""issued": {"date-parts": [[1978]]}"#;
        let names = |families: &str| {
            let names = families
                .split(' ')
                .map(|f| format!(r#"{{"family": "{f}"}}"#));
            names.collect::<Vec<_>>().join(",")
        };
        for (families, expected) in [
            ("Asthma", "Asth78"),
            ("Li", "Li78"),
            ("ROE Noakes", "RoNo78"),
            ("Doe Roe Aalto", "DoRA78"),
            ("Doe Roe Aalto Smith Jones", "DRAS78"),
            ("Öä-Bar", "Öäba78"),
            ("O'Neil Ångström", "OnÅn78"),
        ] {
            let author = format!(r#""author": [{}], {year}"#, names(families));
            assert_eq!(label(&author), expected);
        }
        let particle = r#""author": [{"family": "van Gogh"}]"#;
        assert_eq!(label(particle), "Gogh");
        let editor = format!(r#""editor": [{}], "title": "No""#, names("Doe"));
        assert_eq!(label(&editor), "Doe");
        assert_eq!(label(&format!(r#""title": "The End", {year}"#)), "Thee78");
        assert_eq!(label(r#""issued": {"date-parts": [[2005]]}"#), "05");
        assert_eq!(label(r#""publisher": "P""#), "");
    }
}
