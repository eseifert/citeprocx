# Comparison of existing CSL engines

Measured on 2026-12-23, and the times and memory again on 2026-12-24, with the tools in [conformance](../conformance/README.md) and the commits pinned there. The question was whether citeprocx should adapt an existing Rust engine or start a new core.

**Result: start a new core.** No permissively licensed engine was close to the conformance and speed targets, and none supports CSL-M. The tables show the result, citeprocx 0.2.0, as well.

## Conformance

| Engine | Licence | Test suite (845) | Whole styles equal to citeproc-js (2,867) | Single citations equal | Single entries equal |
|---|---|---:|---:|---:|---:|
| [citeproc-js](https://github.com/zotero/citeproc-js) 2.5.0 | CPAL or AGPL | 841 | reference | reference | reference |
| [citeproc-rs fork](https://github.com/ABorakati/citeproc-rs) `be06f97` | MPL-2.0 | 813 | 2,652 (92.5%) | 99.2% | 99.5% |
| [weavon-citeproc](https://github.com/weavon/weavon) 0.3.2 | MIT or Apache-2.0 | 757 | 674 (23.5%) | 87.0% | 84.8% |
| [hayagriva](https://github.com/typst/hayagriva) `5e8b918` | MIT or Apache-2.0 | 625 | 0 | 61.4% | 57.5% |
| citeprocx 0.2.0 | MIT or Apache-2.0 | 833 | 1,724 (60.1%) | 94.3% | 94.1% |

The style comparison renders one document with 14 references and 11 citations in every independent style. citeproc-js itself fails on two styles, which are left out. One citation has a prefix and a suffix, which hayagriva cannot express, so none of its whole documents can match; the counts of single citations and entries are the fairer figures for it.

About 15 of the fork's 32 failures come from how it treats citations without a document, where it does not share numbers and year suffixes between them. Five others set a cite position, which its interface does not accept.

citeproc-js fails four tests: `bugreports_ChicagoAuthorDateLooping`, `decorations_Baseline`, `disambiguate_InitializeWithButNoDisambiguation` and `number_PlainHyphenOrEnDashAlwaysPlural`.

## Speed and memory

Fastest round, one process, including parsing the style. The document has 1,000 references, each cited once, plus the bibliography.

| Engine | APA | Chicago notes | IEEE | Peak memory (APA) |
|---|---:|---:|---:|---:|
| citeproc-js 2.5.0 | 4.3 s | 8.9 s | 1.3 s | 200 MB |
| citeproc-rs fork | 0.67 s | 2.7 s | 0.13 s | 121 MB |
| weavon-citeproc | 0.61 s | 0.81 s | 0.24 s | 56 MB |
| hayagriva | 1.5 s | 3.8 s | 0.21 s | 22 MB |
| citeprocx | 0.038 s | 0.057 s | 0.016 s | 6.6 MB |

Adding one citation at the end of a 500-citation APA document takes 3.9 ms in citeproc-js, 13 ms in the fork and 0.23 ms in citeprocx. The other two cannot edit a document.

With 5,000 references in APA, the fork needs 3.5 s and 580 MB, hayagriva needs 10.2 s and 88 MB, and weavon-citeproc stops with `WorkLimit`. citeprocx needs 0.2 s and 16 MB.

The times are the fastest of up to five rounds, one engine after the other on a machine that was idle apart from a desktop, at a load of 2.1 to 3.0. citeprocx ran twice, and the runs differed by less than 2%. citeproc-js had two rounds for APA and one for Chicago notes, the fork two for Chicago notes. The fork ran without its optional multi-threading. The figures of the other engines for 5,000 references are from 2026-12-23. All times of citeprocx are for HTML; the other output formats take 4% less to 13% more. Version 0.3.0 was measured alone and took the same time within this accuracy: 39 ms for APA, 58 ms for Chicago notes and 17 ms for IEEE.

## Engines in other languages

This table compares citeprocx with the engines that exist for C, C++, Python, Ruby, PHP, Java, Go, JavaScript and TypeScript, and with those in Rust. It was made on 2026-12-24 with `conformance ranking`. The document has 200 references, each cited once, plus the bibliography. That is fewer than above, because the slowest engine needs minutes for 1,000. The rank follows the time for APA, and the best values are bold. The test suite column shows how many of the 845 tests of the CSL project pass, and the CSL-M column how many of the 309 tests in the repository of citeproc-js whose styles are written in CSL-M, the extension for legal and multilingual citations.

| Rank | Engine | Language | Version | Test suite | CSL-M tests | APA | Chicago notes | IEEE | Peak memory |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|
| 1 | **citeprocx** | Rust | 0.2.0 | 833 (98.5%) | 284 (91.9%) | **9.2 ms** | **15 ms** | **4.2 ms** | **4.9 MB** |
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

Time is that of the fastest of up to five rounds and includes parsing the style, but not the start of the process. Every round is a new process, so engines with a JIT compiler do not reach their full speed. Peak memory is the largest of the three styles and includes the runtime of the language. citeprocx passes eight tests fewer than citeproc-js: it fails nine that citeproc-js passes, and passes one that citeproc-js fails. All nine differ on purpose. In six of them the expected result contradicts the text of the specification. In the other three the specification is silent, and citeprocx keeps spaces as the user typed them, returns an empty text instead of an error message, or leaves out a space at the start of an entry. [behaviour.md](behaviour.md) lists the differences. Both engines fail another three tests.

The result of the test suite needs some care:

- Different spellings of the same HTML count as equal, for example `<i>` and `<span style="font-style: italic">`. An empty text counts as equal to the message that citeproc-js writes when a style renders nothing for a reference.
- Many tests describe what citeproc-js does, including its extensions. An engine can follow the specification and fail some of them.
- Where a test edits a document, the engines for Go, Java, PHP, Python, Ruby and WebAssembly get the finished document, because their adapters do not edit. The suite also marks which citations an edit has changed. Only citeproc-js, citeproc-ts and citeproc-rs-fork are held to these marks.
- citeproc-py uses its own copies of the locales, all others those of the CSL project.
- citeproc-go states 827 passed tests itself. The additional one here comes from the rule about empty texts.

The result of the CSL-M tests needs even more care:

- They were written for citeproc-js, and part of them test its own options instead of CSL-M. citeproc-js fails 15 of them itself.
- citeprocx fails 25 tests. citeproc-js fails 11 of these too, among them two that need the abbreviation lists of Jurism and two that expect a term which the locale files have changed since. Another 11 want persons grouped with their institutions, which citeproc-js only does with an option that is off by default. The last three differ on purpose, two of them because the expected result contradicts the specification. `known-failures-csl-m.json` in [conformance](../conformance) names every test with its reason.
- A pass does not show that an engine supports CSL-M, because some of the styles hardly use it. Several engines stop at its elements: hayagriva, weavon, citeproc-java, citeproc-ruby, citeproc-php and citeproc-py end with an error in 37 to 97 of the tests.
- 52 tests come with abbreviation lists, options, preferred languages or affixes. The adapters of citeproc-js and citeproc-ts pass all of these on, that of citeprocx all but the options, and the others none. The same three adapters get the style modules for jurisdictions.
- citeproc-rs-wasm refuses the version number of CSL-M and therefore every style.

Not all engines do the same work:

- citeproc-php, citeproc-java and citeproc-ruby do not tell ambiguous cites apart in APA, which saves them time.
- citeproc-php refuses the Chicago style because of `page-range-format="chicago-16"`. citeproc-ruby returns empty citations for IEEE. The released WebAssembly package of citeproc-rs dates from 2021 and refuses all three styles, because it does not know newer variables and types. Its fork in the table does.
- No engine for C or C++ was found. [front-matter/citeproc](https://github.com/front-matter/citeproc) for Go states that it does not work yet. Packages that only wrap citeproc-js or hayagriva are left out.

**Accuracy:** the machine has 16 cores and was idle apart from a desktop. The load was 1.4 at the start and 8.5 at the end, which comes from the engines themselves and from the test suite that runs before each of them. Engines that are as close as citeproc-rs-fork and weavon cannot be ranked by this. citeproc-py had a single round for APA and for Chicago, citeproc-ruby two for each.

## Lessons for citeprocx

- A fixed work limit rejects legitimate documents. weavon-citeproc allows a set number of steps per document and so fails at 5,000 references. Our limits grow with the number of references and citations.
- Items without an author are a common cause of differences. weavon-citeproc sorts them first instead of by title, which then changes every later citation number.
- The capital letter at the start of a note (`Ibid.`) is missing from the permissive engines. citeprocx adds it in the core.
