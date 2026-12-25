# Packages with the styles

These packages contain the [styles of the CSL project](https://github.com/citation-style-language/styles) for [Python](python/README.md), [JavaScript](js/README.md) and [Rust](rust/README.md). They are meant for servers and tools that offer any style and work without a network. They return XML and do not need citeprocx. Like the [locales](../locales/README.md), they stand apart because the styles are under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/).

For the other languages:

- Ruby, Java and PHP have such packages already: [`csl-styles`](https://rubygems.org/gems/csl-styles), [`org.citationstyles:styles`](https://central.sonatype.com/artifact/org.citationstyles/styles) and [`citation-style-language/styles`](https://packagist.org/packages/citation-style-language/styles)
- Go programs can embed the styles that they need with `go:embed`

## How the styles are stored

All styles are in one file, `styles.bin`, each compressed for itself, so that reading one is fast. One style serves as the dictionary for all, because they have much in common. The index, `index.bin`, has the names, titles, languages, citation formats, scientific fields and parents, the former names, and the commit of the CSL project. Both files together have 6 MB. Uncompressed, the styles have 62 MB.

The crate for Rust also has a small selection without its default features: the styles that Zotero contains, and the journals that use them. Their names come from [its repository](https://github.com/zotero/bundled-styles).

The files are not in this repository. `fetch.sh` downloads the styles at the commit in [`conformance/upstream.json`](../../conformance/upstream.json), or with `latest` the current ones, and checks them. Then `build.sh` makes the packages:

```sh
bindings/styles/fetch.sh
bindings/styles/build.sh 0.0.0 target/styles
```

[docs/releasing.md](../../docs/releasing.md#styles) describes how they are published.
