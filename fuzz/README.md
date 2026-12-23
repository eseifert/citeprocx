# Fuzzers

The fuzzers feed random variations of styles, locales and reference data to the parsers and look for panics, hangs and excessive memory use. They need a nightly toolchain and [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz). Run them from the root of the repository:

```sh
mkdir -p fuzz/corpus/style
cargo +nightly fuzz run style -s none fuzz/corpus/style fuzz/seeds/style -- -max_total_time=60 -rss_limit_mb=1024 -timeout=5 -max_len=65536
```

The targets are `style`, `locale` and `references`. New inputs go to `fuzz/corpus`, inputs that fail to `fuzz/artifacts`. Neither is committed. An input that fails should become a test.

`-s none` turns the address sanitizer off. The core has no `unsafe` code, so the sanitizer would only cost time.

`seeds` holds a few files written for this purpose. For longer runs, append more directories with examples, such as `target/upstream/styles` or `target/upstream/locales` after `conformance fetch`. Do not copy those files into the repository.

The fuzzers are a workspace of their own, so that their dependencies stay out of the main one. `libfuzzer-sys` contains code under the NCSA licence, which `deny.toml` allows for this crate only.
