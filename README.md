# citeprocx

[![CI](https://github.com/eseifert/citeprocx/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/eseifert/citeprocx/actions/workflows/ci.yml?query=branch%3Amain)
[![crates.io](https://img.shields.io/crates/v/citeprocx)](https://crates.io/crates/citeprocx)
[![PyPI](https://img.shields.io/pypi/v/citeprocx)](https://pypi.org/project/citeprocx/)
[![npm](https://img.shields.io/npm/v/citeprocx)](https://www.npmjs.com/package/citeprocx)
[![Go](https://pkg.go.dev/badge/github.com/eseifert/citeprocx/bindings/go.svg)](https://pkg.go.dev/github.com/eseifert/citeprocx/bindings/go)
[![Maven Central](https://img.shields.io/maven-central/v/de.erichseifert/citeprocx)](https://central.sonatype.com/artifact/de.erichseifert/citeprocx)
[![RubyGems](https://img.shields.io/gem/v/citeprocx)](https://rubygems.org/gems/citeprocx)
[![Packagist](https://img.shields.io/packagist/v/eseifert/citeprocx)](https://packagist.org/packages/eseifert/citeprocx)
[![Documentation](https://img.shields.io/docsrs/citeprocx)](https://docs.rs/citeprocx)
[![Minimum Rust version](https://img.shields.io/crates/msrv/citeprocx)](https://github.com/eseifert/citeprocx/blob/main/Cargo.toml)
[![Licence: MIT or Apache-2.0](https://img.shields.io/badge/licence-MIT%20or%20Apache--2.0-blue)](#licence)

A processor for the [Citation Style Language](https://citationstyles.org/) in Rust. It turns bibliographic data and a citation style into formatted citations and bibliographies.

**Status:** version 0.6, whose interface can still change. It can be used from Rust, C, C++, Python, JavaScript, TypeScript, Go, Java, Ruby and PHP. It supports CSL 1.0.2 and the CSL-M extensions, renders whole documents, and after an edit only what has changed. The [output](docs/output-formats.md) is HTML, plain text, LaTeX, Typst, RTF, Markdown or reStructuredText.

## How it compares

[citeproc-js](https://github.com/zotero/citeproc-js) is the implementation that the results are measured against. The [comparison](docs/engine-comparison.md) has the conditions and eleven more engines: [citeproc](https://github.com/jgm/citeproc) for Haskell, which pandoc uses, [citeproc-go](https://github.com/signalridge/citeproc-go), [citeproc-java](https://github.com/michel-kraemer/citeproc-java), [citeproc-php](https://github.com/pkp/citeproc-php), [citeproc-py](https://github.com/citeproc-py/citeproc-py), [citeproc-rs](https://github.com/zotero/citeproc-rs) and [a fork of it](https://github.com/ABorakati/citeproc-rs), [citeproc-ruby](https://github.com/inukshuk/citeproc-ruby), [citeproc-ts](https://codeberg.org/fiduswriter/citeproc-ts), [hayagriva](https://github.com/typst/hayagriva) and [weavon-citeproc](https://github.com/weavon/weavon).

| | citeprocx 0.6.0 | citeproc-js 2.5.0 |
|---|---:|---:|
| Tests of the CSL project passed | 833 of 845 | 841 of 845 |
| Tests of CSL-M passed | 284 of 309 | 294 of 309 |
| 1,000 references in APA | 39 ms | 4.2 s |
| Peak memory for them | 6.4 MB | 200 MB |
| One more citation in a document with 500, APA | 0.23 ms | 3.8 ms |

Over all 2,867 published styles that both can render, 94% of the citations and entries are the same. Nine of the failed tests differ on purpose, mostly because the specification says something else than the test. [docs/behaviour.md](docs/behaviour.md) lists the differences.

## Quick start

| Language | Package |
|---|---|
| [Rust](crates/core/README.md#quick-start) | `cargo add citeprocx citeprocx-locales` |
| [C and C++](crates/ffi/README.md) | [Archives](https://github.com/eseifert/citeprocx/releases) and [examples](examples) |
| [Python](bindings/python/README.md#quick-start) | `pip install citeprocx[locales]` |
| [JavaScript and TypeScript](bindings/js/README.md#quick-start) | `npm install citeprocx citeprocx-locales` |
| [Go](bindings/go/README.md#quick-start) | `go get github.com/eseifert/citeprocx/bindings/go` |
| [Java](bindings/java/README.md#quick-start) | `de.erichseifert:citeprocx` and `de.erichseifert:citeprocx-locales` on Maven Central |
| [Ruby](bindings/ruby/README.md#quick-start) | `gem install citeprocx citeprocx-locales` |
| [PHP](bindings/php/README.md#quick-start) | `pie install eseifert/citeprocx` |

Each README shows how to render a list of references and a document from a style, a locale and references. These examples are part of the tests. [docs/bindings.md](docs/bindings.md) compares the packages. For Python, JavaScript and Rust, [`citeprocx-styles`](bindings/styles/README.md) has all styles of the CSL project.

## Documentation

- [Switching from another processor](docs/migrating.md), with the calls of citeproc-js and citeproc-py next to those of citeprocx
- [Output formats](docs/output-formats.md) and what they need from the document around them
- [Packages for other languages](docs/bindings.md): their common concepts, platforms, speed and security
- [Differences from citeproc-js](docs/behaviour.md) in the rendered text, with the reasons
- [Comparison with other processors](docs/engine-comparison.md)
- [Changelog](CHANGELOG.md)

The Rust interface is described on [docs.rs](https://docs.rs/citeprocx), the C interface in [its header](crates/ffi/include/citeprocx.h).

## Goals

- Complete support of CSL 1.0.2 and of the CSL-M extensions for legal and multilingual citations
- Live editing of documents as well as rendering them in one go
- High speed, low memory use, and safe handling of untrusted styles and data
- Packages that feel native to each language

## Layout

- [`crates/core`](crates/core): the processor. It does no file, network or environment access and contains no `unsafe` code.
- [`crates/ffi`](crates/ffi/README.md): the library for C and C++, the only part with `unsafe` code
- [`bindings`](docs/bindings.md): the packages for all other languages, with [cases](bindings/cases/README.md) that all of them have to pass
- [`examples`](examples): programs in C and C++
- [`conformance`](conformance/README.md): tools that compare CSL engines, for development only
- [`fuzz`](fuzz/README.md): fuzzers for the parsers, for rendering and for the C interface, for development only

[docs/releasing.md](docs/releasing.md) describes how a release is made.

## Security

Please report vulnerabilities privately, as described in the [security policy](SECURITY.md).

## Contributing

If a document looks different than with citeproc-js, `conformance reduce` [makes it small](conformance/README.md#reducing-a-document-with-a-difference), so that the reason can be seen. Such a small document also makes a good bug report.

citeproc-js (CPAL or AGPL) and citeproc-rs (MPL-2.0) may be run and compared, but their source code must not be copied or translated into this project. Test data without a permissive licence is downloaded, never committed.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option. Unless you state otherwise, any contribution you submit for inclusion is dual licensed as above, without additional terms.
