# Comparison with other CSL processors

These tables compare citeprocx with the processors that exist for C, C++, Python, Ruby, PHP, Java, Go, Haskell, JavaScript, TypeScript and Rust. All of them ran on the same inputs with the tools in [conformance](../conformance/README.md), which also pin their versions. Read the [conditions](#conditions) before you quote a figure.

## All processors

The document has 200 references, each cited once, plus the bibliography. The rank follows the time for APA, and the best values are bold. The test suite is the official one of the CSL project with 845 tests. The CSL-M tests are the 309 in the repository of citeproc-js whose styles are written in CSL-M, the extension for legal and multilingual citations.

| Rank | Engine | Language | Version | Test suite | CSL-M tests | APA | Chicago notes | IEEE | Peak memory |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|
| 1 | **citeprocx** | Rust | 0.6.0 | 833 (98.5%) | 284 (91.9%) | **9.3 ms** | **15 ms** | **4.4 ms** | **4.8 MB** |
| 2 | [citeproc-go](https://github.com/signalridge/citeproc-go) | Go | cb70ebc | 828 (97.9%) | 69 (22.3%) | 30 ms | 50 ms | 19 ms | 18 MB |
| 3 | [citeproc-rs-fork](https://github.com/ABorakati/citeproc-rs) | Rust | be06f97 | 813 (96.2%) | 140 (45.3%) | 115 ms | 505 ms | 27 ms | 45 MB |
| 4 | [weavon](https://github.com/weavon/weavon) | Rust | 0.3.2 | 757 (89.5%) | 33 (10.6%) | 118 ms | 171 ms | 52 ms | 20 MB |
| 5 | [citeproc-haskell](https://github.com/jgm/citeproc) | Haskell | 0.14.3 | 779 (92.1%) | 33 (10.6%) | 178 ms | 245 ms | 54 ms | 61 MB |
| 6 | [hayagriva](https://github.com/typst/hayagriva) | Rust | 5e8b918 | 625 (73.9%) | 53 (17.1%) | 261 ms | 715 ms | 39 ms | 12 MB |
| 7 | [citeproc-php](https://github.com/pkp/citeproc-php) | PHP | 2.7.1 | 432 (51.1%) | 18 (5.8%) | 424 ms | fails | 115 ms | 30 MB |
| 8 | [citeproc-js](https://github.com/zotero/citeproc-js) | JavaScript | 2.5.0 | **841 (99.5%)** | **294 (95.1%)** | 918 ms | 1633 ms | 363 ms | 167 MB |
| 9 | [citeproc-java](https://github.com/michel-kraemer/citeproc-java) | Java | 3.3.0 | 467 (55.2%) | 32 (10.3%) | 1000 ms | 1536 ms | 522 ms | 464 MB |
| 10 | [citeproc-ts](https://codeberg.org/fiduswriter/citeproc-ts) | JavaScript | 0.2.5 | **841 (99.5%)** | 276 (89.3%) | 1075 ms | 2042 ms | 416 ms | 183 MB |
| 11 | [citeproc-ruby](https://github.com/inukshuk/citeproc-ruby) | Ruby | 2.3.0 | 606 (71.7%) | 29 (9.3%) | 2386 ms | 4329 ms | fails | 41 MB |
| 12 | [citeproc-py](https://github.com/citeproc-py/citeproc-py) | Python | 0.13.2 | 575 (68.0%) | 53 (17.1%) | 11008 ms | 31988 ms | 1060 ms | 30 MB |
| – | [citeproc-rs-wasm](https://github.com/zotero/citeproc-rs) | JavaScript (WASM) | 0.2.0 | 731 (86.5%) | 0 (0.0%) | fails | fails | fails | – |

citeprocx passes eight tests fewer than citeproc-js: it fails nine that citeproc-js passes, and passes one that citeproc-js fails. All nine differ on purpose. In five of them the expected result contradicts the text of the specification. One expects the address `https://doi.org/https://doi.org/…`, which leads nowhere. In the other three the specification is silent, and citeprocx keeps spaces as the user typed them, returns an empty text instead of an error message, or leaves out a space at the start of an entry. [behaviour.md](behaviour.md) lists the differences. Both fail another three tests.

## Published styles

The tests of the suite use small styles that were written for them. This comparison renders one document with 14 references and 11 citations in every independent style that the CSL project publishes, and counts the texts that are equal to those of citeproc-js.

| Engine | Whole styles (2,867) | Citations | Entries |
|---|---:|---:|---:|
| citeproc-rs-fork | 2,652 (92.5%) | 99.2% | 99.5% |
| citeprocx 0.6.0 | 1,804 (62.9%) | 94.7% | 94.4% |
| citeproc-haskell | 710 (24.8%) | 87.2% | 85.6% |
| weavon | 674 (23.5%) | 87.0% | 84.8% |
| hayagriva | 0 | 61.4% | 57.5% |

This measures how close an engine is to citeproc-js, not to the specification. Many of the differences of citeprocx are [on purpose](behaviour.md). citeproc-js itself fails on two styles, which are left out. One citation has a prefix and a suffix, which hayagriva cannot express, so none of its whole documents can match.

## Large documents and edits

These documents have 1,000 references, each cited once, plus the bibliography. The other processors are left out, because the slowest one needs minutes for them.

| Engine | APA | Chicago notes | IEEE | Peak memory (APA) |
|---|---:|---:|---:|---:|
| citeprocx | 0.039 s | 0.057 s | 0.017 s | 6.4 MB |
| weavon | 0.61 s | 0.80 s | 0.24 s | 56 MB |
| citeproc-rs-fork | 0.67 s | 2.6 s | 0.13 s | 121 MB |
| citeproc-haskell | 0.85 s | 1.1 s | 0.28 s | 101 MB |
| hayagriva | 1.5 s | 3.7 s | 0.21 s | 22 MB |
| citeproc-js | 4.2 s | 8.6 s | 1.3 s | 200 MB |

| | citeprocx | citeproc-js | citeproc-rs-fork | citeproc-haskell | hayagriva | weavon |
|---|---:|---:|---:|---:|---:|---:|
| One more citation at the end of a document with 500, APA | 0.23 ms | 3.8 ms | 12 ms | no edits | no edits | no edits |
| 5,000 references, APA | 0.20 s, 15 MB | – | 3.4 s, 580 MB | 5.1 s, 349 MB | 9.9 s, 87 MB | stops with `WorkLimit` |

All times of citeprocx are for HTML. The other output formats take 4% less to 13% more.

## Conditions

- **Time** is that of the fastest of up to five rounds and includes parsing the style, but not the start of the process. Every round is a new process, so engines with a JIT compiler do not reach their full speed. Slow engines had fewer rounds, and the slowest only one: citeproc-py for APA and Chicago, citeproc-js for 1,000 references in Chicago, and hayagriva and citeproc-haskell for 5,000 references.
- **Peak memory** is that of the whole process with the runtime of its language. In the first table it is the largest of the three styles.
- **Machine:** AMD Ryzen 7 4800H with 16 threads at 2.9 GHz, on 2026-12-26. A browser played a video, and other programs ran at times. A measurement was repeated if they used more than 8% of the processor time meanwhile. Engines that are as close as citeproc-rs-fork and weavon cannot be ranked by this. citeprocx followed on 2026-12-27, twice under the same conditions, and the tables have the better time. Version 0.5.0 took the same time as on the day before, within 2%.
- **citeprocx** ran as the commit `8519076`, whose processor is the one of version 0.6.0.
- The fork of citeproc-rs ran without its optional multi-threading.

### Different work

- citeproc-haskell is the library with which pandoc renders citations. Its runtime has the same options as that of pandoc, but it gets its references as CSL-JSON and returns HTML, so the times are not those of pandoc. pandoc 3.14 contains version 0.14.2.
- citeproc-php, citeproc-java and citeproc-ruby do not tell ambiguous cites apart in APA, which saves them time.
- citeproc-php refuses the Chicago style because of `page-range-format="chicago-16"`. citeproc-ruby returns empty citations for IEEE. The released WebAssembly package of citeproc-rs dates from 2021 and refuses all three styles, because it does not know newer variables and types. Its fork in the table does.
- No engine for C or C++ was found. [front-matter/citeproc](https://github.com/front-matter/citeproc) for Go states that it does not work yet. Packages that only wrap citeproc-js or hayagriva are left out.

### Test suite

- Different spellings of the same HTML count as equal, for example `<i>` and `<span style="font-style: italic">`. An empty text counts as equal to the message that citeproc-js writes when a style renders nothing for a reference.
- Many tests describe what citeproc-js does, including its extensions. An engine can follow the specification and fail some of them.
- Where a test edits a document, the engines for Go, Haskell, Java, PHP, Python, Ruby and WebAssembly get the finished document, because their adapters do not edit. The suite also marks which citations an edit has changed. Only citeproc-js, citeproc-ts and citeproc-rs-fork are held to these marks.
- citeproc-haskell and citeproc-py use their own copies of the locales, all others those of the CSL project.
- citeproc-go states 827 passed tests itself. The additional one here comes from the rule about empty texts.
- citeproc-haskell comes with the test suite itself and lists the tests that it fails. This explains 55 of its 66 failures here. For the other eleven, it has expected results of its own.
- citeproc-js fails four tests: `bugreports_ChicagoAuthorDateLooping`, `decorations_Baseline`, `disambiguate_InitializeWithButNoDisambiguation` and `number_PlainHyphenOrEnDashAlwaysPlural`.
- About 15 of the 32 failures of citeproc-rs-fork come from how it treats citations without a document, where it does not share numbers and year suffixes between them. Five others set a cite position, which its interface does not accept.

### Tests of CSL-M

- They were written for citeproc-js, and part of them test its own options instead of CSL-M. citeproc-js fails 15 of them itself.
- citeprocx fails 25 tests. citeproc-js fails 11 of these too, among them two that need the abbreviation lists of Jurism and two that expect a term which the locale files have changed since. Another 11 want persons grouped with their institutions, which citeproc-js only does with an option that is off by default. The last three differ on purpose, two of them because the expected result contradicts the specification. `known-failures-csl-m.json` in [conformance](../conformance) names every test with its reason.
- A pass does not show that an engine supports CSL-M, because some of the styles hardly use it. Several engines stop at its elements: hayagriva, weavon, citeproc-haskell, citeproc-java, citeproc-ruby, citeproc-php and citeproc-py end with an error in 37 to 97 of the tests.
- 52 tests come with abbreviation lists, options, preferred languages or affixes. The adapters of citeproc-js and citeproc-ts pass all of these on, that of citeprocx all but the options, and the others none. The same three adapters get the style modules for jurisdictions.
- citeproc-rs-wasm refuses the version number of CSL-M and therefore every style.

## Why citeprocx has a core of its own

This comparison began on 2026-12-23 with the question whether citeprocx should adapt an existing engine in Rust. No engine with a permissive licence was close to its goals for conformance and speed, and none supports CSL-M, so it became a new one. Three things were learned from the others:

- A fixed limit on work rejects legitimate documents. weavon allows a set number of steps for each document and so fails at 5,000 references. The limits of citeprocx grow with the number of references and citations.
- References without an author are a common cause of differences. weavon sorts them first instead of by title, which then changes every later citation number.
- The capital letter at the start of a note (`Ibid.`) is missing from the permissive engines. citeprocx adds it in the core.
