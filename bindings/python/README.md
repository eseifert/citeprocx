# citeprocx for Python

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and references can be untrusted: broken input raises an error, and limits bound the work that it causes
- Works with threads, and without the global interpreter lock. No dependencies

This is an early version. The interface can still change with every new minor version.

```sh
pip install "citeprocx[locales]"
```

There are wheels for Linux (x86-64 and ARM64, with glibc 2.28 or musl 1.2), macOS and Windows (x86-64). They work with Python 3.11 and later. On other platforms, the same command compiles the library, which needs [Rust](https://rustup.rs/) 1.94 or later and a connection to crates.io.

## Quick start

Download a style, for example [`apa.csl`](https://raw.githubusercontent.com/citation-style-language/styles/master/apa.csl).

```python
import citeprocx
import citeprocx_locales

style = citeprocx.Style.from_path("apa.csl")
locales = citeprocx_locales.for_style

references = [
    {
        "id": "doe",
        "type": "book",
        "title": "On Citations",
        "author": [{"family": "Doe", "given": "Jane"}],
        "issued": {"date-parts": [[2020]]},
    }
]

# All that a list of references needs:
for entry in citeprocx.render_bibliography(style, references, locales=locales):
    print(entry.text)

# A document that is edited:
with citeprocx.Document(style, locales=locales) as document:
    document.add_references(references)
    document.append(citeprocx.Cite("doe", locator="12", label="page"))
    changes = document.update()
    for index, text in changes.citations.items():
        print(index, text)
    print(document.bibliography[0].text)
```

## Documents

A document is a sequence with the texts of its citations. `append`, `insert`, `document[3] = …`, `del document[3]` and `move` edit it. They are cheap and only collected. `update` renders what they change and returns the new texts with their positions, so an editor only has to replace these. Reading a text before the update is an error, because it could be out of date.

A citation is the `id` of a reference, a `Cite` with locator, label, prefix and suffix, a list of them, or a `Citation` with the number of its note. For a sentence such as “Doe (1999) says”, a cite with `authors` set to `"hidden"` leaves out the authors, and one with `"only"` shows nothing else.

The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. HTML is escaped. Plain text is not, so escape it before you put it into a web page. With `links=True`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

`document.render_each(references)` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has a `LimitError` in its place, so check with `isinstance`.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. This package does not contain them. `citeprocx[locales]` also installs `citeprocx-locales`, which has all locales. Its function `for_style` finds those for the style and the language of a document. Without it, load the files that `style.locales(lang)` lists with `Locale.from_path`, for the same language as that of the document. For applications that offer any style, [`citeprocx-styles`](https://pypi.org/project/citeprocx-styles/) has all of them.

Compile a style once and keep it. It never changes, and any number of threads and documents can use it at the same time. Many styles for single journals only name another one in `parent`, which you load instead. Pass their `default_locale` as `lang` to the document.

How the bibliography is laid out is up to the application. The style tells what it wants with `hanging_indent`, `entry_spacing`, `line_spacing` and `second_field_align`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `label` of each entry, whose length tells how wide the column has to be.

## Errors

`CiteprocError` is a `ValueError` whose `kind` is `"syntax"`, `"invalid"` or `"limit"`, and whose `offset` is the byte of the input at which the error is, if it is known. The one for limits has the class `LimitError`. `Limits` change the upper bounds for the size of the input and the work. The defaults leave ample room above all published styles.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
