# Styles for citeprocx

The [styles of the CSL project](https://github.com/citation-style-language/styles) for [citeprocx](https://www.npmjs.com/package/citeprocx) and other processors: more than 2,800 styles, and the names of 8,000 journals that use them. All of them take 6 MB and need no network. The package is for servers and tools with Node.js, Deno or Bun. In a browser, load only the style that you need, for example from `https://www.zotero.org/styles/apa`.

```sh
npm install citeprocx citeprocx-locales citeprocx-styles
```

```ts
import { renderBibliography, Style } from "citeprocx";
import { forStyle } from "citeprocx-locales";
import { find, read } from "citeprocx-styles";

const { name, lang } = find("nature-genetics");
const style = Style.parse(await read(name));
const locales = await forStyle(style, lang);

const references = [
  { id: "doe", type: "book", title: "On Citations", author: [{ family: "Doe" }] },
] as const;
for (const { text } of renderBibliography(style, references, { locales, lang })) console.log(text);
```

- `find` returns the `name`, the `title`, the `lang`, the `parent`, the `citationFormat` and the `fields` of a style. Many journals only use the style of another one, their `parent`, in their own language. Pass `lang` when you render, or the language that your users have chosen
- `read` returns the XML of a style. For a journal with a `parent`, that is the one of the parent
- `available` lists the names of all styles. With `find`, they can be filtered: every style has a citation format, such as `"numeric"`, while many name no scientific field. They are the file names of the CSL project and the last part of addresses such as `http://www.zotero.org/styles/apa`

`find` and `read` also know the former names of styles. For an unknown name, they fail with a `RangeError`.

The version is the date of the release. Styles change almost every day, and a new version comes out every month. Pin it if the output must stay the same.

The styles come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
