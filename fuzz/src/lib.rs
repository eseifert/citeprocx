//! What several fuzzers need.

use citeprocx::{Document, OutputFormat, runs};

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

/// Checks that nothing from the input has a meaning in the format of the text.
pub fn check(format: OutputFormat, text: &str) {
    match format {
        OutputFormat::Html => check_html(text),
        OutputFormat::Latex => check_latex(text),
        OutputFormat::Typst => check_typst(text),
        OutputFormat::Rtf => check_rtf(text),
        OutputFormat::Markdown => check_markdown(text),
        OutputFormat::ReStructuredText => check_rest(text),
        OutputFormat::Runs => assert!(runs(text).all(|run| !run.text.is_empty())),
        _ => {}
    }
}

/// The formats that `check` knows, except HTML.
pub const FORMATS: [OutputFormat; 7] = [
    OutputFormat::Plain,
    OutputFormat::Latex,
    OutputFormat::Typst,
    OutputFormat::Rtf,
    OutputFormat::Markdown,
    OutputFormat::ReStructuredText,
    OutputFormat::Runs,
];

/// Goes through the text. `skip` returns the length of what the writer may
/// write at this place, and all other characters must be none of `special`.
fn scan(text: &str, special: &str, skip: impl Fn(&str) -> Option<usize>) {
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let length = skip(rest);
        let is_text = length.is_some() || !special.contains(c) && !c.is_control();
        assert!(is_text, "{c:?} at {} in {text}", text.len() - rest.len());
        rest = &rest[length.unwrap_or(c.len_utf8())..];
    }
}

/// The length of the first of these words with which the text starts.
fn one_of(text: &str, words: &[&str]) -> Option<usize> {
    let word = words.iter().find(|word| text.starts_with(**word))?;
    Some(word.len())
}

/// The length of a backslash with one of these characters behind it.
fn escaped(text: &str, characters: &str) -> Option<usize> {
    let c = text.strip_prefix('\\')?.chars().next()?;
    characters.contains(c).then_some(1 + c.len_utf8())
}

/// Checks that braces are closed, apart from those that are escaped.
fn check_braces(text: &str) {
    let mut depth = 0;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => _ = chars.next(),
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        assert!(depth >= 0, "{text}");
    }
    assert_eq!(depth, 0, "{text}");
}

fn check_latex(text: &str) {
    let commands = [
        "\\textbackslash{}", "\\textasciicircum{}", "\\textasciitilde{}", "\\textless{}",
        "\\textgreater{}", "\\textbar{}", "\\char34{}", "\\textquotesingle{}",
        "\\textasciigrave{}", "\\CSLBlock{", "\\CSLLeftMargin{", "\\CSLRightInline{",
        "\\CSLIndent{", "\\textsuperscript{", "\\textsubscript{", "\\underline{", "\\textbf{",
        "\\textmd{", "\\textsc{", "\\textulc{", "\\textup{", "\\textit{", "\\textsl{",
    ];
    scan(text, "\\$&#%^_~<>|\"'`", |rest| {
        one_of(rest, &commands).or_else(|| escaped(rest, "{}$&#%_"))
    });
    check_braces(text);
}

fn check_typst(text: &str) {
    let calls = [
        "\\u{20}", "];", "#[", "#block[", "#block(inset: (left: 2em))[", "#super[", "#sub[",
        "#underline[", "#text(weight: \"regular\")[", "#strong[", "#text(weight: \"light\")[",
        "#smallcaps[", "#text(style: \"normal\")[", "#emph[", "#text(style: \"oblique\")[",
    ];
    scan(text, "\\*_`$#[]<>@~\"'/", |rest| {
        one_of(rest, &calls).or_else(|| escaped(rest, "\\*_`$#[]<>@~\"'/-.=+"))
    });
}

fn check_rtf(text: &str) {
    assert!(text.is_ascii());
    let words = [
        "\\tab ", "\\line ", "\\nosupersub ", "\\super ", "\\sub ", "\\ulnone ", "\\ul ", "\\b0 ",
        "\\b ", "\\scaps0 ", "\\scaps ", "\\i0 ", "\\i ",
    ];
    scan(text, "\\", |rest| {
        let unicode = || {
            let (digits, _) = rest.strip_prefix("\\u")?.split_once('?')?;
            digits.parse::<i16>().ok().map(|_| digits.len() + 3)
        };
        one_of(rest, &words).or_else(|| escaped(rest, "\\{}")).or_else(unicode)
    });
    check_braces(text);
}

fn check_markdown(text: &str) {
    // The tags are nested like those in HTML.
    let mut tags = String::new();
    scan(text, "\\`_[]<>&~^$|@", |rest| {
        if rest.starts_with('<') {
            let end = rest.find('>')?;
            return Some(end + 1);
        }
        one_of(rest, &["\\\n"]).or_else(|| escaped(rest, "\\`*_[]<>&~^$|@#+-=:.)"))
    });
    let mut rest = text;
    while let Some(at) = rest.find(['<', '\\']) {
        if rest[at..].starts_with('\\') {
            rest = &rest[at + 2..];
            continue;
        }
        let end = at + rest[at..].find('>').expect("a tag without an end") + 1;
        // `check_html` does not know this one.
        tags.push_str(&rest[at..end].replace("strong>", "b>"));
        rest = &rest[end..];
    }
    check_html(&tags);
}

fn check_rest(text: &str) {
    scan(text, "\\_|", |rest| {
        // A backslash can protect any character at the start.
        let c = rest.strip_prefix('\\')?.chars().next()?;
        let is_start = rest.len() == text.len();
        (is_start || "\\*`_|: ".contains(c)).then_some(1 + c.len_utf8())
    });
}

/// All texts of a document as of the last update.
pub fn texts(document: &Document) -> Vec<String> {
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap_or("-"));
    let entries = document
        .bibliography()
        .flat_map(|entry| [entry.id, entry.text]);
    citations.chain(entries).map(str::to_owned).collect()
}
