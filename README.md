# citeprocx

A processor for the [Citation Style Language](https://citationstyles.org/) in Rust. It turns bibliographic data and a citation style into formatted citations and bibliographies.

**Status:** early versions, whose interface can still change. The processor reads styles, locales and references and renders whole documents with citations and a bibliography, and after an edit only what it can change. It supports the CSL-M extensions, including the style modules for jurisdictions, fields in several languages and abbreviation lists. It can be used from Rust, and there are no bindings for other languages yet. There are also tools that compare CSL engines with each other and with the official test suite (see [conformance](conformance/README.md) and the [first results](docs/engine-comparison.md)).

## Quick start

The [README of the crate](crates/core/README.md#quick-start) shows how to render a document from a style, a locale and references, and how to edit it. The example there is part of the tests.

## Goals

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- Live editing of documents as well as rendering them in one go
- High speed, low memory use, and safe handling of untrusted styles and data
- A C interface with idiomatic bindings for C++, Python, Ruby, PHP and Java, and WebAssembly for JavaScript, TypeScript and Go

## Layout

- [`crates/core`](crates/core): the processor. It does no file, network or environment access and contains no `unsafe` code.
- [`conformance`](conformance/README.md): tools that compare CSL engines, for development only
- [`fuzz`](fuzz/README.md): fuzzers for the parsers and for rendering, for development only

How a release is made is described in [docs/releasing.md](docs/releasing.md).

Differences from citeproc-js are listed in [docs/behaviour.md](docs/behaviour.md), and all changes in the [changelog](CHANGELOG.md).

## Security

Please report vulnerabilities privately, as described in the [security policy](SECURITY.md).

## Contributing

citeproc-js (CPAL or AGPL) and citeproc-rs (MPL-2.0) may be run and compared, but their source code must not be copied or translated into this project. Test data without a permissive licence is downloaded, never committed.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option. Unless you state otherwise, any contribution you submit for inclusion is dual licensed as above, without additional terms.
