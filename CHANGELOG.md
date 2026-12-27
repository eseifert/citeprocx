# Changelog

All notable changes to this project are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/). Before 1.0, a new minor version may change the interface. After 0.6.0, a patch version changes neither the interface nor a rendered text.

Changes of the rendered text have a section of their own, because applications may have stored citations. [docs/text-changes.md](docs/text-changes.md) shows them with examples and the number of styles.

## [Unreleased]

### Added

- `conformance changes` lists how the texts differ from those of an older version, with the number of styles, an example and the reason
- [docs/text-changes.md](docs/text-changes.md) has this list for 0.6.0, and from now on for every version that changes texts

### Changed

- Python: `citeprocx-locales` keeps all locales that it has parsed, about 0.4 MB, instead of eight. With more languages in turns, a citation takes half the time
- Ruby: `citeprocx-locales` also keeps the locales that it has parsed, instead of parsing them for every document

## [0.6.0] - 2026-12-27

### Added

- Python, Ruby, Java: a document can find its locales itself, as in `locales=citeprocx_locales.for_style`. So its language is given only once, and the terms cannot come out in another one
- JavaScript: `withLocales` in `citeprocx-locales` adds the locales to the options of a document, in the language that these name
- Python: `LimitError`, a `CiteprocError` for input that exceeds a limit
- References in the form in which a DOI returns them: `name` for organizations, and the types of Crossref, such as `journal-article`
- `conformance reduce` takes several documents at once, and documents of the tools can have several citations in a note

### Changed

- Python: `available()` in `citeprocx-locales` and `citeprocx-styles` returns a sorted tuple instead of a set, whose order was different in each process
- The bibliography entry in a result of `render_each` is `text` instead of `entry` in all languages, like the text of an `Entry`
- `render_each` returns an error in place of a reference that exceeds a limit, and the others are rendered. In Rust and C++, there is a `Result` for each
- C: `cpx_document_render_each` and `cpx_document_render_each_json` have a new argument for these errors, so `CPX_ABI_VERSION` is 2
- The library is 0.4% larger, documents take up to 2% more instructions, and edits 3% more time. The memory is the same

### Rendered text

- Pages such as `177-185 vol.1` and `12-15 passim` have the plural label and a dash: `pp. 177–185 vol.1`
- Pages of an article such as `36:1-36:15` are a range: `pp. 36:1–36:15`
- Title case leaves texts in capitals as they are: `PLOS ONE` instead of `Plos One`. `Ca` for calcium also keeps its capital
- `&amp;` in reference data is read as `&`, because Crossref has it in about 3% of its works: `Public Money & Management`
- A line break in a value, as in titles from Crossref, is one space together with the indentation behind it
- A repeated "Anonymous" from a macro or a group is no longer replaced by the dash for repeated authors, as in 19 styles
- An ellipsis `...` in a style keeps its three dots behind a `?`, `!` or `:`, and does not grow behind another one
- Initials keep both parts of a name with the typographic hyphen that publishers use, as in `J.‐L.` for `Jean‐Luc`
- Given names in Hebrew and Arabic script are shortened to initials, if the style asks for it

## [0.5.0] - 2026-12-26

New functions for links, labels and single references. The rendered text is the same as in 0.4.0.

### Added

- Python, JavaScript and Rust: the package `citeprocx-styles` with all styles of the CSL project in 6 MB. It knows former names and is updated every month
- Rust: `citeprocx-styles` without default features only has the styles that Zotero contains, in 0.2 MB
- `Document::set_links` turns `URL`, `DOI`, `PMID` and `PMCID` into links in all formats but plain text, also a DOI without an address, as in `doi: 10.1000/xyz`
- The entries of a bibliography have a `label`: what stands in the left margin, such as `[1] `, without markup. Its length tells how wide the column has to be
- `Document::render_each` renders each reference as if it were the only one, for example for search results
- C and C++: `cpx_document_set_links`, `cpx_document_labels`, `cpx_document_render_each` and `cpx_runs_links`
- Python: `links=True` for `Document` and `render_bibliography`, `Document.render_each`, `Entry.label` and `Run.link`
- Python: a source package, from which `pip` compiles the library on platforms without a wheel
- JavaScript: the option `links`, `Document.renderEach`, and `label` and `link` of entries and runs
- Ruby: the option `links`, `Document#render_each`, `Entry#label` and `Run#link`
- Go: `WithLinks`, `Document.RenderEach`, `Entry.Label` and `Run.Link`
- Java: `links(true)` for the builder of a document, `Document.renderEach`, `Entry.label` and `Run.link`
- PHP: the argument `links`, `Document::renderEach`, `Entry::$label` and `Run::$link`
- `conformance` runs citeproc for Haskell, the library that pandoc uses, as a twelfth engine to compare with

### Changed

- Python: `Entry` and `Run` have a third value, so code that unpacks them, as in `for id, text in …`, needs another name or `entry.text`
- Python: `citeprocx[locales]` asks for locales that are at least as new as the processor, so an update no longer leaves old ones behind
- Go: `Entry` and `Run` have a third field, so literals without the names of the fields need it as well
- Java: the records `Entry` and `Run` have a third component, which matters to patterns that take them apart
- The library is 1.5% larger, and documents and edits take up to 1% more instructions. The memory is the same

### Fixed

- Ruby on Windows: the gem no longer needs the Visual C++ runtime, which a fresh Windows does not have. Only the archive for C and C++ still does
- PHP on macOS: the prebuilt extension needed macOS 26 on Apple silicon and macOS 15 on Intel. Now it works from 11 and 10.12 on, like the library
- Go: `RenderBibliography` and `Document.AddReferences` failed if they got no references
- PHP: some errors, for example of `update`, had the message `(null)`, and each of them took 0.1 kB of memory until the process ended

## [0.4.0] - 2026-12-25

Many texts are closer to what their styles want. Applications that store citations should render them again.

### Added

- `Style` tells how the bibliography is laid out: hanging indent, spacing of entries and lines, and `second-field-align`. In all languages.
- A cite can leave out its authors, as in `(1999)`, or show nothing else, for sentences such as `Doe (1999)`: `authors` of a cite, like `suppress-author` and `author-only` in CSL. In all languages.
- A page about [switching](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md) from another processor, with the calls of citeproc-js and citeproc-py.
- `conformance reduce` makes a document that looks different than with citeproc-js as small as possible, and `conformance random` finds such documents.

### Changed

- `Cite` in Rust has the new field `authors`. Code that lists all fields can end with `..Cite::default()`.
- The library and the WebAssembly module are about 2% smaller, a document with 5,000 references needs up to 1 MB less memory, and edits are 7% faster in APA. Other times are the same.

### Rendered text

#### Names

- Only the first name variable in a `cs:choose` stands in for missing names. The Chicago styles showed an edited translation without an author as `Doe, Jane, ed.Roe, Al, trans.`
- The initial of a name with an apostrophe such as `D’Arcy` is `D.` and no longer `D’a.`.
- The affixes of `cs:name-part` are left out around the names of institutions and given names that stand alone: `Survey Group, 2020`, not `Survey Group, , 2020`.
- `subsequent-author-substitute` leaves terms such as "Anonymous" alone. Works without an author looked like those of one person.
- `subsequent-author-substitute` compares full names. `A. Smith` was replaced by a dash behind another `A. Smith`, also if one was Ada and the other Adam.
- No space is added in front of a term for "et al." that starts with a space or comma itself, as in seven styles. They showed two spaces.

#### Dates

- A date in `note`, such as `issued: 1999`, replaces the date that the reference already has, as in citeproc-js. Before, it was only used if there was none.
- Dates in English words are read, also in `note`: `Sept. 2020`, `4 March 2020`, `March 4–9, 2020`, `Spring 2020`, `44 BC`. Before, they were shown as they are.
- `15/12/2005` is read as a date, because 15 cannot be a month. `4/3/2005` still is April 3.
- An empty `range-delimiter` counts as not set, as in citeproc-js: `2001–2002`. 17 styles showed `20012002`.
- “n.d.” is no longer missing in styles that look for an `original-date` behind it, such as `cambridge-university-press-author-date-cambridge-a`.
- Months, eras and ordinals with an apostrophe, as in Hebrew and Ukrainian, use the typographic one.
- The letter behind a year stays small if the style shows the date in capitals. The bibliography had `2005A` for `2005a` in the text.

#### Numbers, pages and identifiers

- Numbers with a comma in front of thousands stay together: `pp. 1,012–1,019` and no longer `pp. 1, 012–1, 019`.
- A range whose end is not larger than its start, such as `101-101`, is no longer shortened to `101–1`.
- Labels at the start of `page`, `volume` and `issue` are left out, as in `pp. 101-119`. Before, this became `p. pp. 101-119`.
- Ranges of volumes and other numbers use the dash that the style or locale has for pages. French and AMA styles mixed two kinds of dashes in one reference.
- `page-first` is found for pages such as `1,012-1,019`, `1.1-1.5`, `12:1-12:9` and `123.e1`, of which only the first digits were shown.
- Ordinals in Portuguese, Galician, Catalan, Arabic and Punjabi work for nouns without a gender: `2.ª ed.` and `segunda`. They were `2 ed.` and `second`.
- Quotation marks, apostrophes and markup are read in `cs:number` if the text does not start with a digit, as in `Reader's edition`.
- A `DOI` that the data stores as an address or with `doi:` is no longer shown as `https://doi.org/https://doi.org/10.1000/xyz`.
- Characters such as `<` and `#` in a DOI are encoded if the style makes an address of it, as in `https://doi.org/10.1/a%3Cb`.

#### Titles and capital letters

- Titles without a `language` stay as they are if the application chooses a language other than English. A German document showed `Das Kleine Buch`.
- References with the `language` `English` or `eng` count as English, so their titles are in title case if the style asks for it.
- Terms and labels in title case no longer depend on the language of the reference. APA showed `(ed.)` instead of `(Ed.)` for a German book in an English list.
- Title case capitalizes words in ‘single’ quotation marks also in documents in other languages than English.
- Single letters and code keep their small letters in title case, as in `a 5 m Wave`, `$x$`, `&amp;`, `#metoo` and `et al.`.
- In sentence case, a first word with capitals such as `PhD`, `DNA` or `iPhone` stays as it is. Before, it became `Phd`.
- `capitalize-first` changes words with a capital behind an apostrophe or period: `L’Europe`, `O.O.`. With `capitalize-all`, `n.d.` becomes `N.D.`.

#### Punctuation and spaces

- A comma or period that moves into quotation marks stands behind markup at the end of a title, as in `“CO<sub>2</sub>,”`, and no longer within it.
- Quotation marks next to each other in a title that stands in quotation marks look the same: `“The ‘great’ tide of ‘old’ men”`.
- The dots of an ellipsis behind a text in quotation marks stay together: `“Tides”..., op. cit.` instead of `“Tides.”.., op. cit.`
- A question or exclamation mark that the user writes behind a title in quotation marks stays outside of them.
- Two no-break spaces that meet between elements become one, like two plain spaces. Some French styles showed `sect.  3`.
- Characters that a style escapes twice, such as `&amp;#160;` for a no-break space, are shown as what they mean. 21 styles showed `&#160;` in the text.

#### Citations

- A cite shows its locator only once, as in citeproc-js, also if the style asks for it again. `biens-symboliques-symbolic-goods` printed `(Doe 2001: 5 5)`.
- Numeric styles that show no locators, such as Cell and Nature, still join the numbers of cites that have one: `5–7`, not `5,6,7`.
- Styles that group cites and sort them, such as Harvard Cite Them Right, order cites with equal keys by their names, as in citeproc-js. Before, they kept the order of the user.
- Works with the same author and title get their date or publisher in the shortened notes of Chicago and similar styles. They could not be told apart.
- Cites without any text count as ambiguous, so a style can show their titles with `disambiguate="true"`, and they get year suffixes.

#### Order

- Given names that a `givenname-disambiguation-rule` other than `by-cite` adds now count in sort keys, so `A. Doe 2005` comes before `Z. Doe 2001`.
- Entries and cites come last if the macro they are sorted by finds none of its variables. Before, a term in it such as `[online]` put them first.
- Uncertain dates such as `c. 1999` are sorted among the other years. In 122 styles with this term they could come after all of them.
- Dates that are only a text, such as `early 1996`, are sorted by their year, and without one like missing dates.
- Titles in French quotation marks are sorted by their first letter in 16 styles that write the marks as affixes. They came before all names.
- Affixes in front of a date no longer affect the order, such as `date=` and `year=` in `wikipedia-templates`.

#### CSL-M

- In styles of CSL-M, laws and cases without a `jurisdiction` count as American in conditions, too, and not only for the choice of the module.
- Styles of CSL-M no longer take `U.S` in `U.S. policy` as the main title, and do not divide titles with several colons or periods.
- In CSL-M, a group with a text and `jurisdiction` in the short form is left out if the reference has no jurisdiction.

## [0.3.1] - 2026-12-25

The same processor as in 0.3.0.

### Fixed

- PHP: PIE can install the extension on Linux and macOS. It could not unpack the archives of 0.3.0.

## [0.3.0] - 2026-12-24

Packages for Python, JavaScript, Go, Java, Ruby and PHP. All of them return the same texts, byte for byte.

### Added

- Python: the package `citeprocx` for Python 3.11 and later, with type hints, for Linux, macOS and Windows.
- JavaScript and TypeScript: the package `citeprocx` for Node, Deno, Bun, browsers and workers, without dependencies.
- Go: the module `github.com/eseifert/citeprocx/bindings/go`, which needs no cgo.
- Java: the library `de.erichseifert:citeprocx` for Java 22 and later, without JNI.
- Ruby: the gem `citeprocx` for Ruby 3.3 and later, with signatures in RBS.
- PHP: an extension for PHP 8.3 to 8.6, installed with PIE. It keeps compiled styles between requests.
- `citeprocx-locales` for Rust, Python, JavaScript, Java and Ruby: the locales of the CSL project, under CC BY-SA 3.0.
- WebAssembly: the C interface builds for `wasm32-unknown-unknown`, with `cpx_memory_new` and `cpx_memory_free` for arguments.

### Fixed

- `cpx_style_warnings` returns an empty list for a style that only names its parent, instead of an error.

### Rendered text

- Dates that are only a text, such as `forthcoming`, stand in the place of the year and are no longer repeated by APA and other styles.
- Seasons given as a text, such as `"season": "Spring"`, are shown in the place of the month instead of being ignored.
- A range within one era names it once, as in `1000–900 BC`. Before, it stood behind both years.
- A range has no dash if its end has none of the parts that are shown, as in a month and day without the year.

## [0.2.0] - 2026-12-24

A library for C and C++, and more output formats.

### Added

- Output as LaTeX, Typst, RTF, Markdown and reStructuredText.
- Output in runs of text with the same look, for programs that draw text themselves.
- A C library, `libciteprocx`, with a header that describes all functions.
- A C++17 header for this library with exceptions, standard types, and objects that free themselves.
- Files for pkg-config and CMake, so that C and C++ projects find the library.
- Archives with the C library for Linux, macOS and Windows in every release.
- The C interface as the crate `citeprocx-ffi`, to build the library with cargo-c.

### Rendered text

- Plain text has a space behind the label of an entry and a new line for each block. Before, they stood right next to each other, as in `[1]Doe`.

## [0.1.0] - 2026-12-23

The first release: the processor as a Rust crate.

### Added

#### Styles, locales and references

- Styles in CSL 1.0.2 and CSL-M are compiled once and can then be shared by any number of documents. All 2,869 published independent styles compile.
- Dependent styles name the style that they need.
- Locale files are read and merged by the fallback order of the specification. A style reports which ones it needs, and the application supplies them.
- References are read from CSL-JSON, including dates as parts or as text, and variables that stand in the note.
- Problems in a style that do not prevent its use are reported as warnings.

#### Rendering

- Text, numbers, ordinals, labels, dates, names, groups, conditions and macros of CSL 1.0.2.
- Names with et al., particles, suffixes, initials, labels, substitutes and the replacement of repeated authors in the bibliography.
- Sorting of citations and of the bibliography by the rules of each language, with particles as words of their own.
- Positions of cites such as "ibid.", the distance to earlier notes, and the number of the first note.
- Groups of cites, and collapsing by citation number, year or year suffix, with ranges.
- Ambiguous cites are told apart by names, given names, the `disambiguate` condition and year suffixes.
- Labels for references without one, for styles that cite with them.
- Alignment of the second field in the bibliography, and blocks with `display`.
- Text case including title case for English and the rules of Turkic languages, page ranges, quotation marks, and punctuation within quotation marks.
- Output as HTML and as plain text.

#### Documents

- Documents with citations and a bibliography that can be edited: insert, replace, move and remove citations, add, change and remove references.
- An update renders only what an edit can change, and reports which citations and entries have a new text.
- Single citations can be rendered without adding them to the document, for example for a preview.
- The style and the language of an open document can be changed.

#### CSL-M

- Style modules for jurisdictions. A style reports which ones the references need, and the application supplies them.
- Conditions for jurisdiction, court, language, container and precision of dates, also nested, and groups with `require` and `reject`.
- Layouts for the language of a reference, and `authority` and `institution` with subunits and short forms.
- Fields in several languages: the application chooses which transliterations and translations of names, titles and places are shown.
- Lists of abbreviations from the user, with `hereinafter` and short forms of classics.
- Parallel cites leave out what they share, and a series of them has one entry in the bibliography.
- Labels within numbers and locators, `locator-date` and `locator-extra`, sections of laws, and chapters that share the entry of their container.
- Parts of titles, small words chosen by the style, gender of ordinals, eras of Japan, ranges of years, and name order by language.
- Translations and reprints within a cite with `cs:alternative`, publishers with their own places, and terms defined by the style.

#### Tools for development

- Tools that run CSL engines on the test suite, on the tests of CSL-M and on all published styles, and compare them with citeproc-js.
- Lists of all known failures with the reason for each. A run fails if the lists are not exactly right.
- Adapters for this and eleven other engines in Rust, JavaScript, Go, PHP, Java, Ruby and Python, and a ranking by conformance, speed and memory.
- Fuzzers for styles, locales, references, rendering with edits, and CSL-M. They also run in CI.

#### Documentation

- A list of all deliberate differences from citeproc-js, and a comparison of the existing CSL engines.

### Performance

- Whole documents are rendered about 80 to 150 times as fast as with citeproc-js, and the last edits in a document with 500 citations about 15 to 55 times as fast.
- A document with 200 references takes less than 5 MB of memory, 1/22 to 1/35 of what citeproc-js needs.

### Security

- Configurable limits bound the size and nesting of all input, the work for each cite and document, and the output. Input beyond them is refused, never cut off.
- Document type declarations and entities in XML are refused, so styles cannot expand them or reach other files.
- The processor contains no `unsafe` code and has no access to files, the network or the environment.
- The work for all cites and entries is limited on average, so a style cannot use the most that one cite may take for all of them. This limit grows with the document.
- The limit on the work to tell cites apart grows with the number of references, so large documents are not refused.
- Reading a text counts as work by its length, so a style cannot test a long text again and again without reaching the limit.
- The size of everything that a document keeps is limited, because a long title that is cited often could fill the memory.
- Vulnerabilities can be reported in private, see the [security policy](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md).

[Unreleased]: https://github.com/eseifert/citeprocx/compare/v0.6.0...main
[0.6.0]: https://github.com/eseifert/citeprocx/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/eseifert/citeprocx/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/eseifert/citeprocx/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/eseifert/citeprocx/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/eseifert/citeprocx/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/eseifert/citeprocx/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/eseifert/citeprocx/releases/tag/v0.1.0
