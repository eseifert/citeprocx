# Comparison with other CSL processors

These tables compare citeprocx with the processors that exist for C, C++, Python, Ruby, PHP, Java, Go, JavaScript, TypeScript and Rust. All of them ran on the same inputs with the tools in [conformance](../conformance/README.md), which also pin their versions. Read the [conditions](#conditions) before you quote a figure.

## All processors

The document has 200 references, each cited once, plus the bibliography. The rank follows the time for APA, and the best values are bold. The test suite is the official one of the CSL project with 845 tests. The CSL-M tests are the 309 in the repository of citeproc-js whose styles are written in CSL-M, the extension for legal and multilingual citations.

| Rank | Engine | Language | Version | Test suite | CSL-M tests | APA | Chicago notes | IEEE | Peak memory |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|
| 1 | **citeprocx** | Rust | 0.4.0 | 832 (98.5%) | 284 (91.9%) | **9.2 ms** | **15 ms** | **4.2 ms** | **4.9 MB** |
| 2 | [citeproc-go](https://github.com/signalridge/citeproc-go) | Go | cb70ebc | 828 (97.9%) | 69 (22.3%) | 31 ms | 51 ms | 19 ms | 18 MB |
| 3 | [citeproc-rs-fork](https://github.com/ABorakati/citeproc-rs) | Rust | be06f97 | 813 (96.2%) | 140 (45.3%) | 115 ms | 491 ms | 27 ms | 45 MB |
| 4 | [weavon](https://github.com/weavon/weavon) | Rust | 0.3.2 | 757 (89.5%) | 33 (10.6%) | 116 ms | 171 ms | 52 ms | 20 MB |
| 5 | [hayagriva](https://github.com/typst/hayagriva) | Rust | 5e8b918 | 625 (73.9%) | 53 (17.1%) | 251 ms | 700 ms | 39 ms | 12 MB |
| 6 | [citeproc-php](https://github.com/pkp/citeproc-php) | PHP | 2.7.1 | 432 (51.1%) | 18 (5.8%) | 426 ms | fails | 115 ms | 30 MB |
| 7 | [citeproc-js](https://github.com/zotero/citeproc-js) | JavaScript | 2.5.0 | **841 (99.5%)** | **294 (95.1%)** | 890 ms | 1634 ms | 347 ms | 167 MB |
| 8 | [citeproc-ts](https://codeberg.org/fiduswriter/citeproc-ts) | JavaScript | 0.2.5 | **841 (99.5%)** | 276 (89.3%) | 1034 ms | 1978 ms | 392 ms | 182 MB |
| 9 | [citeproc-java](https://github.com/michel-kraemer/citeproc-java) | Java | 3.3.0 | 467 (55.2%) | 32 (10.3%) | 1061 ms | 1561 ms | 509 ms | 443 MB |
| 10 | [citeproc-ruby](https://github.com/inukshuk/citeproc-ruby) | Ruby | 2.3.0 | 606 (71.7%) | 29 (9.3%) | 2382 ms | 4449 ms | fails | 41 MB |
| 11 | [citeproc-py](https://github.com/citeproc-py/citeproc-py) | Python | 0.13.2 | 575 (68.0%) | 53 (17.1%) | 10886 ms | 32294 ms | 1075 ms | 31 MB |
| – | [citeproc-rs-wasm](https://github.com/zotero/citeproc-rs) | JavaScript (WASM) | 0.2.0 | 731 (86.5%) | 0 (0.0%) | fails | fails | fails | – |

citeprocx passes nine tests fewer than citeproc-js: it fails ten that citeproc-js passes, and passes one that citeproc-js fails. All ten differ on purpose. In six of them the expected result contradicts the text of the specification. One expects the address `https://doi.org/https://doi.org/…`, which leads nowhere. In the other three the specification is silent, and citeprocx keeps spaces as the user typed them, returns an empty text instead of an error message, or leaves out a space at the start of an entry. [behaviour.md](behaviour.md) lists the differences. Both fail another three tests.

## Published styles

The tests of the suite use small styles that were written for them. This comparison renders one document with 14 references and 11 citations in every independent style that the CSL project publishes, and counts the texts that are equal to those of citeproc-js.

| Engine | Whole styles (2,867) | Citations | Entries |
|---|---:|---:|---:|
| citeproc-rs-fork | 2,652 (92.5%) | 99.2% | 99.5% |
| citeprocx 0.4.0 | 1,804 (62.9%) | 94.7% | 94.4% |
| weavon | 674 (23.5%) | 87.0% | 84.8% |
| hayagriva | 0 | 61.4% | 57.5% |

This measures how close an engine is to citeproc-js, not to the specification. Many of the differences of citeprocx are [on purpose](behaviour.md). citeproc-js itself fails on two styles, which are left out. One citation has a prefix and a suffix, which hayagriva cannot express, so none of its whole documents can match.

## Large documents and edits

These documents have 1,000 references, each cited once, plus the bibliography. The other processors are left out, because the slowest one needs minutes for them.

| Engine | APA | Chicago notes | IEEE | Peak memory (APA) |
|---|---:|---:|---:|---:|
| citeprocx | 0.039 s | 0.058 s | 0.017 s | 6.4 MB |
| weavon | 0.61 s | 0.81 s | 0.24 s | 56 MB |
| citeproc-rs-fork | 0.67 s | 2.7 s | 0.13 s | 121 MB |
| hayagriva | 1.5 s | 3.8 s | 0.21 s | 22 MB |
| citeproc-js | 4.3 s | 8.9 s | 1.3 s | 200 MB |

| | citeprocx | citeproc-js | citeproc-rs-fork | hayagriva | weavon |
|---|---:|---:|---:|---:|---:|
| One more citation at the end of a document with 500, APA | 0.24 ms | 3.9 ms | 13 ms | no edits | no edits |
| 5,000 references, APA | 0.2 s, 15 MB | – | 3.5 s, 580 MB | 10.2 s, 88 MB | stops with `WorkLimit` |

All times of citeprocx are for HTML. The other output formats take 4% less to 13% more.

## Conditions

- **Time** is that of the fastest of up to five rounds and includes parsing the style, but not the start of the process. Every round is a new process, so engines with a JIT compiler do not reach their full speed. Slow engines had fewer rounds: citeproc-py one for APA and one for Chicago, citeproc-ruby two for each, and with 1,000 references citeproc-js two for APA and one for Chicago, citeproc-rs-fork two for Chicago.
- **Peak memory** is that of the whole process with the runtime of its language. In the first table it is the largest of the three styles.
- **Machine:** AMD Ryzen 7 4800H with 16 threads, idle apart from a desktop, on 2026-12-24. The load was between 1.4 and 8.5, which comes from the engines themselves. Engines that are as close as citeproc-rs-fork and weavon cannot be ranked by this.
- **Versions of citeprocx:** its times are those of 0.2.0 in the first table and of 0.3.0 in the others. 0.4.0 executes the same number of instructions within 4% for documents with 10 to 5,000 references in seven styles, and 9% fewer for edits. Conformance, and the memory in the tables for large documents, are those of 0.4.0.
- The fork of citeproc-rs ran without its optional multi-threading.

### Different work

- citeproc-php, citeproc-java and citeproc-ruby do not tell ambiguous cites apart in APA, which saves them time.
- citeproc-php refuses the Chicago style because of `page-range-format="chicago-16"`. citeproc-ruby returns empty citations for IEEE. The released WebAssembly package of citeproc-rs dates from 2021 and refuses all three styles, because it does not know newer variables and types. Its fork in the table does.
- No engine for C or C++ was found. [front-matter/citeproc](https://github.com/front-matter/citeproc) for Go states that it does not work yet. Packages that only wrap citeproc-js or hayagriva are left out.

### Test suite

- Different spellings of the same HTML count as equal, for example `<i>` and `<span style="font-style: italic">`. An empty text counts as equal to the message that citeproc-js writes when a style renders nothing for a reference.
- Many tests describe what citeproc-js does, including its extensions. An engine can follow the specification and fail some of them.
- Where a test edits a document, the engines for Go, Java, PHP, Python, Ruby and WebAssembly get the finished document, because their adapters do not edit. The suite also marks which citations an edit has changed. Only citeproc-js, citeproc-ts and citeproc-rs-fork are held to these marks.
- citeproc-py uses its own copies of the locales, all others those of the CSL project.
- citeproc-go states 827 passed tests itself. The additional one here comes from the rule about empty texts.
- citeproc-js fails four tests: `bugreports_ChicagoAuthorDateLooping`, `decorations_Baseline`, `disambiguate_InitializeWithButNoDisambiguation` and `number_PlainHyphenOrEnDashAlwaysPlural`.
- About 15 of the 32 failures of citeproc-rs-fork come from how it treats citations without a document, where it does not share numbers and year suffixes between them. Five others set a cite position, which its interface does not accept.

### Tests of CSL-M

- They were written for citeproc-js, and part of them test its own options instead of CSL-M. citeproc-js fails 15 of them itself.
- citeprocx fails 25 tests. citeproc-js fails 11 of these too, among them two that need the abbreviation lists of Jurism and two that expect a term which the locale files have changed since. Another 11 want persons grouped with their institutions, which citeproc-js only does with an option that is off by default. The last three differ on purpose, two of them because the expected result contradicts the specification. `known-failures-csl-m.json` in [conformance](../conformance) names every test with its reason.
- A pass does not show that an engine supports CSL-M, because some of the styles hardly use it. Several engines stop at its elements: hayagriva, weavon, citeproc-java, citeproc-ruby, citeproc-php and citeproc-py end with an error in 37 to 97 of the tests.
- 52 tests come with abbreviation lists, options, preferred languages or affixes. The adapters of citeproc-js and citeproc-ts pass all of these on, that of citeprocx all but the options, and the others none. The same three adapters get the style modules for jurisdictions.
- citeproc-rs-wasm refuses the version number of CSL-M and therefore every style.

## Why citeprocx has a core of its own

This comparison began on 2026-12-23 with the question whether citeprocx should adapt an existing engine in Rust. No engine with a permissive licence was close to its goals for conformance and speed, and none supports CSL-M, so it became a new one. Three things were learned from the others:

- A fixed limit on work rejects legitimate documents. weavon allows a set number of steps for each document and so fails at 5,000 references. The limits of citeprocx grow with the number of references and citations.
- References without an author are a common cause of differences. weavon sorts them first instead of by title, which then changes every later citation number.
- The capital letter at the start of a note (`Ibid.`) is missing from the permissive engines. citeprocx adds it in the core.
