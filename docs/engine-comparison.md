# Comparison of existing CSL engines

Measured on 2026-12-23 with the tools in [conformance](../conformance/README.md) and the commits pinned there. The question was whether citeprocx should adapt an existing Rust engine or start a new core.

**Result: start a new core.** No permissively licensed engine is close to the conformance and speed targets, and none supports CSL-M.

## Conformance

| Engine | Licence | Test suite (845) | Whole styles equal to citeproc-js (2,867) | Single citations equal | Single entries equal |
|---|---|---:|---:|---:|---:|
| citeproc-js 2.5.0 | CPAL or AGPL | 841 | reference | reference | reference |
| citeproc-rs fork `be06f97` | MPL-2.0 | 813 | 2,652 (92.5%) | 99.2% | 99.5% |
| weavon-citeproc 0.3.2 | MIT or Apache-2.0 | 756 | 674 (23.5%) | 87.0% | 84.8% |
| hayagriva `5e8b918` | MIT or Apache-2.0 | 624 | 0 | 61.4% | 57.5% |

The style comparison renders one document with 14 references and 11 citations in every independent style. citeproc-js itself fails on two styles, which are left out. One citation has a prefix and a suffix, which hayagriva cannot express, so none of its whole documents can match; the counts of single citations and entries are the fairer figures for it.

About 15 of the fork's 32 failures come from how it treats citations without a document, where it does not share numbers and year suffixes between them. Five others set a cite position, which its interface does not accept.

citeproc-js fails four tests: `bugreports_ChicagoAuthorDateLooping`, `decorations_Baseline`, `disambiguate_InitializeWithButNoDisambiguation` and `number_PlainHyphenOrEnDashAlwaysPlural`.

## Speed and memory

Fastest round, one process, including parsing the style. The document has 1,000 references, each cited once, plus the bibliography.

| Engine | APA | Chicago notes | IEEE | Peak memory (APA) |
|---|---:|---:|---:|---:|
| citeproc-js 2.5.0 | 4.9 s | 11.3 s | 2.8 s | 195 MB |
| citeproc-rs fork | 0.7 s | 3.3 s | 0.16 s | 128 MB |
| weavon-citeproc | 0.7 s | 0.9 s | 0.30 s | 64 MB |
| hayagriva | 1.6 s | 4.1 s | 0.26 s | 30 MB |

Adding one citation at the end of a 500-citation APA document takes 5 ms in citeproc-js and 14 ms in the fork. The other two cannot edit a document.

With 5,000 references in APA, the fork needs 3.7 s and 610 MB, hayagriva needs 11.5 s, and weavon-citeproc stops with `WorkLimit`.

**Accuracy:** an unrelated compilation was running on the machine, and repeated runs differed by up to about 40%. The table takes the better figure of two runs where there were two; citeproc-js was timed in one run only, by the median round. The numbers are good enough to compare orders of magnitude, not to rank engines that are close together. The fork ran without its optional multi-threading.

## Engines in other languages

This table compares citeprocx with the engines that exist for C, C++, Python, Ruby, PHP, Java, Go, JavaScript and TypeScript, and with those in Rust. It was made on 2026-12-23 with `conformance ranking`. The document has 200 references, each cited once, plus the bibliography. That is fewer than above, because the slowest engine needs minutes for 1,000. The rank follows the time for APA, and the best values are bold.

| Rank | Engine | Language | Version | APA | Chicago notes | IEEE | Peak memory |
|---:|---|---|---|---:|---:|---:|---:|
| 1 | **citeprocx** | Rust | 0.0.0 | **9.8 ms** | **18 ms** | **4.0 ms** | **7.0 MB** |
| 2 | citeproc-go | Go | cb70ebc | 25 ms | 44 ms | 15 ms | 18 MB |
| 3 | citeproc-rs-fork | Rust | be06f97 | 112 ms | 478 ms | 26 ms | 48 MB |
| 4 | weavon | Rust | 0.3.2 | 115 ms | 169 ms | 51 ms | 23 MB |
| 5 | hayagriva | Rust | 5e8b918 | 254 ms | 721 ms | 37 ms | 16 MB |
| 6 | citeproc-php | PHP | 2.7.1 | 423 ms | fails | 115 ms | 30 MB |
| 7 | citeproc-js | JavaScript | 2.5.0 | 890 ms | 1598 ms | 345 ms | 167 MB |
| 8 | citeproc-java | Java | 3.3.0 | 984 ms | 1469 ms | 507 ms | 449 MB |
| 9 | citeproc-ts | JavaScript | 0.2.5 | 1040 ms | 1989 ms | 394 ms | 183 MB |
| 10 | citeproc-ruby | Ruby | 2.3.0 | 2310 ms | 4270 ms | fails | 39 MB |
| 11 | citeproc-py | Python | 0.13.2 | 12575 ms | 33151 ms | 1057 ms | 30 MB |
| – | citeproc-rs-wasm | JavaScript (WASM) | 0.2.0 | fails | fails | fails | – |

Time is that of the fastest of up to five rounds and includes parsing the style, but not the start of the process. Every round is a new process, so engines with a JIT compiler do not reach their full speed. Peak memory is the largest of the three styles and includes the runtime of the language.

Not all engines do the same work:

- citeproc-php, citeproc-java and citeproc-ruby do not tell ambiguous cites apart in APA, which saves them time.
- citeproc-php refuses the Chicago style because of `page-range-format="chicago-16"`. citeproc-ruby returns empty citations for IEEE. The released WebAssembly package of citeproc-rs dates from 2021 and refuses all three styles, because it does not know newer variables and types. Its fork in the table does.
- No engine for C or C++ was found. `front-matter/citeproc` for Go states that it does not work yet. Packages that only wrap citeproc-js or hayagriva are left out.

**Accuracy:** the machine has 16 cores. Its load was 1.9 at the start and rose to 4.8 at the end, partly from other programs. citeprocx and weavon-citeproc were measured with 1,000 references before, with a load below 2, and again after this run. Their times differed by 1% or less. Engines that are as close as citeproc-rs-fork and weavon cannot be ranked by this. citeproc-py had a single round for APA and for Chicago.

## Lessons for citeprocx

- A fixed work limit rejects legitimate documents. weavon-citeproc allows a set number of steps per document and so fails at 5,000 references. Our limit must grow with the number of references and citations.
- Items without an author are a common cause of differences. weavon-citeproc sorts them first instead of by title, which then changes every later citation number.
- The capital letter at the start of a note (`Ibid.`) is missing from the permissive engines. It belongs in our core.
