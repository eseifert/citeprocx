# Own test cases

The test suite of CSL leaves many questions open. These cases answer some of them: each says what citeprocx renders, why, and what citeproc-js renders if that is something else. They were found by comparing both processors, and everything in them was written for this project, so they can be given to other projects under the licence of citeprocx.

`cargo test` runs them with citeprocx. `conformance corpus citeproc-js` checks that the answers of citeproc-js are still right, and `conformance corpus ENGINE` shows how many texts another engine renders as expected.

## Files

There is one JSON file for each topic. The name of a file and the name of a case in it form a name as in the test suite, such as `names_SameEditorAndTranslatorWithoutLabel`.

| Key of a case | Content |
|---|---|
| `why` | The reason for the expected text: the rule of the specification, or why it is the better choice |
| `citation` | The citations of the style: `layout` with the CSL elements, and if necessary `attributes`, `sort` and `delimiter`, which is `; ` by default |
| `bibliography` | The same for the bibliography, with the list of all entries as `expected` |
| `references` | CSL JSON. Without an `id` they are numbered from 1, and without a `type` they are books. A reference with `expected` is cited alone |
| `citations` | Citations with a list of `cites`, their `expected` text and, if it is not their position in the document, the number of the `note` |
| `terms`, `macros` | CSL elements that the layouts need |
| `lang` | The language that the user chooses for the document, such as `de-DE` |
| `style`, `class` | More attributes of `cs:style`. The class is `in-text` by default. A case for CSL-M has `version='1.1mlz1'` in `style` |

`citeproc-js` next to `expected` is the text of citeproc-js, if it differs. All citations of a case belong to one document, and each stands in a note of its own unless they have the same `note`.

`cargo test` uses a small locale file that only has a few terms, so a case defines the terms that it shows.

## Reporting differences

`conformance reduce` finds the references that matter in a longer document, as described in [the documentation of the tools](../README.md#reducing-a-document-with-a-difference).

A difference is worth a report if the specification or the test suite supports the expected text. If they do not, it may still show a gap in the specification.

`conformance corpus --export DIRECTORY` writes the cases in the format of the test suite of CSL, with the reason and the text of citeproc-js as comments. A case with a bibliography becomes a file of its own, because the format has only one result.
