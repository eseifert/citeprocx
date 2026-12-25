# Packages for other languages

| Language | README | Install | How it works |
|---|---|---|---|
| C and C++ | [crates/ffi](../crates/ffi/README.md) | Archives of the release | The library itself |
| Python | [bindings/python](../bindings/python/README.md) | `pip install citeprocx[locales]` | `ctypes` over the library |
| JavaScript and TypeScript | [bindings/js](../bindings/js/README.md) | `npm install citeprocx citeprocx-locales` | A WebAssembly module |
| Go | [bindings/go](../bindings/go/README.md) | `go get github.com/eseifert/citeprocx/bindings/go` | The same module, run by [wazero](https://wazero.io/) |
| Java | [bindings/java](../bindings/java/README.md) | `de.erichseifert:citeprocx` and `de.erichseifert:citeprocx-locales` | The Foreign Function and Memory API over the library |
| Ruby | [bindings/ruby](../bindings/ruby/README.md) | `gem install citeprocx citeprocx-locales` | The `ffi` gem over the library |
| PHP | [bindings/php](../bindings/php/README.md) | `pie install eseifert/citeprocx` | An extension with the library inside |

Nobody needs a compiler, except for Python and PHP on platforms without a ready package. This page explains what all packages have in common and why they are built this way. Their READMEs explain how to use them.

## Concepts

The concepts are the same everywhere, while names and habits are those of each language.

| Concept | C | Meaning |
|---|---|---|
| Style | `cpx_style` | A compiled style. It never changes and can be shared by all threads. Its parent, locales and warnings are plain data |
| Locale | `cpx_locale` | A locale file. The application loads it, because the library opens no files |
| Document | `cpx_document` | References, citations and the bibliography in one style, language and format |
| Citation, cite | `cpx_citation` | A place in the document with a note number, and the references that are cited there with locator, label, prefix and suffix. A cite can leave out its authors or show nothing else |
| Changes | `cpx_changes` | The new texts after an update with their positions |
| Limits | `cpx_limits` | Upper bounds for untrusted input |

These rules hold for all languages:

- References are what the language uses for JSON: dictionaries, hashes, maps or arrays with the names of CSL-JSON. All packages also take CSL-JSON itself. Go and Java have a typed reference as well.
- Edits of a document are cheap and only collected. `update` renders them and returns the changes, so its cost is visible, its errors have a place, and an editor learns which texts to replace. Reading a text while there are edits that no update has rendered is an error that names `update`, because old or missing texts would easily go unnoticed. This also holds after an update that failed, so an application that wants to go on showing the old texts keeps them itself.
- Errors have a kind (`syntax`, `invalid`, `limit`), a message and, if known, the byte offset. Mistakes in the calling program are reported in the way the language has for them.
- A document is freed at the end of its block. Garbage collection only catches what was forgotten. In PHP, everything is freed with the last variable, or at the end of the request.
- A document belongs to one thread at a time. The packages protect it with a lock where threads are common, because two threads at once would corrupt memory.
- No handle, status or pointer is visible.
- `Style.locales` lists the locales that a style asks for, so the application can load exactly these files. If one is missing, its terms come from the next one in the list. If there is none of them at all, making the document is an error that points to the locales, because words such as "and" would silently be left out.
- The packages do not contain the locales, because these are under CC BY-SA 3.0. For Rust, Python, JavaScript, Java and Ruby, a [package of its own](../bindings/locales/README.md) offers them. Go programs embed the files that they need, and PHP programs can use the package of the CSL project. The same applies to the styles, which have [packages](../bindings/styles/README.md) for Python, JavaScript and Rust.
- One call renders a list of references without a document of its own, because that is all that many web pages need.

The [shared cases](../bindings/cases/README.md) are documents with all the texts that every package has to return for them, byte for byte. They cover the output formats, edits, notes, legal modules, several languages and limits.

## One library, one module

`.github/build-library.sh` builds the library once for each platform, and the packages for Python, Java, Ruby and PHP contain the same file. For Linux it is built in the images of the Python Packaging Authority, so it needs nothing but glibc 2.28 or musl. `bindings/build-wasm.sh` builds the WebAssembly module for JavaScript and Go. Both contain only what the C interface exports, no paths of the computer, and come with the licences of all dependencies.

| Platform | Python, PHP | Java, Ruby | JavaScript, Go |
|---|---|---|---|
| Linux with glibc, x86-64 and ARM | yes | yes | yes |
| Linux with musl, x86-64 and ARM | yes | yes | yes |
| macOS, x86-64 and ARM | yes | yes | yes |
| Windows, x86-64 | yes | yes | yes |
| Everything else | from source | no | yes, but in Go only amd64 and arm64 have machine code, and other processors are many times slower |

## Speed

Milliseconds for a document with 1,000 references and 1,000 citations: reading the references as JSON, adding the citations, one update, and reading all texts.

| | APA | IEEE |
|---|---:|---:|
| PHP 8.4 | 33 | 13 |
| Java 25 | 40 | 16 |
| Python 3.14 | 56 | 36 |
| Ruby 3.3 | 58 | 33 |
| Node 24 | 62 | 28 |
| Go 1.27 | 135 | 55 |

The fastest of twelve runs of version 0.3.0 on an AMD Ryzen 7 4800H with 16 threads, measured on 2026-12-24 with other programs running. They show the order of magnitude, not differences of a few percent. Java was measured after its compiler had warmed up. Its first bibliography appears about 0.3 s after the program starts.

Rendering takes most of the time. What the languages add is mainly the conversion of references and one call for each citation, so references that are already JSON should be passed as they are.

## WebAssembly

- The module has 1.9 MB, or 0.54 MB compressed with Brotli. More than half of it is the data for sorting in all languages. The `Intl.Collator` of browsers would save it, but then the order of a bibliography would depend on the browser.
- It is optimized for size with `opt-level = "s"`. Level 2 is 14% faster and 10% larger, and `"z"` is 60% slower and 4% smaller. `wasm-opt` saves less than 1% after compression, so it is not used.
- In JavaScript, all objects live in the memory of one module, so each worker loads its own. Elsewhere than in browsers, the import already loads it. If the module fails because of a bug, its objects refuse to go on, and new ones get a new module.
- In Go, an instance cannot be used by two goroutines at once, so each document has its own one with its own memory. Closed documents return it, and up to `GOMAXPROCS` instances wait for the next document together with the style they have compiled last. A new instance takes 0.3 ms and 2.2 MB. wazero compiles the module once for each process, which takes 0.15 s with 16 threads and 0.6 s with one. `Prepare` does it at a chosen time and can keep the result in a directory, from which it takes 0.02 s.

## Memory and security

- Styles, locales and references can come from strangers. The core has no `unsafe` code, does not touch files or the network, and bounds the work and the size of the output. The limits have the same names in all languages.
- The library has its own memory, which limits such as `memory_limit` in PHP or `-Xmx` in Java do not count. A compiled style takes 10 kB in the median and at most 216 kB, and a document with 1,000 references in APA has a peak of 6.4 MB.
- In Go and JavaScript, the processor can only reach the memory of its module.
- The packages for Python and Ruby load the library from their own directory, and Java unpacks it from the archive into a new directory that only the user can read. None of them searches for it elsewhere. A property of Java can name another file.
- PHP keeps compiled styles for later requests and finds them by the SHA-256 of their content, so nobody can make a style that is taken for another one. A setting bounds the size of this cache.
