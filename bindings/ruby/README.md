# citeprocx for Ruby

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and references can be untrusted: broken input raises an error, and limits bound the work that it causes
- Ruby 3.3 and later, with signatures in RBS. There are gems for Linux (glibc 2.28 and later, or musl) and macOS on x86-64 and ARM, and for Windows on x86-64. None of them needs a compiler

This is an early version. The interface can still change with every new minor version.

```sh
gem install citeprocx citeprocx-locales
```

`citeprocx-locales` contains the locale files of the CSL project. Leave it out if you have your own.

## Quick start

Download a style, for example [`apa.csl`](https://raw.githubusercontent.com/citation-style-language/styles/master/apa.csl).

```ruby
require "citeprocx-locales"

style = Citeprocx::Style.load("apa.csl")
locales = Citeprocx::Locales

references = [
  {
    id: "doe",
    type: "book",
    title: "On Citations",
    author: [{ family: "Doe", given: "Jane" }],
    issued: { "date-parts": [[2020]] }
  }
]

# All that a list of references needs:
Citeprocx.render_bibliography(style, references, locales:).each { |entry| puts entry.text }

# A document that is edited:
Citeprocx::Document.open(style, locales:) do |document|
  document.add_references(references)
  document.push(Citeprocx::Cite.new("doe", locator: "12", label: "page"), note: 1)
  document.update.citations.each { |index, text| puts "#{index} #{text}" }
  puts document.bibliography.first.text
end
```

## Documents

A document works like an array with the texts of its citations: `document[0]`, `document[-1] = "doe"`, `document.insert(2, "doe")`, `document.delete_at(0)`, `document.size`, and everything from `Enumerable`. These edits are cheap and only collected. `update` renders what they change and returns the new texts by their positions, so an editor only has to replace these. Reading a text before the update raises an error, because it could be out of date.

A citation is the `id` of a reference, a `Cite` with locator, label, prefix and suffix, or a list of them. The number of a footnote or endnote is the option `note`. For a sentence such as “Doe (1999) says”, a cite with `authors` set to `:hidden` leaves out the authors, and one with `:only` shows nothing else.

`Document.open` with a block closes the document. If a program forgets it, garbage collection does it some time later.

The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. HTML is escaped, so a Rails view can call `html_safe` on it. Plain text is not, so never do that with it. With `links: true`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

`document.render_each(references)` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has a `LimitError` in its place.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. This gem does not contain them. `citeprocx-locales` has all locales. Its module `Citeprocx::Locales` finds those for the style and the language of a document. Without it, load the files that `style.locales(lang)` lists with `Citeprocx::Locale.load`, for the same language as that of the document.

Compile a style once and keep it. Many styles for single journals only name another one in `parent`, which you load instead. Pass their `default_locale` as `lang:` to the document.

How the bibliography is laid out is up to the application. The style tells what it wants with `hanging_indent?`, `entry_spacing`, `line_spacing` and `second_field_align`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `label` of each entry, whose length tells how wide the column has to be.

## Errors and threads

`Citeprocx::SyntaxError`, `InvalidError` and `LimitError` are kinds of `Citeprocx::Error`. Its `offset` is the byte of the input at which the error is, if it is known. The option `limits` changes the upper bounds for the size of the input and the work, for example `limits: { references: 1000 }`. The defaults leave ample room above all published styles. Mistakes of the program raise an `ArgumentError`, `IndexError`, `RangeError` or `RuntimeError`.

Styles and locales can be used by any number of threads. A document can too, but only one at a time gets to work with it. Other threads go on while the library parses or renders. `Timeout` and `Thread#kill` have to wait until it returns.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
