# Interfaces for other languages

This is a proposal for the packages that will follow the [C and C++ library](../crates/ffi/README.md): Python, JavaScript and TypeScript, Go, Java, Ruby and PHP. None of them exists yet. All sketches stand together, so that the concepts are the same everywhere while names and habits stay those of each language.

## Concepts

| Concept | C | Meaning |
|---|---|---|
| Style | `cpx_style` | A compiled style. It never changes and can be shared by all threads. Its parent, locales and warnings are plain data |
| Locale | `cpx_locale` | A locale file. The application loads it, because the library opens no files |
| Document | `cpx_document` | References, citations and the bibliography in one style, language and format |
| Citation, cite | `cpx_citation` | A place in the document with a note number, and the references that are cited there with locator, label, prefix and suffix |
| Changes | `cpx_changes` | The new texts after an update with their positions |
| Limits | `cpx_limits` | Upper bounds for untrusted input |

These rules hold for all languages:

- References are what the language uses for JSON: dictionaries, hashes, maps or arrays with the names of CSL-JSON. Languages with static types also have a typed reference.
- Edits of a document are cheap and only collected. `update` renders them and returns the changes, so its cost is visible, its errors have a place, and an editor learns which texts to replace. Reading a text while there are edits that no update has rendered is an error that names `update`, because old or missing texts would easily go unnoticed. This also holds after an update that failed, so an application that wants to go on showing the old texts keeps them itself.
- Errors have a kind (`syntax`, `invalid`, `limit`), a message and, if known, the byte offset. Mistakes in the calling program are reported in the way the language has for them.
- A document is freed at the end of its block. Garbage collection only catches what was forgotten.
- A document belongs to one thread at a time. The packages protect it with a lock where threads are common, because two threads at once would corrupt memory.
- No handle, status or pointer is visible.
- `Style.locales` lists the locales that a style asks for, so the application can load exactly these files. If one is missing, its terms come from the next one in the list. If there is none of them at all, making the document is an error that points to the package with the locales, because words such as "and" would silently be left out.
- The packages do not contain the locales, because these are under CC BY-SA 3.0. A separate package offers them and is only installed on request, in Python as `citeprocx[locales]`.
- The format is what the language uses for a choice from a short list: a text in Python and JavaScript, whose type lists the valid ones, a symbol in Ruby, and an enumeration or a constant elsewhere. An unknown one is an error that lists the valid ones.
- One call renders a list of references without a document of its own, because that is all that many web pages need.

The same document in every language: it cites one book, prints the citation and the bibliography.

## Python

`ctypes` over the library, which the wheel contains. One wheel for each platform works with all versions, with and without the global interpreter lock. Calls into the library let other threads run.

```python
import citeprocx

style = citeprocx.Style.from_path("apa.csl")
locales = [citeprocx.Locale.from_path(f"locales-{lang}.xml") for lang in style.locales()]

with citeprocx.Document(style, locales=locales, format="html") as document:
    document.add_references([{"id": "doe", "type": "book", "title": "A book"}])
    document.append(citeprocx.Cite("doe", locator="12", label="page"), note=1)
    changes = document.update()
    for index, text in changes.citations.items():
        print(index, text)
    for entry in document.bibliography:
        print(entry.id, entry.text)

entries = citeprocx.render_bibliography(style, references, locales=locales)
```

- `Style.parse` and `Locale.parse` take `bytes` or `str`, `from_path` any `os.PathLike`.
- A document is a mutable sequence of citations: `len(document)`, `document[3]`, `document[3] = …`, `del document[3]`, `document.insert(3, …)`.
- `CiteprocError` is a `ValueError` with `kind` and `offset`. A wrong index is an `IndexError`.
- Type hints for everything, including `TypedDict` classes for CSL-JSON and a `Literal` with the formats.

## JavaScript and TypeScript

A WebAssembly module with a small layer in TypeScript, for Node, Deno, Bun, browsers and workers. It has no dependencies.

```ts
import { Style, Locale, Document } from "citeprocx";

const style = Style.parse(await readFile("apa.csl"));
const locales = await Promise.all(
  style.locales().map(async (lang) => Locale.parse(await readFile(`locales-${lang}.xml`))),
);

using document = new Document(style, { locales, format: "html" });
document.addReferences([{ id: "doe", type: "book", title: "A book" }]);
document.push({ cites: [{ id: "doe", locator: "12", label: "page" }], note: 1 });
const changes = document.update();
for (const { index, text } of changes.citations) console.log(index, text);
for (const { id, text } of document.bibliography()) console.log(id, text);

const entries = renderBibliography(style, references, { locales });
```

- Loading the module is the only asynchronous step. In browsers it is `await init()`, and elsewhere it happens during the import.
- `using` frees a document. Without it, `document.dispose()` does.
- `CiteprocError` has a `code`, such as `"limit"`, and an `offset`.
- The type of `format` is a union of texts, so editors complete it and the compiler finds mistakes.
- Styles, locales and documents live in the memory of one module, so a worker loads its own.

## Go

The same WebAssembly module, embedded in the package and run by a runtime in pure Go, so that programs need no C compiler and can be built for every platform.

```go
style, err := citeprocx.ParseStyle(data)
if err != nil {
	return err
}
doc, err := citeprocx.NewDocument(style,
	citeprocx.WithLocales(os.DirFS("locales")),
	citeprocx.WithFormat(citeprocx.HTML))
if err != nil {
	return err
}
defer doc.Close()

err = doc.AddReferences(citeprocx.Reference{ID: "doe", Type: "book", Title: "A book"})
doc.Append(citeprocx.Citation{
	Cites: []citeprocx.Cite{{ID: "doe", Locator: "12", Label: "page"}},
	Note:  1,
})
changes, err := doc.Update()
for index, text := range changes.Citations() {
	fmt.Println(index, text)
}
for entry := range doc.Bibliography() {
	fmt.Println(entry.ID, entry.Text)
}
```

- Locales come from any `fs.FS`, from which the package opens only the files that the style lists.
- `errors.Is(err, citeprocx.ErrLimit)` tells the kind of an error, `errors.As` with `*citeprocx.Error` gives the offset.
- `AddJSON` reads CSL-JSON from an `io.Reader`.
- Every document has an instance of the module with its own memory, because an instance cannot be used by two goroutines at once. Compiled styles are therefore compiled again in each instance. Whether a pool of instances is needed has to be measured.

## Java

The Foreign Function and Memory API of Java 22, without JNI. The archive contains the library for each platform.

```java
Style style = Style.parse(Path.of("apa.csl"));
List<Locale> locales = style.locales().stream()
        .map(lang -> Locale.parse(Path.of("locales-" + lang + ".xml")))
        .toList();

try (Document document = Document.builder(style).locales(locales).format(Format.HTML).build()) {
    document.addReferences(List.of(
            Reference.builder("doe", "book").title("A book").author("Doe", "Jane").build()));
    document.add(Citation.of(Cite.of("doe").withLocator("12", "page")).withNote(1));
    Changes changes = document.update();
    changes.citations().forEach((index, text) -> System.out.println(index + " " + text));
    document.bibliography().forEach(entry -> System.out.println(entry.id() + " " + entry.text()));
}
```

- Citations, cites, entries and changes are records. References can also be a `Map` or CSL-JSON.
- `CiteprocException` is unchecked and has `kind()` and `offset()` as an `OptionalLong`.
- The programs need `--enable-native-access`, which the documentation has to say.

## Ruby

The `ffi` gem over the library. Long calls let other threads run.

```ruby
style = Citeprocx::Style.load("apa.csl")
locales = style.locales.map { |lang| Citeprocx::Locale.load("locales-#{lang}.xml") }

Citeprocx::Document.open(style, locales:, format: :html) do |document|
  document.add_references([{ id: "doe", type: "book", title: "A book" }])
  document.push(Citeprocx::Cite.new("doe", locator: "12", label: "page"), note: 1)
  changes = document.update
  changes.citations.each { |index, text| puts "#{index} #{text}" }
  document.bibliography.each { |entry| puts "#{entry.id} #{entry.text}" }
end

entries = Citeprocx.render_bibliography(style, references, locales:)
```

- Hashes can have symbols or strings as keys.
- A document is `Enumerable` over its citations, with `[]`, `[]=`, `insert`, `delete_at` and `size`.
- `Citeprocx::SyntaxError`, `InvalidError` and `LimitError` are `Citeprocx::Error`, which is a `StandardError`.
- Signatures in RBS.

## PHP

An extension in C with the library inside, because the `FFI` class is switched off for web requests by default. It is made for web applications: a request usually renders a few citations or one bibliography.

```php
$style = Citeprocx\Style::fromFile('apa.csl');
$locales = array_map(
    fn (string $lang) => Citeprocx\Locale::fromFile("locales-$lang.xml"),
    $style->locales(),
);

$document = new Citeprocx\Document($style, locales: $locales, format: Citeprocx\Format::Html);
$document->addReferences([['id' => 'doe', 'type' => 'book', 'title' => 'A book']]);
$document->add(new Citeprocx\Cite('doe', locator: '12', label: 'page'), note: 1);
$changes = $document->update();
foreach ($changes->citations as $index => $text) {
    echo $index, ' ', $text, "\n";
}
foreach ($document->bibliography() as $entry) {
    echo $entry->id, ' ', $entry->text, "\n";
}

$entries = Citeprocx\render_bibliography($style, $references, locales: $locales);
```

- Compiled styles and locales stay in the memory of the process between requests, found by their content, up to a size from the configuration.
- HTML is escaped, plain text is not. The documentation says so at every function that returns text.
- `Citeprocx\Exception` is a `RuntimeException`; `SyntaxException`, `InvalidException` and `LimitException` extend it. Mistakes in the program throw a `ValueError`.
- `Document` is `Countable`, `IteratorAggregate` and `ArrayAccess`. Results are `readonly` objects.
- Documents belong to one request and are freed at its end, also after a fatal error.

## What they need from the C interface

Each sketch was compared with the functions in [`citeprocx.h`](../crates/ffi/include/citeprocx.h):

| Need | Function |
|---|---|
| All texts with one call and one copy | `cpx_texts_data` and `cpx_texts_offsets` |
| Errors that stay with the call, for goroutines, fibers and virtual threads | the `cpx_error` in the last argument |
| References as JSON without a detour | `cpx_document_add_json` |
| A bibliography without citations | `cpx_references_ids`, `cpx_document_set_uncited`, `cpx_document_bibliography` |
| Any order in which a garbage collector frees objects | No handle needs another one to stay alive |
| No calls back into the language | There are none |
| Lists with the changed positions | `cpx_changes_citations`, `cpx_changes_entries` |

Two additions are planned with the packages that need them. The WebAssembly module has to export functions that allocate and free memory for the arguments, and a cache of styles in PHP needs to know how much memory a compiled style takes. Neither changes an existing function.
