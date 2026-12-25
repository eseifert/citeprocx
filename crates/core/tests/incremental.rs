//! An edited document must look exactly like a new one with the same content.

use citeprocx::{
    Abbreviations, Authors, Citation, Cite, Document, Limits, OutputFormat, Reference, Style,
    StyleFile,
};

/// Everything that depends on other cites, in different combinations.
const STYLES: [(&str, &str); 8] = [
    (
        "names by cite, collapsing and substitution",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation et-al-min='3' et-al-use-first='1' disambiguate-add-names='true'
            disambiguate-add-givenname='true' disambiguate-add-year-suffix='true'
            collapse='year-suffix-ranged' year-suffix-delimiter=','>
          <layout prefix='(' suffix=')' delimiter='; '><group delimiter=' '>
            <names variable='author'><name form='short' initialize-with='.'/></names>
            <date variable='issued'><date-part name='year'/></date>
            <text variable='locator'/></group></layout></citation>
        <bibliography subsequent-author-substitute='---'
            subsequent-author-substitute-rule='partial-each'>
          <sort><key variable='author'/><key variable='issued'/><key variable='title'/></sort>
          <layout><group delimiter=', '>
            <names variable='author'><name initialize-with='.'/></names>
            <date variable='issued'><date-part name='year'/></date>
            <text variable='title'/></group></layout></bibliography></style>",
    ),
    (
        "all names",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation et-al-min='2' et-al-use-first='1' disambiguate-add-names='true'
            disambiguate-add-givenname='true' givenname-disambiguation-rule='all-names'
            disambiguate-add-year-suffix='true' cite-group-delimiter=','>
          <sort><key variable='issued'/><key variable='author'/></sort>
          <layout delimiter='; '><group delimiter=' '>
            <names variable='author'><name form='short' initialize-with='.'/></names>
            <date variable='issued'><date-part name='year'/></date>
            <text variable='year-suffix'/>
            <text variable='locator'/></group></layout></citation>
        <bibliography><sort><key variable='title' sort='descending'/></sort>
          <layout><group delimiter=', '>
            <names variable='author'><name initialize-with='.'/></names>
            <date variable='issued'><date-part name='year'/></date>
            <text variable='year-suffix'/><text variable='title'/></group>
          </layout></bibliography></style>",
    ),
    (
        "numbers",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation collapse='citation-number'><sort><key variable='citation-number'/></sort>
          <layout prefix='[' suffix=']' delimiter=','><group delimiter=':'>
            <text variable='citation-number'/><text variable='locator'/></group></layout>
        </citation>
        <bibliography subsequent-author-substitute='-'><layout>
            <text variable='citation-number' suffix='. '/>
            <names variable='author'><substitute><text variable='citation-number'/></substitute>
            </names><text variable='title'/></layout></bibliography></style>",
    ),
    (
        "bibliography by number",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation><layout><text variable='citation-number'/></layout></citation>
        <bibliography><sort><key variable='issued'/>
            <key variable='citation-number' sort='descending'/></sort>
          <layout><text variable='citation-number' suffix='. '/><text variable='title'/>
          </layout></bibliography></style>",
    ),
    (
        "notes",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation et-al-min='4' et-al-use-first='1' et-al-subsequent-min='2'
            et-al-subsequent-use-first='1' disambiguate-add-names='true' near-note-distance='2'>
          <layout suffix='.' delimiter='; '><choose>
            <if position='ibid-with-locator'><text value='ibid at'/>
              <text variable='locator'/></if>
            <else-if position='ibid'><text value='ibid'/></else-if>
            <else-if position='near-note'><names variable='author'/></else-if>
            <else-if position='subsequent'><group delimiter=' '><names variable='author'/>
              <choose><if disambiguate='true'><text variable='title'/></if></choose>
              <text variable='first-reference-note-number' prefix='note '/></group></else-if>
            <else><names variable='author'/><text variable='title'/></else>
          </choose></layout></citation>
        <bibliography><sort><key variable='author'/></sort><layout>
          <names variable='author'/><text variable='title'/></layout></bibliography></style>",
    ),
    (
        "labels, and a test for the first note",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation disambiguate-add-year-suffix='true'><layout delimiter=','>
            <text variable='citation-label'/><choose>
            <if variable='first-reference-note-number'><text value='!'/></if></choose>
          </layout></citation>
        <bibliography><sort><key variable='citation-label'/></sort><layout>
          <text variable='citation-label'/></layout></bibliography></style>",
    ),
    (
        "names for later cites",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>
        <info><title>T</title><id>i</id></info>
        <citation><layout delimiter='; '><choose>
          <if position='first'><text variable='title'/>
            <choose><if disambiguate='check-ambiguity-and-backreference'>
              <text value='[hereinafter]'/></if></choose></if>
          <else><names variable='author'/>
            <choose><if disambiguate='true'><text variable='title'/></if></choose>
            <text variable='first-reference-note-number' prefix='note '/></else>
        </choose></layout></citation></style>",
    ),
    (
        "parallel cites and containers",
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>
        <info><title>T</title><id>i</id></info>
        <citation><layout delimiter='; '><group delimiter=' '>
          <group parallel-first='author' parallel-delimiter-override=', '>
            <names variable='author'/></group>
          <choose><if position='ibid'><text value='ibid'/></if></choose>
          <group parallel-last-to-first='issued'><text variable='title'/></group>
          <group parallel-last='issued'><text variable='issued'/></group></group>
          <text variable='first-container-reference-note-number' prefix='container '/>
        </layout></citation>
        <bibliography consolidate-containers='chapter'><layout>
          <choose><if container-multiple='true'><text variable='container-title'/></if>
          <else><text variable='citation-number'/>
            <group parallel-first='title'><text variable='title'/></group></else></choose>
          <names variable='author'/>
        </layout></bibliography></style>",
    ),
];

const REFERENCES: usize = 14;

/// Simple pseudorandom numbers, the same ones in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limit
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// Makes a reference in JSON. The values are few, so that many look the same.
fn reference(id: usize, random: &mut Random) -> String {
    let names: Vec<String> = (0..random.below(5))
        .map(|_| {
            let family = random.pick(&["Doe", "Doe", "Roe"]);
            let given = random.pick(&["Ann", "Al", "Bob", ""]);
            format!(r#"{{"family": "{family}", "given": "{given}"}}"#)
        })
        .collect();
    format!(
        r#"{{"id": {id}, "title": "T{}", "author": [{}], "issued": {{"date-parts": [[{}]]}},
            "seeAlso": [{}], "type": "{}", "container-title": "{}"}}"#,
        random.below(8),
        names.join(","),
        random.pick(&["2000", "2000", "2001"]),
        random.pick(&["", "1, 2, 3", "4, 5, 6, 7, 8, 9"]),
        random.pick(&["chapter", "chapter", "bill"]),
        random.pick(&["C", "D"]),
    )
}

fn parse(references: &[String]) -> Vec<Reference> {
    let json = format!("[{}]", references.join(","));
    Reference::parse_all(json.as_bytes(), &Limits::default()).unwrap()
}

fn citation(note: u32, random: &mut Random) -> Citation {
    let cites = (0..random.below(3) + 1).map(|_| Cite {
        locator: random.pick(&["", "", "", "5"]).to_owned(),
        prefix: random.pick(&["", "", "", "see"]).to_owned(),
        authors: match random.below(8) {
            0 => Authors::Hidden,
            1 => Authors::Only,
            _ => Authors::Shown,
        },
        ..Cite::new(random.below(REFERENCES).to_string())
    });
    Citation {
        cites: cites.collect(),
        note,
    }
}

/// What the document should contain.
struct Content {
    /// In JSON, and the index is the id.
    references: Vec<String>,
    citations: Vec<Citation>,
    uncited: Vec<String>,
}

fn open(style: &Style) -> Document<'_> {
    Document::new(style, None, &[], OutputFormat::Plain, Limits::default())
}

fn texts(document: &Document) -> (Vec<String>, Vec<(String, String)>) {
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap());
    let entries = document.bibliography();
    (
        citations.map(str::to_owned).collect(),
        entries
            .map(|e| (e.id.to_owned(), e.text.to_owned()))
            .collect(),
    )
}

fn fresh(style: &Style, content: &Content) -> (Vec<String>, Vec<(String, String)>) {
    let mut document = open(style);
    document.add_references(parse(&content.references));
    for citation in &content.citations {
        document.push_citation(citation.clone()).unwrap();
    }
    let uncited = content.uncited.iter().map(String::as_str);
    document.set_uncited(uncited).unwrap();
    document.update().unwrap();
    texts(&document)
}

/// Makes one random change in the document and in what it should contain.
fn edit(document: &mut Document, content: &mut Content, random: &mut Random) {
    let count = content.citations.len();
    let mut kind = random.below(12);
    if count == 0 {
        kind = 0;
    }
    match kind {
        0..=3 => {
            let at = random.below(count + 1);
            let note = random.below(2) as u32 * (at as u32 + 1);
            let new = citation(note, random);
            document.insert_citation(at, new.clone()).unwrap();
            content.citations.insert(at, new);
        }
        4 | 5 => {
            let at = random.below(count);
            let removed = document.remove_citation(at).unwrap();
            assert_eq!(removed, content.citations.remove(at));
        }
        6 | 7 => {
            let at = random.below(count);
            let new = citation(content.citations[at].note, random);
            document.replace_citation(at, new.clone()).unwrap();
            content.citations[at] = new;
        }
        8 => {
            let (from, to) = (random.below(count), random.below(count));
            document.move_citation(from, to).unwrap();
            let moved = content.citations.remove(from);
            content.citations.insert(to, moved);
        }
        9 => {
            // As in a word processor, which counts the notes again.
            for (index, citation) in content.citations.iter_mut().enumerate() {
                if citation.note > 0 {
                    citation.note = index as u32 + 1;
                    document.set_note(index, citation.note).unwrap();
                }
            }
        }
        10 => {
            let id = random.below(REFERENCES);
            let new = reference(id, random);
            document.add_references(parse(std::slice::from_ref(&new)));
            content.references[id] = new;
        }
        _ => {
            let ids = (0..random.below(4)).map(|_| random.below(REFERENCES).to_string());
            content.uncited = ids.collect();
            let uncited = content.uncited.iter().map(String::as_str);
            document.set_uncited(uncited).unwrap();
        }
    }
}

#[test]
fn edited_documents_look_like_new_ones() {
    let run = |name, style| (1..=8).for_each(|seed| check(name, style, seed));
    if cfg!(target_family = "wasm") {
        // There are no threads.
        return STYLES.iter().for_each(|(name, style)| run(name, style));
    }
    std::thread::scope(|scope| {
        for (name, style) in STYLES {
            scope.spawn(move || run(name, style));
        }
    });
}

fn check(name: &str, style: &str, seed: u64) {
    let file = StyleFile::parse(style.as_bytes(), &Limits::default());
    let Ok(StyleFile::Independent(style)) = file else {
        panic!("{name} is not a style");
    };
    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let references = (0..REFERENCES).map(|id| reference(id, &mut random));
    let mut content = Content {
        references: references.collect(),
        citations: Vec::new(),
        uncited: Vec::new(),
    };
    let mut document = open(&style);
    document.add_references(parse(&content.references));
    let mut before = texts(&document);
    for step in 0..60 {
        // Several edits can come before one update.
        let counts = (content.citations.len(), random.below(3) + 1);
        for _ in 0..counts.1 {
            edit(&mut document, &mut content, &mut random);
        }
        let changes = document.update().unwrap();
        let now = texts(&document);
        let context = format!("{name}, seed {seed}, step {step}");
        assert_eq!(now, fresh(&style, &content), "{context}");

        // Whoever only applies the changes has the same texts.
        let ids = |entries: &[(String, String)]| -> Vec<String> {
            entries.iter().map(|(id, _)| id.clone()).collect()
        };
        assert_eq!(changes.order, ids(&before.1) != ids(&now.1), "{context}");
        for (index, (id, text)) in now.1.iter().enumerate() {
            let known = before.1.iter().find(|(known, _)| known == id);
            if known.is_some_and(|(_, known)| known != text) {
                assert!(changes.entries.contains(&index), "{context}");
            }
        }
        before = now;
    }
    assert_eq!(document.update(), Ok(Default::default()), "{name}");
}

#[test]
fn new_abbreviations_change_the_whole_document() {
    let limits = Limits::default();
    let style = "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>
        <info><title>T</title><id>i</id></info>
        <citation><layout><text variable='container-title' form='short'/></layout></citation>
        <bibliography><sort><key macro='m'/></sort><layout><text macro='m'/></layout>
        </bibliography><macro name='m'><text variable='container-title' form='short'/></macro>
        </style>";
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let json = br#"[{"id": "1", "container-title": "A"}, {"id": "2", "container-title": "B"}]"#;
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits.clone());
    document.add_references(Reference::parse_all(json, &limits).unwrap());
    let cites = ["1", "2"].map(Cite::new).into();
    let citation = Citation { note: 1, cites };
    document.push_citation(citation).unwrap();
    document.update().unwrap();
    let texts = |document: &Document| -> Vec<String> {
        let entries = document.bibliography().map(|entry| entry.text.to_owned());
        let citation = document.citation(0).unwrap().to_owned();
        std::iter::once(citation).chain(entries).collect()
    };
    assert_eq!(texts(&document), ["AB", "A", "B"]);
    let lists = br#"{"default": {"container-title": {"A": "Z"}}}"#;
    document.set_abbreviations(Abbreviations::parse(lists, &limits).unwrap());
    let changes = document.update().unwrap();
    assert!(changes.order);
    assert_eq!(texts(&document), ["ZB", "B", "Z"]);
}

#[test]
fn a_document_can_change_its_style() {
    let limits = Limits::default();
    let parse = |version: &str, layout: &str| -> Box<Style> {
        let style = format!(
            "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='{version}'>
             <info><title>T</title><id>i</id></info>
             <citation><layout delimiter=','>{layout}</layout></citation></style>"
        );
        match StyleFile::parse(style.as_bytes(), &limits) {
            Ok(StyleFile::Independent(style)) => style,
            other => panic!("{other:?}"),
        }
    };
    let plain = parse(
        "1.0",
        "<text variable='title'/><number variable='locator'/>",
    );
    // Only CSL-M splits the locator at the bar.
    let csl_m = parse(
        "1.1mlz1",
        "<number variable='locator'/><text variable='title'/>",
    );
    let json = br#"[{"id": "1", "title": "A"}, {"id": "2", "title": "B"}]"#;
    let mut document = Document::new(&plain, None, &[], OutputFormat::Plain, limits.clone());
    document.add_references(Reference::parse_all(json, &limits).unwrap());
    let mut cites = ["1", "2"].map(Cite::new);
    cites[1].locator = "5|x".to_owned();
    let cites = cites.into();
    document.push_citation(Citation { note: 1, cites }).unwrap();
    for (style, expected) in [(&plain, "A,B5|x"), (&csl_m, "A,5B"), (&plain, "A,B5|x")] {
        document.set_style(style, None, &[]);
        document.update().unwrap();
        assert_eq!(document.citation(0), Some(expected));
    }
}
