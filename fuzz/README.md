# Fuzzers

The fuzzers feed random variations of styles, locales and reference data to the processor and look for panics, hangs and excessive memory use. They need a nightly toolchain and [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz). Run them from the root of the repository:

```sh
mkdir -p fuzz/corpus/style
cargo +nightly fuzz run style -s none fuzz/corpus/style fuzz/seeds/style -- -max_total_time=60 -rss_limit_mb=1024 -timeout=5 -max_len=65536
```

The targets are `style`, `locale` and `references` for the parsers, and `render` for citations and bibliography entries. An input for `render` is a style with the references in JSON directly behind `</style>`. All bytes behind the last `]` are edits of the document, three for each. After them, the document must look like a fresh one with the same content. This target also checks that the HTML has only the tags of the writer, nested properly, and that all other text is escaped. The length of the input chooses one of the other formats, in which nothing from the input may have a meaning either, and whether there are links. These must lead to a website and must not contain a character that could end them.

The target `csl_m` does the same for the parts of CSL-M that come from the caller. Its input is a style, a module, a line with lists of short forms in JSON, and the references; the bytes behind the last `]` choose the versions for texts in several languages. An open document that gets all of these later must look like a fresh one.

The target `ffi` calls the functions of the C interface in the order and with the arguments that the bytes of its input choose. Its seeds are such inputs, and the styles that it uses. Run it with the address sanitizer, so without `-s none`, because memory errors are what it looks for:

```sh
mkdir -p fuzz/corpus/ffi
cargo +nightly fuzz run ffi fuzz/corpus/ffi fuzz/seeds/ffi -- -max_total_time=60 -rss_limit_mb=1024 -timeout=5 -max_len=2048
```

New inputs go to `fuzz/corpus`, inputs that fail to `fuzz/artifacts`. Neither is committed. An input that fails should become a test.

`-s none` turns the address sanitizer off. The core has no `unsafe` code, so for the other targets the sanitizer would only cost time.

`seeds` holds a few files written for this purpose. For longer runs, append more directories with examples, such as `target/upstream/styles` or `target/upstream/locales` after `conformance fetch`. Do not copy those files into the repository.

The fuzzers are a workspace of their own, so that their dependencies stay out of the main one. `libfuzzer-sys` contains code under the NCSA licence, which `deny.toml` allows for this crate only.
