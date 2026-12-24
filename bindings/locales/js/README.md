# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the package [citeprocx](https://www.npmjs.com/package/citeprocx).

```ts
import { Style } from "citeprocx";
import { forStyle } from "citeprocx-locales";

const style = Style.parse(xml);
const locales = await forStyle(style);
```

`forStyle` loads the locales that the style needs, in another language if it is given as the second argument. `available` lists the languages, and `read` returns the XML for one of them. Each language is a module of its own, so that bundlers can split them and browsers only load what they need.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
