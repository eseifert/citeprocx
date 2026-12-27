# citeprocx for Java

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and references can be untrusted: broken input throws an exception, and limits bound the work that it causes
- Java 22 and later, without other dependencies. The archive contains the library for Linux (glibc 2.28 and later, or musl) and macOS on x86-64 and ARM, and for Windows on x86-64

This is an early version. The interface can still change with every new minor version.

```xml
<dependency>
  <groupId>de.erichseifert</groupId>
  <artifactId>citeprocx</artifactId>
  <version>0.6.0</version>
</dependency>
<dependency>
  <groupId>de.erichseifert</groupId>
  <artifactId>citeprocx-locales</artifactId>
  <version>0.6.0</version>
</dependency>
```

`citeprocx-locales` contains the locale files of the CSL project. Leave it out if you have your own.

## Quick start

Download a style, for example [`apa.csl`](https://raw.githubusercontent.com/citation-style-language/styles/master/apa.csl).

```java
import de.erichseifert.citeprocx.Citation;
import de.erichseifert.citeprocx.Cite;
import de.erichseifert.citeprocx.Document;
import de.erichseifert.citeprocx.Name;
import de.erichseifert.citeprocx.Reference;
import de.erichseifert.citeprocx.References;
import de.erichseifert.citeprocx.Style;
import de.erichseifert.citeprocx.locales.Locales;
import java.nio.file.Path;
import java.time.Year;

class Example {
    public static void main(String[] args) throws Exception {
        var style = Style.load(Path.of("apa.csl"));
        var options = Document.builder(style).locales(Locales::forStyle);
        var references =
                References.of(
                        Reference.builder("doe", "book")
                                .title("On Citations")
                                .author(Name.of("Doe", "Jane"))
                                .issued(Year.of(2020))
                                .build());

        // All that a list of references needs:
        for (var entry : options.renderBibliography(references)) {
            System.out.println(entry.text());
        }

        // A document that is edited:
        try (Document document = options.build()) {
            document.addReferences(references);
            document.add(Citation.of(Cite.of("doe").withPage("12")).inNote(1));
            for (var change : document.update().citations()) {
                System.out.println(change.index() + " " + change.text());
            }
            System.out.println(document.bibliography().getFirst().text());
        }
    }
}
```

Java wants to know which code may call native libraries. Start your program with `--enable-native-access=ALL-UNNAMED`, or `--enable-native-access=de.erichseifert.citeprocx` if it uses modules. The manifest of an executable archive can contain `Enable-Native-Access: ALL-UNNAMED` instead. Without it, current versions print a warning, and a later one will refuse the call.

## Documents

`add`, `insert`, `set`, `remove` and `move` edit the citations of a document. They are cheap and only collected. `update` renders what they change and returns the new texts with their positions, so an editor only has to replace these. Reading a text before the update is an error, because it could be out of date.

`References.parse` reads CSL-JSON, `References.ofMaps` takes the maps of a JSON library, and `Reference.builder` is for programs that make references themselves. `References` that many documents share need to be read only once.

Close a document when it is no longer needed, because its memory is not part of the heap. Styles, locales and references are freed after garbage collection.

The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. HTML is escaped. Plain text is not, so a template must do it. With `links(true)`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

`document.renderEach(references)` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has a `CiteprocException` in its place. A `switch` tells it from a `Rendered`.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. This package does not contain them. `citeprocx-locales` has all locales. Its method `Locales.forStyle` finds those for the style and the language of a document. Without it, load the files that `Style.locales` lists with `Locale.load`, for the same language as that of the document.

Compile a style once and keep it. Many styles for single journals only name another one in `parent`, which you load instead. Pass their `defaultLocale` to the builder with `lang`.

How the bibliography is laid out is up to the application. The style tells what it wants with `hangingIndent`, `entrySpacing`, `lineSpacing` and `secondFieldAlign`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `label` of each entry, whose length tells how wide the column has to be.

## Errors and threads

A `CiteprocException` has a `kind`, which is `SYNTAX`, `INVALID` or `LIMIT`, and an `offset`, the byte of the input at which the error is, if it is known. The option `limits` changes the upper bounds for the size of the input and the work. The defaults leave ample room above all published styles. Mistakes of the program are an `IllegalArgumentException`, `IllegalStateException` or `IndexOutOfBoundsException`.

Styles, locales and references can be used by any number of threads. A document can too, but only one at a time makes progress. A virtual thread keeps its carrier thread while the library works.

At the first use, the library is unpacked into the directory for temporary files. If programs cannot be loaded from there, put the library into a file and name it with the system property `citeprocx.library`.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
