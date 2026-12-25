# Styles for citeprocx

The [styles of the CSL project](https://github.com/citation-style-language/styles) for [citeprocx](https://crates.io/crates/citeprocx) and other processors: more than 2,800 styles, and the names of 8,000 journals that use them. The crate contains them, so a program needs no files and no network.

```sh
cargo add citeprocx citeprocx-locales citeprocx-styles
```

```rust
use citeprocx::{Document, Limits, OutputFormat, Reference, StyleFile};

let limits = Limits::default();
let info = citeprocx_styles::find("journal-of-applied-psychology")?;
let xml = citeprocx_styles::read(info.name)?;
let StyleFile::Independent(style) = StyleFile::parse(&xml, &limits)? else {
    unreachable!("`read` returns the parent of a style that has one");
};
let locales = citeprocx_locales::for_style(&style, info.lang);

let mut document =
    Document::new(&style, info.lang, &locales, OutputFormat::Html, limits.clone());
let references = br#"[{"id": "doe", "type": "book", "title": "On Citations"}]"#;
document.add_references(Reference::parse_all(references, &limits)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

- `find` returns the `name`, the `title`, the `lang`, the `parent`, the `citation_format` and the `fields` of a style. Many journals only use the style of another one, their `parent`, in their own language. Pass `lang` to the document, or the language that your users have chosen
- `read` returns the XML of a style. For a journal with a `parent`, that is the one of the parent
- `available` returns the names of all styles. They are the file names of the CSL project and the last part of addresses such as `http://www.zotero.org/styles/apa`

`find` and `read` also know the former names of styles.

## Size

All styles add 6 MB to a program. Without the default features, there are only the [15 styles that Zotero contains](https://github.com/zotero/bundled-styles), such as APA, Chicago, IEEE, MLA and Nature, and the 2,200 journals that use them. They add less than 0.2 MB:

```toml
citeprocx-styles = { version = "…", default-features = false }
```

The version is the date of the release. Styles change almost every day, and a new version comes out every month. Pin it if the output must stay the same.

The styles come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
