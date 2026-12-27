# citeprocx for Go

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and references can be untrusted: broken input returns an error, and limits bound the work that it causes
- Pure Go without cgo, for Go 1.26 and later. The processor is a WebAssembly module of 2 MB that [wazero](https://wazero.io/) runs, so it cannot reach any other memory of your program

This is an early version. The interface can still change with every new minor version.

```sh
go get github.com/eseifert/citeprocx/bindings/go
```

## Quick start

Download a style and a locale, for example [`apa.csl`](https://raw.githubusercontent.com/citation-style-language/styles/master/apa.csl) and [`locales-en-US.xml`](https://raw.githubusercontent.com/citation-style-language/locales/master/locales-en-US.xml).

```go
package main

import (
	"embed"
	"fmt"
	"log"

	citeprocx "github.com/eseifert/citeprocx/bindings/go"
)

//go:embed apa.csl locales-*.xml
var files embed.FS

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

func run() error {
	xml, err := files.ReadFile("apa.csl")
	if err != nil {
		return err
	}
	style, err := citeprocx.ParseStyle(xml)
	if err != nil {
		return err
	}
	references := []citeprocx.Reference{{
		ID: "doe", Type: "book", Title: "On Citations",
		Author: []citeprocx.Name{{Family: "Doe", Given: "Jane"}},
		Issued: citeprocx.On(2020),
	}}

	// All that a list of references needs:
	entries, err := citeprocx.RenderBibliography(style, references, citeprocx.WithLocales(files))
	if err != nil {
		return err
	}
	fmt.Println(entries[0].Text)

	// A document that is edited:
	document, err := citeprocx.NewDocument(style, citeprocx.WithLocales(files))
	if err != nil {
		return err
	}
	defer document.Close()
	if err := document.AddReferences(references...); err != nil {
		return err
	}
	err = document.Append(citeprocx.Citation{
		Cites: []citeprocx.Cite{{ID: "doe", Locator: "12", Label: "page"}},
		Note:  1,
	})
	if err != nil {
		return err
	}
	changes, err := document.Update()
	if err != nil {
		return err
	}
	for _, change := range changes.Citations {
		fmt.Println(change.Index, change.Text)
	}
	entries, err = document.Bibliography()
	if err != nil {
		return err
	}
	fmt.Println(entries[0].Text)
	return nil
}
```

## Documents

`Append`, `Insert`, `Replace`, `Remove` and `Move` edit the citations of a document. They are cheap and only collected. `Update` renders what they change and returns the new texts with their positions, so an editor only has to replace these. Reading a text before the update is an error, because it could be out of date.

The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. HTML is escaped, so it can become a `template.HTML`. Plain text is not, so leave it a `string` and let `html/template` escape it. With `WithLinks()`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

`RenderEach` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has an error in `Err` instead of texts.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. This package does not contain them. `WithLocales` takes any `fs.FS`, such as an embedded one or `os.DirFS`, and opens only the files that the style needs. If the file for a language is missing, its terms come from the next one in `Style.Locales`, and finally from American English.

Many styles for single journals only name another one in `Parent`, which you load instead. Pass their `DefaultLocale` to `WithLang`.

How the bibliography is laid out is up to the application. The style tells what it wants with `HangingIndent`, `EntrySpacing`, `LineSpacing` and `SecondFieldAlign`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `Label` of each entry, whose length tells how wide the column has to be.

## Speed and memory

- The module is compiled to machine code when the package is used for the first time. This took 0.15 s on a processor with 16 threads and 0.6 s on one of them. `Prepare` does it at a time that suits you and can keep the result in a directory, from which the next start took 0.02 s. There is machine code for amd64 and arm64. Other platforms use an interpreter, which is many times slower.
- Every open document has an instance of the module with 2 MB of memory or more. `Close` gives it back. As many instances as `GOMAXPROCS` stay ready for the next documents and remember the last style and its locales, so keep a `Style` instead of parsing it again.
- Styles can be used by any number of goroutines. A document can too, but only one at a time makes progress.

## Errors

`errors.Is` tells the kind of an error: `ErrSyntax`, `ErrInvalid` and `ErrLimit` for bad input, `ErrArgument` and `ErrPending` for mistakes of the program. `errors.As` with a `*citeprocx.Error` also gives the byte of the input at which the error is, if it is known. `WithLimits` changes the upper bounds for the size of the input and the work. The defaults leave ample room above all published styles.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.

The module contains the WebAssembly module of citeprocx. `LICENSES-THIRD-PARTY.txt` has the licences of the Rust code in it.
