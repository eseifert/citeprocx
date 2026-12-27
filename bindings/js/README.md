# citeprocx for JavaScript and TypeScript

A processor for the [Citation Style Language](https://citationstyles.org/) (CSL). It turns references in CSL-JSON and a citation style into citations and bibliographies, for whole documents and while somebody is writing.

- CSL 1.0.2 and the CSL-M extensions for legal and multilingual citations
- HTML, plain text, LaTeX, Typst, RTF, Markdown and reStructuredText, or runs of text for programs that draw it themselves
- Edits render only what they change
- Styles, locales and references can be untrusted: broken input throws an error, and limits bound the work that it causes
- WebAssembly with types and without dependencies, for Node (22 and later), Deno, Bun, browsers and workers

This is an early version. The interface can still change with every new minor version.

```sh
npm install citeprocx citeprocx-locales
```

## Quick start

Download a style, for example [`apa.csl`](https://raw.githubusercontent.com/citation-style-language/styles/master/apa.csl).

```ts
import { readFile } from "node:fs/promises";

import { Document, renderBibliography, Style } from "citeprocx";
import { withLocales } from "citeprocx-locales";

const style = Style.parse(await readFile("apa.csl"));
const options = await withLocales(style);

const references = [
  {
    id: "doe",
    type: "book",
    title: "On Citations",
    author: [{ family: "Doe", given: "Jane" }],
    issued: { "date-parts": [[2020]] },
  },
] as const;

// All that a list of references needs:
for (const { text } of renderBibliography(style, references, options)) console.log(text);

// A document that is edited:
const document = new Document(style, options);
document.addReferences(references);
document.push({ cites: [{ id: "doe", locator: "12", label: "page" }], note: 1 });
const changes = document.update();
for (const { index, text } of changes.citations) console.log(index, text);
console.log(document.bibliography()[0]?.text);
document.dispose();
```

In browsers, load the WebAssembly module once before anything else. It takes 0.5 MB with Brotli:

```ts
import { init } from "citeprocx";

await init();
```

It is the file `citeprocx.wasm` next to the code, which Vite, webpack and other bundlers find by themselves. If yours does not, or if the platform wants to compile modules itself as Cloudflare Workers do, pass an address, a `Response`, the bytes or a `WebAssembly.Module` to `init`. The file is also available as `citeprocx/citeprocx.wasm`. A page with a content security policy has to allow `'wasm-unsafe-eval'` in `script-src`.

## Documents

`push`, `insert`, `replace`, `remove` and `move` edit the citations of a document. They are cheap and only collected. `update` renders what they change and returns the new texts with their positions, so an editor only has to replace these. Reading a text before the update is an error, because it could be out of date.

A citation is the `id` of a reference, a cite with locator, label, prefix and suffix, a list of them, or an object with `cites` and the number of the `note`. For a sentence such as “Doe (1999) says”, a cite with `authors` set to `"hidden"` leaves out the authors, and one with `"only"` shows nothing else.

Documents take memory within the module. `dispose` frees it, and so does `using document = new Document(…)` at the end of the block. If a program forgets it, garbage collection does it some time later. Styles and locales are small and do not need this.

The [output formats](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md) need different things from the document around them. HTML is escaped. Plain text is not, so assign it to `textContent` and never to `innerHTML`. With the option `links: true`, addresses and identifiers such as a DOI [become links](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#links).

`document.renderEach(references)` renders each reference as if it were the only one, for example for the results of a search. It returns the citation and the bibliography entry of each and does not change the document, so one document is enough for all of them. One that exceeds a limit does not stop the others, but has a `CiteprocError` in its place, so check with `instanceof`.

## Styles and locales

The CSL project publishes [styles](https://github.com/citation-style-language/styles) and [locales](https://github.com/citation-style-language/locales) under CC BY-SA 3.0. This package does not contain them. `citeprocx-locales` has all locales and loads only those that a style needs. For other options than the defaults, write `await withLocales(style, { lang: "de-DE", links: true })`. Without this package, load the files that `style.locales(lang)` lists and pass them to `Locale.parse`, for the same language as that of the document. For servers that offer any style, [`citeprocx-styles`](https://www.npmjs.com/package/citeprocx-styles) has all of them.

Compile a style once and keep it. Many styles for single journals only name another one in `parent`, which you load instead. Pass their `defaultLocale` as `lang` to `withLocales`, which hands it on to the document.

How the bibliography is laid out is up to the application. The style tells what it wants with `hangingIndent`, `entrySpacing`, `lineSpacing` and `secondFieldAlign`, which [the documentation](https://github.com/eseifert/citeprocx/blob/main/docs/output-formats.md#layout-of-the-bibliography) explains. Numbers and other labels in the left margin are also in the `label` of each entry, whose length tells how wide the column has to be.

## Errors

A `CiteprocError` has a `code`, which is `"syntax"`, `"invalid"` or `"limit"`, and an `offset`, the byte of the input at which the error is, if it is known. The option `limits` changes the upper bounds for the size of the input and the work. The defaults leave ample room above all published styles.

The code `"internal"` means that the module ran out of memory or has a bug. Nobody knows the state of its memory then, so all objects from before are refused with the same error. Make new ones, which get a new instance of the module.

## More

- [Switching from another processor](https://github.com/eseifert/citeprocx/blob/main/docs/migrating.md)
- [Differences from citeproc-js](https://github.com/eseifert/citeprocx/blob/main/docs/behaviour.md) and [comparison with other processors](https://github.com/eseifert/citeprocx/blob/main/docs/engine-comparison.md)
- [Changelog](https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md)
- [How to report a vulnerability](https://github.com/eseifert/citeprocx/blob/main/SECURITY.md)

Licensed under either of Apache License, Version 2.0 or MIT License at your option.
