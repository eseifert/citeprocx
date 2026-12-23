//! What several fuzzers need.

use citeprocx::Document;

/// Checks that the text only has the tags of the writer, that they are nested
/// properly, and that nothing from the input could be read as markup.
pub fn check_html(html: &str) {
    let mut open = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find(['<', '&', '>']) {
        rest = &rest[at..];
        if let Some(entity) = ["&#38;", "&#60;", "&#62;"]
            .iter()
            .find(|e| rest.starts_with(**e))
        {
            rest = &rest[entity.len()..];
            continue;
        }
        let end = rest.find('>').expect("a tag without an end");
        let tag = &rest[..=end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix("</") {
            assert_eq!(open.pop(), name.strip_suffix('>'), "{html}");
            continue;
        }
        let name = tag.trim_matches(['<', '>']).split(' ').next().unwrap();
        let known = match name {
            "i" | "b" | "em" | "sup" | "sub" => tag.len() == name.len() + 2,
            "span" => {
                tag.starts_with("<span style=\"")
                    || ["<span class=\"nocase\">", "<span class=\"baseline\">"].contains(&tag)
            }
            "div" => tag.starts_with("<div class=\"csl-"),
            _ => false,
        };
        assert!(known, "{tag} in {html}");
        open.push(name);
    }
    assert!(open.is_empty(), "{open:?} in {html}");
}

/// All texts of a document as of the last update.
pub fn texts(document: &Document) -> Vec<String> {
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap_or("-"));
    let entries = document
        .bibliography()
        .flat_map(|entry| [entry.id, entry.text]);
    citations.chain(entries).map(str::to_owned).collect()
}
