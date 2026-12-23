# C library

`libciteprocx` gives C programs, and bindings for other languages, the [citeprocx](../../README.md) processor. [`citeprocx.h`](include/citeprocx.h) describes every function and starts with the rules that all of them follow.

## Development

This is the only crate with `unsafe` code. The header is made by [cbindgen](https://github.com/mozilla/cbindgen) from the Rust code and is in the repository, so that every change of the interface can be reviewed:

```sh
cbindgen --config crates/ffi/cbindgen.toml --crate citeprocx-ffi --output crates/ffi/include/citeprocx.h
```

The Rust tests call the functions as a C program would and also run under Miri, which finds memory errors, leaks and data races:

```sh
cargo +nightly miri test -p citeprocx-ffi
```
