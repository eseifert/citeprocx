# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the crate [citeprocx](https://crates.io/crates/citeprocx).

```toml
[dependencies]
citeprocx = "0.5"
citeprocx-locales = "0.5"
```

```rust,no_run
use citeprocx::{Document, Limits, OutputFormat, StyleFile};

let limits = Limits::default();
let StyleFile::Independent(style) = StyleFile::parse(&std::fs::read("apa.csl")?, &limits)? else {
    panic!("this style only names another one, see `DependentStyle::parent`");
};
let lang = Some("de-AT");
let locales = citeprocx_locales::for_style(&style, lang);
let mut document = Document::new(&style, lang, &locales, OutputFormat::Html, limits);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`for_style` returns the locales that the style needs, by default in its own language. `available` lists the languages, and `read` returns the XML for one of them.

All files together add 1.6 MB to a program. If it needs few languages, `include_bytes!` and `Locale::parse` do the same with [single files](https://github.com/citation-style-language/locales).

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
