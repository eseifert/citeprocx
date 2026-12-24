# Packages with the locales

These packages contain the [locale files of the CSL project](https://github.com/citation-style-language/locales) for Rust and the languages of the other packages, unchanged. They stand apart because the files are under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/), while citeprocx itself is under MIT or Apache-2.0. Nobody gets them without asking for them.

The files are not in this repository. `fetch.sh` downloads them at the commit in [`conformance/upstream.json`](../../conformance/upstream.json), checks that all of them can be used, and puts them into the packages:

```sh
bindings/locales/fetch.sh
```

It only needs git, Python and a shell.
