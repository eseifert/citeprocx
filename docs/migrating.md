# Switching from another processor

Styles, locales and references stay as they are, because all processors read CSL and CSL-JSON. What changes are the calls and some details of the output. This page has the calls for [citeproc-js](#from-citeproc-js) and [citeproc-py](#from-citeproc-py), which most programs come from, and then [what looks different](#what-looks-different).

## What works differently everywhere

- **Locales are arguments.** The library opens no files and has no callback for them. A package such as `citeprocx-locales` picks those that a style needs, or the application loads what `style.locales()` lists.
- **The references are given, not asked for.** `add_references` takes all of them at once, and it does no harm if some are never cited. A reference with a known `id` replaces the old one.
- **Edits are collected.** Nothing is rendered before `update`, so a whole document costs one update. The result has only the texts that differ from before.
- **Citations have positions.** The document keeps the list of all citations. Inserting one moves the others, and an application that identifies citations in another way keeps its own list in the same order.
- **Texts come without a frame.** An entry of the bibliography is only its content. The element around it, such as `<div class="csl-entry">`, belongs to the application.
- **References that stand alone have a call of their own.** For search results or a preview of each work, `render_each` returns a citation and an entry for every reference, as if it were the only one. It takes one document for the style, and the content of that does not matter. A reference that exceeds a limit has an error in its place, so that a single one cannot keep the whole list from being shown.
- **An unknown `id` is an error**, at the call that uses it.
- **The language is a choice.** If the application gives one, it is used, also for a style that has its own in `default-locale`. Without it, the style decides.

## From citeproc-js

The names on the right are those of the [package for JavaScript](../bindings/js/README.md). In the other languages they are similar, such as `set_uncited` in Python.

| citeproc-js | citeprocx |
|---|---|
| `new CSL.Engine(sys, style, lang, true)` | `new Document(Style.parse(style), { locales, lang })` |
| `new CSL.Engine(sys, style, lang)` | The same with `lang: style.defaultLocale ?? lang` |
| `sys.retrieveLocale` | The option `locales`, for example from `forStyle(style, lang)` in `citeprocx-locales` |
| `sys.retrieveItem`, `updateItems(ids)` | `addReferences(references)` |
| `updateUncitedItems(ids)` | `setUncited(ids)` |
| `processCitationCluster(citation, before, after)` | `push`, `insert`, `replace`, `remove` or `move`, then `update()` |
| Its result: `bibchange` and a list of index, text and ID | `changes.citations`, `changes.entries` and `changes.order` |
| `rebuildProcessorState(citations, format, uncited)` | A new document with all citations and one `update()` |
| `makeCitationCluster(items)`, `previewCitationCluster(…)` | `render(citation)` after an `update()`. The references have to be cited or listed with `setUncited`. The text is that of a first citation, so never `ibid.` |
| `makeBibliography()` | `bibliography()` |
| `hangingindent`, `entryspacing`, `linespacing`, `second-field-align` in its result | `style.hangingIndent`, `entrySpacing`, `lineSpacing`, `secondFieldAlign` |
| `maxoffset` in its result | The length of the longest `label` of the entries, which is what stands in the left margin |
| `makeBibliography(filter)` | Nothing. Each entry has the `id` of its reference, so the application can filter them |
| `setOutputFormat("text")` | The option `format: "plain"`. A document has one format. [More formats](output-formats.md) are LaTeX, Typst, Markdown and others |
| `opt.development_extensions.wrap_url_and_doi` | The option `links: true`. [All formats](output-formats.md#links) but plain text have links, also from `PMID` and `PMCID` |
| `noteIndex` in `properties` | `note` of a citation |
| `"suppress-author": true`, `"author-only": true` | `authors: "hidden"`, `authors: "only"` |
| `near-note`, `position` and `first-reference-note-number` in a cite | Nothing. The document finds them out by itself |
| `sys.getAbbreviation` | `setAbbreviations(lists)` |
| `setLangTagsForCslTransliteration` and similar functions | `setLanguages(languages)` |

This is a program for a page with a list of references, before and after:

```js
const engine = new CSL.Engine(sys, styleXml, "en-US");
engine.updateItems(ids);
const [layout, entries] = engine.makeBibliography();
target.innerHTML = layout.bibstart + entries.join("") + layout.bibend;
```

```js
const style = Style.parse(styleXml);
const locales = await forStyle(style);
const entries = renderBibliography(style, references, { locales });
target.innerHTML = entries.map(({ text }) => `<div class="csl-entry">${text}</div>`).join("");
```

## From citeproc-py

| citeproc-py | citeprocx for [Python](../bindings/python/README.md) |
|---|---|
| `CitationStylesStyle("apa")` | `Style.from_path("apa.csl")`, or `Style.parse(citeprocx_styles.read("apa"))` with the [package `citeprocx-styles`](../bindings/styles/python/README.md) instead of `citeproc-py-styles` |
| `CiteProcJSON(references)` | The list itself, or a string with JSON |
| `CitationStylesBibliography(style, source, formatter.html)` | `Document(style, locales=locales)`, then `add_references(references)` |
| `formatter.plain`, `formatter.rst` | `format="plain"`, `format="restructuredtext"` |
| `Citation([CitationItem("doe")])` | `"doe"`, or a list of such texts |
| `CitationItem("doe", locator=Locator("page", "12"), prefix="see ")` | `Cite("doe", locator="12", label="page", prefix="see ")` |
| `register(citation)` for all citations, then `cite(citation, callback)` for each | `append(citation)` for all citations, one `update()`, then `document[0]` or `list(document)` |
| The callback for missing references | An error from `append` |
| `sort()` | Nothing. Bibliographies of styles that sort are sorted |
| `bibliography()` | `document.bibliography`, a list of entries with `id` and `text` |

citeproc-py changes each `id` to lower case. citeprocx keeps it, so the citation has to use the same letters as the reference. The texts are ordinary strings.

```python
document = CitationStylesBibliography(style, CiteProcJSON(references), formatter.html)
citation = Citation([CitationItem("doe", locator=Locator("page", "12"))])
document.register(citation)
print(document.cite(citation, lambda item: None))
print("\n".join(str(entry) for entry in document.bibliography()))
```

```python
document = Document(style, locales=citeprocx_locales.for_style(style))
document.add_references(references)
document.append(Cite("doe", locator="12", label="page"))
document.update()
print(document[0])
print("\n".join(entry.text for entry in document.bibliography))
```

## From other processors

| Processor | Its call | citeprocx |
|---|---|---|
| citeproc-java | `CSL.makeAdhocBibliography(style, items)` | `Document.builder(style).locales(locales).renderBibliography(references)` in the [package for Java](../bindings/java/README.md) |
| citeproc-php | `$processor->render($references, 'bibliography')` | `Citeprocx\render_bibliography` in the [extension for PHP](../bindings/php/README.md) |
| citeproc-ruby | `processor.import(items)`, `processor.bibliography` | `Citeprocx.render_bibliography` in the [gem](../bindings/ruby/README.md) |

## What looks different

In published styles, 94% of the texts are the same as those of citeproc-js. An application that compares old and new texts should expect these differences:

- **Text from the data is escaped.** `Q&A` becomes `Q&#38;A` in HTML and `Q\&A` in LaTeX. Only the markup that CSL allows in fields has a meaning, such as `<i>` and `<sub>`. An application that escaped texts itself has to stop doing so.
- **Fields in `note` count.** Zotero and other programs store what they have no field for there, such as `DOI: 10.1000/xyz` or `original-date: 1920`. These lines become variables, as in citeproc-js. citeproc-py ignores them.
- **Dates given as text are read**, such as `Sept. 2020`, also ranges with an en dash. Text that is no date is shown as it is.
- **Nothing is invented for an empty result.** If a style renders nothing for a reference, the text is empty. citeproc-js writes an error message in English into the document.
- **Citation keys of the style `bibtex` have small letters**, as in `doe_2020`, because the style asks for them. citeproc-js ignores this and writes `Doe_2020`.

[behaviour.md](behaviour.md) lists all differences that are known. If you find another one, [`conformance reduce`](../conformance/README.md#reducing-a-document-with-a-difference) turns it into a small example for a report.
