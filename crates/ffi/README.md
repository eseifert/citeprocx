# C library

`libciteprocx` gives C programs, and bindings for other languages, the [citeprocx](../../README.md) processor. [`citeprocx.h`](include/citeprocx.h) describes every function and starts with the rules that all of them follow.

## Installation

To build the library, you need Rust and [cargo-c](https://github.com/lu-zero/cargo-c):

```sh
cargo cinstall -p citeprocx-ffi --profile release-capi --prefix /usr/local
```

With pkg-config:

```sh
cc cite.c $(pkg-config --cflags --libs citeprocx) -o cite
```

Before 1.0.0, a new minor version can be incompatible, so the name that the dynamic linker looks for contains it, as in `libciteprocx.so.0.1`. `CPX_ABI_VERSION` changes with every incompatible change of the functions.

## Use

[`examples/c/cite.c`](../../examples/c/cite.c) is a complete program. The steps are always the same:

1. Read a style. If it only names a parent, load that one instead.
2. Read the locale files that the style lists. The library never opens files itself.
3. Make a document with both and one of the output formats.
4. Add references, either as CSL-JSON or field by field.
5. Add citations, update the document, and read the texts. After each further change, the update says which texts are new.

## Development

This is the only crate with `unsafe` code. The header is made by [cbindgen](https://github.com/mozilla/cbindgen) from the Rust code and is in the repository, so that every change of the interface can be reviewed:

```sh
cbindgen --config crates/ffi/cbindgen.toml --crate citeprocx-ffi --output crates/ffi/include/citeprocx.h
```

The Rust tests call the functions as a C program would and also run under Miri, which finds memory errors, leaks and data races:

```sh
cargo +nightly miri test -p citeprocx-ffi
```

A script builds the example with sanitizers and runs it:

```sh
cargo cinstall -p citeprocx-ffi --prefix "$PWD/target/prefix" --libdir lib
crates/ffi/tests/run.sh "$PWD/target/prefix"
```
