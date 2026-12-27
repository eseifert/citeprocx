# citeprocx for PHP

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies. It is an extension with the whole processor inside, made for web applications.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Compiled styles stay in memory between requests
- Styles, locales and references can be untrusted: broken input throws an exception, and limits bound the work that it causes
- PHP 8.3 to 8.6, with or without thread safety

This is an early version. The interface can still change with every new minor version.

```sh
pie install eseifert/citeprocx
composer require citation-style-language/locales citation-style-language/styles
```

[PIE](https://github.com/php/pie) installs extensions. It finds ready ones for Linux (glibc 2.34 and later, or musl), macOS and Windows. Elsewhere it builds the extension, which needs [Rust](https://rustup.rs) and a C compiler. The second line is optional and downloads all locales and styles of the CSL project.

## Quick start

```php
<?php
require "vendor/autoload.php";

use Citeprocx\{Cite, Document, Locale, Style};

$csl = "vendor/citation-style-language";
$style = Style::fromFile("$csl/styles/apa.csl");
// Not every language has a locale, but there is always one at the end.
$files = array_map(fn ($lang) => "$csl/locales/locales-$lang.xml", $style->locales());
$locales = array_map(Locale::fromFile(...), array_filter($files, is_file(...)));

$references = [[
    "id" => "doe",
    "type" => "book",
    "title" => "On Citations",
    "author" => [["family" => "Doe", "given" => "Jane"]],
    "issued" => ["date-parts" => [[2020]]],
]];

// All that a list of references needs:
foreach (Citeprocx\render_bibliography($style, $references, $locales) as $entry) {
    echo $entry->text, "\n";
}

// A document with citations:
$document = new Document($style, $locales);
$document->addReferences($references);
$document->add(new Cite("doe", locator: "12", label: "page"), note: 1);
foreach ($document->update()->citations as $index => $text) {
    echo "$index $text\n";
}
echo $document->bibliography()[0]->text, "\n";
```

[`citeprocx.stub.php`](citeprocx.stub.php) describes all classes. Editors such as PhpStorm and tools such as PHPStan can read it.

## Texts for web pages

The texts of the format `Format::Html`, which is the default, are escaped and can be put into a page as they are. All tags in them come from the processor. The texts of every other format are not escaped for HTML, so never put them into a page without `htmlspecialchars`. The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. With `links: true`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

## Documents

Edits such as `add`, `insert`, `replace`, `remove`, `move` and `addReferences` are cheap and only collected. `update` renders what they change and returns the new texts by their positions. Reading a text before the update throws a `LogicException`, because it could be out of date.

A document can also be used as an array with the texts of its citations: `$document[] = "doe"`, `$document[0]`, `count($document)` and `foreach`. Only `unset` fails, because the citations behind it would get other numbers. Use `remove` instead.

A citation is the `id` of a reference, a `Cite` with locator, label, prefix and suffix, or an array of them. The number of a footnote or endnote is the argument `note`. References are arrays with the names of CSL-JSON, or CSL-JSON itself, which is faster. For a sentence such as “Doe (1999) says”, a cite with `authors` set to `Authors::Hidden` leaves out the authors, and one with `Authors::Only` shows nothing else.

`$document->renderEach($references)` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has a `LimitException` in its place, so check with `instanceof`.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. Load the locales that `$style->locales()` lists. If the document has another language than the style, pass it to this method and as `lang` to the document, or the terms come out in the language of the style.

Load styles in every request. The extension keeps compiled ones in the memory of the process and finds them by the SHA-256 of their content. Many styles for single journals only name another one in `parent()`, which you load instead. Pass their `defaultLocale()` as `lang` to the document.

How the bibliography is laid out is up to the application. The style tells what it wants with `hangingIndent()`, `entrySpacing()`, `lineSpacing()` and `secondFieldAlign()`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `label` of each entry, whose length tells how wide the column has to be.

## Errors

`Citeprocx\SyntaxException`, `InvalidException` and `LimitException` extend `Citeprocx\Exception`, which is a `RuntimeException`. Its `offset` is the byte of the input at which the error is, if it is known. Mistakes of the program throw a `ValueError`, `TypeError`, `LogicException` or `OutOfBoundsException`.

## Configuration

| Setting | Default | Meaning |
|---|---|---|
| `citeprocx.cache_size` | `16M` | How many bytes of style and locale files the cache holds in compiled form. `0` turns it off. Only in `php.ini` |
| `citeprocx.xml_bytes`, `xml_elements`, `xml_depth`, `macro_depth` | `0` | Limits for styles and locales |
| `citeprocx.json_bytes`, `json_depth`, `references` | `0` | Limits for references |
| `citeprocx.render_steps`, `average_render_steps`, `disambiguation_steps`, `average_disambiguation_steps`, `output_bytes`, `document_bytes` | `0` | Limits for the work and the texts of a document |

`0` stands for the default of the library, which leaves ample room above all published styles. The array `limits` of the functions changes the same limits for one call, for example `limits: ["references" => 1000]`.

The library has its own memory, which `memory_limit` does not count. The limits bound it. Everything that a request leaves behind is freed at its end, also after a fatal error.

## Development

`check.sh LIBRARY` builds the extension with the `phpize` in the path and runs the tests. The library comes from `.github/build-library.sh`. After changing `citeprocx.stub.php`, run `generate.sh`, which needs Docker.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
