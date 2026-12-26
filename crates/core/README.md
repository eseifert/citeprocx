# citeprocx

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns bibliographic data in CSL-JSON and a citation style into formatted citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and data can be untrusted: broken input is an error and never a panic, and [`Limits`](https://docs.rs/citeprocx/latest/citeprocx/struct.Limits.html) bound the size of the input and the work
- No `unsafe` code of its own, and no access to files, the network or the environment

This is an early version. The interface can still change with every new minor version.

## Quick start

```toml
[dependencies]
citeprocx = "0.5"
```

```rust
use citeprocx::{
    Citation, Cite, Document, Limits, Locale, OutputFormat, Reference, StyleFile,
};

// Usually the content of files, see below.
let style = br#"<style xmlns="http://purl.org/net/xbiblio/csl" class="in-text" version="1.0">
  <info><title>Example</title><id>http://example.org/style</id></info>
  <citation><layout prefix="(" suffix=")" delimiter="; ">
    <group delimiter=", ">
      <names variable="author"><name form="short" and="text"/></names>
      <date variable="issued"><date-part name="year"/></date>
    </group>
  </layout></citation>
  <bibliography><sort><key variable="author"/></sort><layout suffix=".">
    <group delimiter=". ">
      <names variable="author"><name and="text" name-as-sort-order="first"/></names>
      <text variable="title" font-style="italic"/>
    </group>
  </layout></bibliography>
</style>"#;
let locale = br#"<locale xmlns="http://purl.org/net/xbiblio/csl" xml:lang="en-US">
  <terms><term name="and">and</term></terms>
</locale>"#;
let references = br#"[
  {"id": "doe", "type": "book", "title": "On Citations", "issued": {"date-parts": [[2020]]},
   "author": [{"family": "Doe", "given": "Jane"}, {"family": "Roe", "given": "Richard"}]},
  {"id": "ba", "type": "book", "title": "First & Last", "issued": {"date-parts": [[2021]]},
   "author": [{"family": "Ba", "given": "Awa"}]}
]"#;

let limits = Limits::default();
let StyleFile::Independent(style) = StyleFile::parse(style, &limits)? else {
    panic!("this style only names another one, see `DependentStyle::parent`");
};
// The style tells which locale files it needs.
assert_eq!(style.locales(None), ["en-US"]);
let locale = Locale::parse(locale, &limits)?;

let mut document = Document::new(&style, None, &[&locale], OutputFormat::Html, limits.clone());
document.add_references(Reference::parse_all(references, &limits)?);
document.push_citation(Citation { cites: vec![Cite::new("doe")], note: 0 })?;
document.update()?;
assert_eq!(document.citation(0), Some("(Doe and Roe, 2020)"));

// Every edit is followed by an update, which tells what has changed.
document.push_citation(Citation { cites: vec![Cite::new("ba"), Cite::new("doe")], note: 0 })?;
let changes = document.update()?;
assert_eq!(changes.citations, [1]);
assert_eq!(document.citation(1), Some("(Ba, 2021; Doe and Roe, 2020)"));

let entries: Vec<&str> = document.bibliography().map(|entry| entry.text).collect();
assert_eq!(entries, [
    "Ba, Awa. <i>First &#38; Last</i>.",
    "Doe, Jane and Richard Roe. <i>On Citations</i>.",
]);
# Ok::<(), citeprocx::Error>(())
```

## Styles and locales

The crate contains neither. The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. `Style::locales` returns codes such as `en-US`, which belong to the files `locales-en-US.xml`. A missing locale is no error, but its terms are left out.

The crate [`citeprocx-locales`](https://crates.io/crates/citeprocx-locales) contains all locales and picks those that a style needs:

```rust,ignore
let locales = citeprocx_locales::for_style(&style, None);
let mut document = Document::new(&style, None, &locales, OutputFormat::Html, limits);
```

A compiled style can be shared by any number of threads and documents, so compile it once.

The crate [`citeprocx-styles`](https://crates.io/crates/citeprocx-styles) contains all styles, or without its default features only those that Zotero contains.

## More

- [Output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) and what they need from a document
- [Library for C and C++](https://github.com/eseifert/citeprocx/blob/main/crates/ffi/README.md)
- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md)
- [Comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
