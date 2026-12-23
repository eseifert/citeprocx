# Conformance tools

These tools run CSL engines on the same inputs and score them with the same rules. They are for development only and are not published.

## Requirements

Linux, Rust, git, [Deno](https://deno.com/) for citeproc-js, and [bubblewrap](https://github.com/containers/bubblewrap). Every engine runs in a bubblewrap sandbox with no network and a read-only file system.

## Usage

```sh
cargo run --release -p conformance -- fetch                    # download the pinned test data
cargo run --release -p conformance -- build                    # build the Rust engine adapters, also that of citeprocx
cargo run --release -p conformance -- check --warnings         # read all styles, locales and test data with citeprocx
cargo run --release -p conformance -- suite citeprocx          # run the official test suite
cargo run --release -p conformance -- suite weavon sort_       # show the differences of some tests
cargo run --release -p conformance -- styles weavon hayagriva  # compare with citeproc-js over all styles
cargo run --release -p conformance -- bench weavon apa 1000    # measure time and memory
```

Details of each run are written to `target/conformance`.

## How it works

Each engine has a small adapter in `engines` that reads one JSON job per line and writes one JSON answer per line. `engines.json` lists the commands. The Rust adapters are separate workspaces, so that the dependencies of other engines never enter our own dependency graph. Only the adapter of citeprocx belongs to the workspace. After a change to the processor, `CARGO_TARGET_DIR=target/engines/citeprocx cargo build --release -p engine-citeprocx` builds it alone.

`upstream.json` pins the exact commits of the test suite, locales, styles, CSL-M styles and modules, and citeproc-js. Update the test suite and the locales together, because locale changes alter expected results. All engines use the same pinned locale files.

A test passes if the text is identical after ignoring white space around block tags, the spelling of character entities (`&#38;` or `&amp;`), and for engines without live editing the marks for changed citations.

## Known failures

`known-failures.json` lists the tests that citeprocx fails, under the reason for each. `suite citeprocx` ends with an error if any other test fails, and also if a listed test passes, so the list can only be right or be noticed. A commit that makes tests pass removes them from the list. The number of failures must not grow, unless a deviation is on purpose and stands in [docs/behaviour.md](../docs/behaviour.md).

The two large groups were sorted by a script: "need sorting" holds the tests whose result has all the expected words in another order while the style sorts. In the group that needs whole documents, every style or test uses at least one of the features named there, but it was not checked for each test that nothing else is wrong as well.

## Licences of the test data

The test suite states no licence, citeproc-js is CPAL or AGPL, and the styles and locales are CC BY-SA 3.0. The CSL-M modules declare CC0 for the repository but CC BY-SA 3.0 in each file, so they are treated as CC BY-SA. They are downloaded to `target/upstream` and must not be committed. `data/sample.json` was written for this project.
