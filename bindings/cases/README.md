# Cases for all packages

Every package runs these cases, and the texts must be the same byte for byte. They show that nothing is lost between a language and the library. The processor itself has its own tests.

The files here are JSON objects with these members:

| Member | Content |
|---|---|
| `style`, `modules`, `locales`, `references` | Names of files in `files`. `modules` is an object with the names that `Style.modules` returns |
| `lang`, `format`, `links`, `limits`, `languages`, `abbreviations` | Settings of the document, with the defaults if they are missing |
| `steps` | What to do with the document, one after the other |
| `steps[].expect` | What the step must return: the changes of an `update`, the `text` of a `render`, the citation, the entry and the label of `each` reference, or the kind of the `error`, which can also stand in the place of a single reference |
| `citations`, `bibliography` | All texts at the end. An entry consists of its `id`, its text and its label |
| `runs` | For the format `runs`: these texts, first the citations and then the entries, taken apart. A run consists of its text, its looks and the target of its link |

The expected answers come from the processor. After a change that is meant to alter them, write them down again and review the difference:

```sh
cargo run -p conformance -- cases --update
```

`cargo test` fails if they are out of date. The styles, locales and references were written for this project.
