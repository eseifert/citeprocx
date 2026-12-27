# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the package [citeprocx](https://www.npmjs.com/package/citeprocx).

```ts
import { Document, Style } from "citeprocx";
import { withLocales } from "citeprocx-locales";

const style = Style.parse(xml);
const document = new Document(style, await withLocales(style, { lang: "de-AT" }));
```

`withLocales` loads the locales for the style and the language in the options of a document, and adds them to these. `forStyle` returns only the locales, in another language if it is given as the second argument. Give the same one to the document then, or the terms come out in another language. `available` lists the languages, and `read` returns the XML for one of them. Each language is a module of its own, so that bundlers can split them and browsers only load what they need.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
