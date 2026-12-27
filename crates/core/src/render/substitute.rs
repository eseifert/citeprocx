//! Replaces names that an entry has in common with the entry before.

use super::{FirstNames, Walker};
use crate::options::SubstituteRule;
use crate::output::Place;

/// The first names of a bibliography entry that the style shows. They are kept
/// as they are in the data, because "A. Smith" can be Ada or Adam.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryNames {
    text: String,
    ends: Vec<u32>,
}

impl EntryNames {
    /// The size of the texts in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    fn push(&mut self, parts: &[&str]) {
        for part in parts {
            self.text.push_str(part);
            self.text.push('\0');
        }
        // References are far smaller than 4 GiB.
        self.ends.push(self.text.len() as u32);
    }

    fn iter(&self) -> impl Iterator<Item = &str> {
        let ends = self.ends.iter().map(|&end| end as usize);
        let starts = [0].into_iter().chain(ends.clone());
        starts
            .zip(ends)
            .map(|(start, end)| self.text.get(start..end).unwrap_or_default())
    }
}

/// How repeated names are replaced.
#[derive(Clone, Copy, Debug)]
pub struct Substitute<'a> {
    pub with: &'a str,
    pub rule: SubstituteRule,
    pub before: &'a EntryNames,
}

impl Walker<'_> {
    /// Whether the names that are being rendered may have to be replaced.
    pub(super) fn records_names(&self) -> bool {
        let is_open = matches!(self.memory.first_names, FirstNames::Open { .. });
        is_open && self.item.substitute.is_some()
    }

    /// Notes a name that begins at `content` and ends here. The parts are
    /// those in the data.
    pub(super) fn record_name(&mut self, content: Place, parts: &[&str]) {
        if self.records_names() {
            self.memory.shown_names.push(content..self.out.place());
            self.memory.entry_names.push(parts);
        }
    }

    /// Replaces the first names, which start at `content` and end here.
    pub(super) fn substitute_names(&mut self, substitute: &Substitute, content: Place) {
        let mut shown = std::mem::take(&mut self.memory.shown_names);
        // Something else can stand in for names, for example a title. Then it
        // is treated like a single name.
        let list = match (self.memory.name_list.take(), shown.as_slice()) {
            (Some(list), _) => list,
            (None, [only]) => only.clone(),
            (None, _) => {
                let all = content..self.out.place();
                let text = self.out.text.get(all.start.text..all.end.text);
                self.memory.entry_names = EntryNames::default();
                self.memory.entry_names.push(&[text.unwrap_or_default()]);
                shown.clear();
                shown.push(all.clone());
                all
            }
        };
        let own = &self.memory.entry_names;
        let before = substitute.before;
        let first_same = own.iter().zip(before.iter());
        let first_same = first_same.take_while(|(own, before)| own == before).count();
        let is_same = !shown.is_empty() && own == before;
        let count = match substitute.rule {
            SubstituteRule::CompleteAll if is_same => {
                self.out.replace(list, substitute.with);
                0
            }
            SubstituteRule::CompleteEach if is_same => shown.len(),
            SubstituteRule::CompleteAll | SubstituteRule::CompleteEach => 0,
            SubstituteRule::PartialEach => first_same,
            SubstituteRule::PartialFirst => first_same.min(1),
        };
        // From back to front, so that the places stay valid.
        for name in shown.iter().take(count).rev() {
            self.out.replace(name.clone(), substitute.with);
        }
        shown.clear();
        self.memory.shown_names = shown;
    }
}

#[cfg(test)]
mod tests {
    use crate::document::Document;
    use crate::error::Limits;
    use crate::output::write::OutputFormat;
    use crate::reference::Reference;
    use crate::style::StyleFile;

    /// Renders entries with these authors, each of them a list of letters.
    fn entries(rule: &str, content: &str, authors: &[&str]) -> Vec<String> {
        let name = |author| format!(r#"{{"family": "{author}"}}"#);
        let list = |authors: &&str| authors.chars().map(name).collect::<Vec<_>>().join(",");
        let lists: Vec<_> = authors.iter().map(|a| format!("[{}]", list(a))).collect();
        entries_of(rule, content, &lists)
    }

    fn entries_of(rule: &str, content: &str, authors: &[String]) -> Vec<String> {
        let style = format!(
            "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>\
             <info><title>T</title><id>i</id></info><citation><layout/></citation>\
             <bibliography {rule}><layout>{content}</layout>\
             </bibliography></style>"
        );
        let style = if rule.contains("substitute=") {
            style
        } else {
            style.replace(
                "<bibliography",
                "<bibliography subsequent-author-substitute='-'",
            )
        };
        let limits = Limits::default();
        let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
            panic!("bad style");
        };
        let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits.clone());
        let mut ids = Vec::new();
        for (id, authors) in authors.iter().enumerate() {
            let fields = format!(r#""title": "T", "URL": "u{id}", "volume": "{id}""#);
            let json = format!(r#"{{"id": {id}, {fields}, "author": {authors}}}"#);
            document.add_references(Reference::parse_all(json.as_bytes(), &limits).unwrap());
            ids.push(id.to_string());
        }
        document
            .set_uncited(ids.iter().map(String::as_str))
            .unwrap();
        document.update().unwrap();
        let texts = document.bibliography().map(|entry| entry.text.to_owned());
        texts.collect()
    }

    const NAMES: &str = "<group delimiter=': '><text value='N'/>\
        <names variable='author' prefix='(' suffix=')'><name/></names></group>";

    #[test]
    fn replaces_names_by_the_rule() {
        let authors = ["AB", "AB", "AC", "AB", "A", "BA"];
        for (rule, expected) in [
            ("complete-all", ["A, B", "-", "A, C", "A, B", "A", "B, A"]),
            (
                "complete-each",
                ["A, B", "-, -", "A, C", "A, B", "A", "B, A"],
            ),
            (
                "partial-each",
                ["A, B", "-, -", "-, C", "-, B", "-", "B, A"],
            ),
            (
                "partial-first",
                ["A, B", "-, B", "-, C", "-, B", "-", "B, A"],
            ),
        ] {
            let rule = format!("subsequent-author-substitute-rule='{rule}'");
            let expected = expected.map(|names| format!("N: ({names})"));
            assert_eq!(entries(&rule, NAMES, &authors), expected);
        }
    }

    #[test]
    fn keeps_what_surrounds_each_name() {
        let names = "<names variable='author'><name prefix='(' suffix=')'/></names>";
        for (rule, expected) in [
            ("complete-all", ["(A), (B)", "-", "(A)"]),
            ("complete-each", ["(A), (B)", "(-), (-)", "(A)"]),
            ("partial-first", ["(A), (B)", "(-), (B)", "(-)"]),
        ] {
            let rule = format!("subsequent-author-substitute-rule='{rule}'");
            assert_eq!(entries(&rule, names, &["AB", "AB", "A"]), expected);
        }
    }

    #[test]
    fn replaces_what_stands_in_for_names() {
        let title = "<names variable='author'><name/><substitute>\
                     <text variable='title' prefix='[' suffix=']'/></substitute></names>";
        let shown = entries("", title, &["", "", "A", ""]);
        assert_eq!(shown, ["[T]", "[-]", "A", "[T]"]);
        // Two anonymous works need not have the same author.
        let value = title.replace("variable='title'", "value='Anon'");
        let shown = entries("", &value, &["", "", "A", "A", ""]);
        assert_eq!(shown, ["[Anon]", "[Anon]", "A", "-", "[Anon]"]);
        let group = "<group><text value='Anon'/></group>";
        let group = title.replace("<text variable='title' prefix='[' suffix=']'/>", group);
        assert_eq!(entries("", &group, &["", ""]), ["Anon", "Anon"]);
        let editor = title.replace("text variable='title'", "names variable='author'");
        assert_eq!(entries("", &editor, &["A", "A"]), ["A", "-"]);
    }

    #[test]
    fn compares_whole_names() {
        let entries = |name: &str, authors: [&str; 4]| {
            let content = format!("<names variable='author'>{name}</names>");
            let given = |given: &str| format!(r#"[{{"family": "Doe", "given": "{given}"}}]"#);
            entries_of("", &content, &authors.map(given))
        };
        let names = ["Ada", "Adam", "Adam", "A."];
        let initials = entries("<name initialize-with='.'/>", names);
        assert_eq!(initials, ["A. Doe", "A. Doe", "-", "A. Doe"]);
        let short = entries("<name form='short'/>", names);
        assert_eq!(short, ["Doe", "Doe", "-", "Doe"]);
    }

    #[test]
    fn compares_other_elements_as_a_whole() {
        let group = "<names variable='author'><name/><substitute><group delimiter=' '>\
                     <text variable='title'/><text variable='volume'/></group></substitute></names>";
        let link = group.replace("<text variable='title'/>", "");
        assert_eq!(entries("", group, &["", ""]), ["T 0", "T 1"]);
        assert_eq!(
            entries("", &link.replace("'volume'", "'URL'"), &["", ""]),
            ["u0", "u1"]
        );
    }

    #[test]
    fn nothing_can_stand_for_names() {
        let names = "<names variable='author'><name/></names><text variable='title' prefix=' '/>";
        let shown = entries("subsequent-author-substitute=''", names, &["A", "A"]);
        assert_eq!(shown, ["A T", "T"]);
    }

    #[test]
    fn replaces_only_the_first_names() {
        let twice = format!("{NAMES}<names variable='author' prefix=' '/>");
        assert_eq!(entries("", &twice, &["A", "A"]), ["N: (A) A", "N: (-) A"]);
    }
}
