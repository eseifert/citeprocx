//! Fields in the text of `note`.
//!
//! Many programs cannot store every CSL variable. Their users write the others
//! into a note, as `event-date: 2004-10-01` on a line of its own or as
//! `{:event-date: 2004-10-01}` anywhere. This convention comes from
//! citeproc-js and Zotero, not from the CSL specification.

/// Calls `take` with the name and the value of every field in a note. Returns
/// the rest of the note if `take` accepted any of them.
pub fn split(note: &str, mut take: impl FnMut(&str, &str) -> bool) -> Option<String> {
    if !note.contains(':') {
        return None;
    }
    let mut rest = String::new();
    let mut found = false;
    let mut at_start = true;
    for (i, line) in note.lines().enumerate() {
        // Fields stand together. Only one line of text can precede them.
        let field = if at_start { field(line) } else { None };
        at_start &= i == 0 || field.is_some();
        if field.is_some_and(|(name, value)| take(name, value.trim())) {
            found = true;
            continue;
        }
        if !rest.is_empty() {
            rest.push('\n');
        }
        found |= split_line(line, &mut rest, &mut take);
    }
    found.then(|| rest.trim().to_owned())
}

/// Copies a line without its fields in braces. Returns whether there were any.
fn split_line(line: &str, rest: &mut String, take: &mut impl FnMut(&str, &str) -> bool) -> bool {
    let mut found = false;
    let mut pieces = line.split("{:");
    rest.push_str(pieces.next().unwrap_or_default());
    for piece in pieces {
        let inside = piece.split_once('}');
        let taken = inside.and_then(|(inside, behind)| {
            let (name, value) = field(inside)?;
            take(name, value.trim()).then_some(behind)
        });
        match taken {
            Some(behind) => {
                found = true;
                let has_space = rest.is_empty() || rest.ends_with(char::is_whitespace);
                rest.push_str(if has_space {
                    behind.trim_start()
                } else {
                    behind
                });
            }
            None => {
                rest.push_str("{:");
                rest.push_str(piece);
            }
        }
    }
    found
}

fn field(text: &str) -> Option<(&str, &str)> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    let end = text.find(|c| !is_name(c)).filter(|end| *end > 0)?;
    let (name, value) = text.split_at_checked(end)?;
    Some((name, value.strip_prefix(':')?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_fields() {
        let show = |note: &str| {
            let mut fields = String::new();
            let rest = split(note, |name, value| {
                if matches!(name, "genre" | "volume") {
                    fields += &format!("{name}={value};");
                }
                matches!(name, "genre" | "volume")
            });
            (fields, rest)
        };
        for (note, fields, rest) in [
            ("genre: A\nvolume:9", "genre=A;volume=9;", ""),
            ("Text\ngenre: A", "genre=A;", "Text"),
            ("genre: A\nText\nvolume: 9", "genre=A;", "Text\nvolume: 9"),
            ("PMC: 1\ngenre: A", "genre=A;", "PMC: 1"),
            ("{:genre: A} {:volume: 9}", "genre=A;volume=9;", ""),
            ("a {:genre: A} b\n\nc", "genre=A;", "a b\n\nc"),
            ("a {:x: 1} {:{:genre: A}", "genre=A;", "a {:x: 1} {:"),
        ] {
            let expected = (fields.to_owned(), Some(rest.to_owned()));
            assert_eq!(show(note), expected, "{note}");
        }
        for note in [
            "",
            "Text",
            "Genre: A",
            ": A",
            "{:genre: A",
            "Text\nText\ngenre: A",
        ] {
            assert_eq!(show(note), (String::new(), None), "{note}");
        }
    }
}
