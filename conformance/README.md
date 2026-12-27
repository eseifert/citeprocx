# Conformance tools

These tools run CSL engines on the same inputs and score them with the same rules. They are for development only and are not published.

## Requirements

Linux, Rust, git, [Deno](https://deno.com/) for citeproc-js, and [bubblewrap](https://github.com/containers/bubblewrap). Every engine runs in a bubblewrap sandbox with no network and a read-only file system.

## Usage

```sh
cargo run --release -p conformance -- fetch                    # download the pinned test data
cargo run --release -p conformance -- build                    # build the Rust engine adapters, also that of citeprocx
cargo run --release -p conformance -- check --warnings         # read all styles, locales and test data with citeprocx
cargo run --release -p conformance -- cases                    # run the cases for the packages of all languages
cargo run --release -p conformance -- corpus citeprocx         # run the cases of this project in `corpus`
cargo run --release -p conformance -- corpus citeproc-js       # check what they say about citeproc-js
cargo run --release -p conformance -- corpus --export DIRECTORY  # write them as files for the test suite
cargo run --release -p conformance -- suite citeprocx          # run the official test suite
cargo run --release -p conformance -- suite weavon sort_       # show the differences of some tests
cargo run --release -p conformance -- csl-m citeprocx          # run the tests of CSL-M
cargo run --release -p conformance -- styles weavon hayagriva  # compare with citeproc-js over all styles
cargo run --release -p conformance -- csl-m-styles citeprocx   # the same for the published styles of CSL-M
cargo run --release -p conformance -- reduce citeprocx FILE    # make a document with a difference small
cargo run --release -p conformance -- random citeprocx 1 200   # do so for random documents in 200 styles
cargo run --release -p conformance -- changes v0.6.0           # list how the texts differ from an older version
cargo run --release -p conformance -- bench weavon apa 1000    # measure time and memory
cargo run --release -p conformance -- bench citeprocx apa 500 append  # add the citations one by one and time the last ones
cargo run --release -p conformance -- prepare                  # install the engines for other languages
cargo run --release -p conformance -- ranking                  # compare the conformance, speed and memory of all engines
```

Details of each run are written to `target/conformance`. The answers of citeproc-js are kept in `target/conformance/reference` and used again as long as the styles, the references, the locales, citeproc-js and its adapter are the same. Delete the directory to compute them again.

## How it works

Each engine has a small adapter in `engines` that reads one JSON job per line and writes one JSON answer per line. `engines.json` lists the commands. The Rust adapters are separate workspaces, so that the dependencies of other engines never enter our own dependency graph. Only the adapter of citeprocx belongs to the workspace. After a change to the processor, `CARGO_TARGET_DIR=target/engines/citeprocx cargo build --release -p engine-citeprocx` builds it alone.

The adapters for engines in other languages render whole documents and single citations, but no edits. For them, `suite` applies the editing steps of a fixture itself and sends the resulting document (`"steps": false` in `engines.json`). `prepare` runs the `prepare.sh` of each, which installs a pinned version below `target/engines` and does not touch the system. This needs uv, RubyGems, a JDK, Go, Podman and curl. If only one is of interest, `sh prepare.sh DIRECTORY` in its directory installs it alone.

`ranking` runs one engine after the other and prints a Markdown table with the results of the official test suite and of the tests of CSL-M, the time for three styles and the peak memory. The machine should be idle and not limited to a lower clock speed. Time covers everything from the style as XML and the references as JSON to the finished texts, but not the start of the process. Peak memory is that of the whole process including its runtime, read from outside in the same way for all engines. An engine that fails or leaves out a text gets no time.

`upstream.json` pins the exact commits of the test suite, locales, styles, CSL-M styles and modules, and citeproc-js. Update the test suite and the locales together, because locale changes alter expected results. All engines use the same pinned locale files, except citeproc-haskell and citeproc-py, which bring their own.

A test passes if the text is identical after ignoring white space around block tags, the spelling of character entities (`&#38;` or `&amp;`), and for engines without live editing the marks for changed citations.

## Reducing a document with a difference

A document from a bug report often has dozens of references, of which one or two matter. `reduce ENGINE FILE` renders it with citeproc-js and another engine, and leaves out citations, references, fields and names as long as the difference stays the same. What is left shows where to look. It takes a few seconds, or up to one and a half minutes for 100 references, and needs `fetch` and `build` once before.

If the document has several kinds of differences, each gets a small document of its own. Several files can follow each other, and kinds that they share are shown once. Texts that differ in the same way, apart from numbers and capitalized words, are of the same kind. Bibliography entries are compared with those of the same reference, and a different order of the entries is a kind of its own.

The file describes the document in JSON:

```json
{
  "style": "apa",
  "lang": "en-GB",
  "items": [
    { "id": "maps", "type": "book", "title": "Harbour maps", "issued": { "date-parts": [[2005, 2, 28]] } }
  ],
  "citations": [
    [{ "id": "maps", "locator": "12", "label": "page" }],
    [{ "id": "maps", "prefix": "see " }]
  ]
}
```

| Key | Content |
|---|---|
| `style` | The name of a style in the repository of CSL, or the path of a `.csl` file, relative to the JSON file |
| `lang` | The language of the document. Without it, the style decides |
| `items` | The references in CSL JSON |
| `citations` | A list of citations, each with its cites as in citeproc-js. Without it, each reference is cited once. In a note style, each citation stands in a note of its own |
| `notes` | The number of the note for each citation, as in `[1, 1, 3]`. Several can stand in the same note, and notes without a citation are left out, which matters for "ibid." and `near-note` |

This is a result for the style `victoria-university-harvard`. The first line names the kind by the first two pieces that differ, with the text of citeproc-js on the left, any number as `9` and any capitalized word as `Xx`. The last line is the small document. It can be saved as a file and given to `reduce` again, for example after a change to the processor.

```
--- '' > ',', '9a' > 'Xx 9'
citeproc-js: (Smith & Doe 2005a)
citeprocx:   (Smith & Doe, Jane 2005)
{"style":"victoria-university-harvard","items":[{"id":"maps","type":"book","issued":{"date-parts":[[2005]]},"author":[{"family":"Smith","given":"Adam"},{"family":"Doe","given":"Jane"}]},{"id":"tides","type":"article-journal","issued":{"date-parts":[[2005]]},"author":[{"family":"Smith","given":"Adam"},{"family":"Doe","given":"John"}]}],"citations":[[{"id":"maps"}],[{"id":"tides"}]],"lang":"en-GB"}
```

A difference is not always a fault of the other engine. These steps settle one:

1. Look for it in [docs/behaviour.md](../docs/behaviour.md), which lists the known differences of citeprocx with their reasons.
2. If it is not there, find out which text is right. The order is: what the specification of CSL says, the test suite, the output of citeproc-js.
3. Add a case to [`corpus`](corpus/README.md) with the smallest style that still shows it. `reduce` leaves the style as it is, so take over the few elements that matter by hand.
4. Fix citeprocx, or add a line to `docs/behaviour.md` that says why it differs.

Do not look into the source code of citeproc-js for the reason. Its licence does not fit to the one of citeprocx, so only its output may be used.

### Random documents

`random ENGINE SEED COUNT [LANG]` finds differences without a document. It makes one random document for each of COUNT random styles, compares them with citeproc-js and reduces the 30 most common kinds of differences, those that show in the most styles first. The same seed always gives the same documents. Each has a random language unless LANG is given, such as `de-DE`. In half of the note styles, some notes have two citations and others none. 200 styles took 46 seconds on a machine with 16 threads that was busy with other work. `random-csl-m` does the same with the 45 styles of `csl-m-styles`.

The references are put together from [`data/random.json`](data/random.json). There, a variable has the share of references with it in percent and then its possible values. More values there find more differences, so add those that caused trouble elsewhere, and remove those that only show a known difference, because it hides others. The first group of types is for all references, and the others add to it.

Many kinds that it shows are known, because `docs/behaviour.md` lists them or because citeproc-js has a fault there.

## Changes of the text since an older version

`changes REVISION` lists how citeprocx renders texts differently than an older version, a tag or a commit. It is for the list in [docs/text-changes.md](../docs/text-changes.md), and shows before a release whether a text has changed by accident. The older version is unpacked to `target/engines` and built with its own adapter and locales. This took a minute for version 0.5.0 on a machine with 16 threads.

The first table has a row for each case in [`corpus`](corpus/README.md) that the older version answers differently, with the reason that the case gives. The number of styles comes from the references of the case. They are completed to whole articles and books, because most styles would not show a field that stands alone, and are then rendered in all styles. A change without a case is missing there, which is one more reason to add one.

The second table is for changes that nobody has intended. It compares the sample document and a random one in all styles, as `random` makes them. Each row needs a reason: a change of the first table, or a fault. The small documents that show them are in `target/conformance`.

Bibliography entries are only compared by their reference if the adapter of the older version names them, which it does since 0.6.0. Before that, their order decides, so some rows for older versions are wrong.

## Own test cases

[`corpus`](corpus/README.md) has cases for behaviour that the test suite of CSL does not cover, with the answer of citeproc-js if it differs. They need no downloads, so `cargo test` runs them as well. A commit that settles such a question adds a case.

## Tests of CSL-M

A job can have the language of the document as `lang`, which only the adapters of citeprocx and citeproc-js use. The others render in the language of the style.

`csl-m` runs the 309 tests in the repository of citeproc-js whose styles are written in CSL-M. They come with more than the official tests: abbreviation lists, preferred languages, affixes for translated texts, and options of citeproc-js. The jobs contain them as `abbreviations`, `languages`, `affixes` and `options`. Unless `modules` is false, the adapters may read the style modules for jurisdictions from `target/upstream/csl-m-modules`.

Most of these tests do not say which version of a translated field they want, although citeproc-js shows the original unless it is told otherwise. With transliterated names and titles, translated publishers and places, and a translation behind each title, citeproc-js gives the expected results. So the jobs ask for this if a test has no setting of its own.

citeproc-js itself passes 294 of them. Of the other 15, at least two need the abbreviation lists of Jurism, which are not part of the tests, and several expect older versions of the locale files, such as "tran." instead of "trans.".

The tests use small styles written for them. `csl-m-styles` renders one document with cases, statutes, treaties and Japanese references in the 45 published styles for Jurism, with the style modules. 30 of these styles are written in CSL-M, the others in plain CSL. citeprocx agrees with citeproc-js on 1,097 of 1,170 citations and 881 of 944 entries. A part of the differences comes from the data of Jurism in plain styles, where citeprocx only does what CSL 1.0.2 says. Most of the others are listed in [docs/behaviour.md](../docs/behaviour.md), or depend in citeproc-js on what it has rendered before. Not explained is why citeproc-js hides the text that `jm-vis-moot-1` shows for treaties without a style module.

## Known failures

`known-failures.json` lists the tests of the CSL project that citeprocx fails, under the reason for each, and `known-failures-csl-m.json` does the same for those of CSL-M. There, "accepted" marks the tests that are not meant to pass. `suite citeprocx` and `csl-m citeprocx` end with an error if any other test fails, and also if a listed test passes, so the list can only be right or be noticed. A commit that makes tests pass removes them from the list. The number of failures must not grow, unless a deviation is on purpose and stands in [docs/behaviour.md](../docs/behaviour.md).

## Licences of the test data

The test suite states no licence, citeproc-js is CPAL or AGPL, and the styles and locales are CC BY-SA 3.0. The CSL-M modules declare CC0 for the repository but CC BY-SA 3.0 in each file, so they are treated as CC BY-SA. They are downloaded to `target/upstream` and must not be committed. `data/sample.json`, `data/legal.json` and `data/random.json` were written for this project, and the people and cases in them are invented.
