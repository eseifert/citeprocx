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

## Lessons for citeprocx

- A fixed work limit rejects legitimate documents. weavon-citeproc allows a set number of steps per document and so fails at 5,000 references. Our limit must grow with the number of references and citations.
- Items without an author are a common cause of differences. weavon-citeproc sorts them first instead of by title, which then changes every later citation number.
- The capital letter at the start of a note (`Ibid.`) is missing from the permissive engines. It belongs in our core.
