# citeprocx

[![CI](https://github.com/eseifert/citeprocx/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/eseifert/citeprocx/actions/workflows/ci.yml?query=branch%3Amain)
[![crates.io](https://img.shields.io/crates/v/citeprocx)](https://crates.io/crates/citeprocx)
[![Documentation](https://img.shields.io/docsrs/citeprocx)](https://docs.rs/citeprocx)
[![Minimum Rust version](https://img.shields.io/crates/msrv/citeprocx)](https://github.com/eseifert/citeprocx/blob/main/Cargo.toml)
[![Licence: MIT or Apache-2.0](https://img.shields.io/badge/licence-MIT%20or%20Apache--2.0-blue)](#licence)

A processor for the [Citation Style Language](https://citationstyles.org/) in Rust. It turns bibliographic data and a citation style into formatted citations and bibliographies.

**Status:** version 0.1, whose interface can still change. It can be used from Rust, C and C++; [packages for other languages](docs/bindings.md) are planned. It supports CSL 1.0.2 and the CSL-M extensions, renders whole documents, and after an edit only what has changed. The [output](docs/output-formats.md) is HTML, plain text, LaTeX, Typst, RTF, Markdown or reStructuredText.

## How it compares

citeproc-js is the implementation that the results are measured against. The [comparison](docs/engine-comparison.md) has the conditions and ten more engines.

| | citeprocx 0.1.0 | citeproc-js 2.5.0 |
|---|---:|---:|
| Tests of the CSL project passed | 833 of 845 | 841 of 845 |
| Tests of CSL-M passed | 284 of 309 | 294 of 309 |
| 1,000 references in APA | 38 ms | 4.0 s |
| Peak memory for them | 6.6 MB | 201 MB |
| One more citation in a document with 500, APA | 0.23 ms | 3.8 ms |

Over all 2,867 published styles that both can render, 94% of the citations and entries are the same. Nine of the failed tests differ on purpose, mostly because the specification says something else than the test. [docs/behaviour.md](docs/behaviour.md) lists the differences.

## Quick start

The [README of the crate](crates/core/README.md#quick-start) shows how to render a document from a style, a locale and references, and how to edit it. The example there is part of the tests. For C and C++, there is a [library](crates/ffi/README.md) with [examples](examples).

## Goals

- Complete support of CSL 1.0.2 and of the CSL-M extensions for legal and multilingual citations
- Live editing of documents as well as rendering them in one go
- High speed, low memory use, and safe handling of untrusted styles and data
- Idiomatic packages for Python, Ruby, PHP and Java on top of the C interface, and WebAssembly for JavaScript, TypeScript and Go

## Layout

- [`crates/core`](crates/core): the processor. It does no file, network or environment access and contains no `unsafe` code.
- [`crates/ffi`](crates/ffi/README.md): the library for C and C++, the only part with `unsafe` code
- [`examples`](examples): programs in C and C++
- [`conformance`](conformance/README.md): tools that compare CSL engines, for development only
- [`fuzz`](fuzz/README.md): fuzzers for the parsers, for rendering and for the C interface, for development only

All changes are listed in the [changelog](CHANGELOG.md). [docs/releasing.md](docs/releasing.md) describes how a release is made.

## Security

Please report vulnerabilities privately, as described in the [security policy](SECURITY.md).

## Contributing

citeproc-js (CPAL or AGPL) and citeproc-rs (MPL-2.0) may be run and compared, but their source code must not be copied or translated into this project. Test data without a permissive licence is downloaded, never committed.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option. Unless you state otherwise, any contribution you submit for inclusion is dual licensed as above, without additional terms.
