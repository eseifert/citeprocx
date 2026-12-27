# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the package [citeprocx](https://pypi.org/project/citeprocx/). `pip install "citeprocx[locales]"` installs both.

```python
import citeprocx
import citeprocx_locales

style = citeprocx.Style.from_path("apa.csl")
document = citeprocx.Document(style, lang="de-AT", locales=citeprocx_locales.for_style)
```

The document calls `for_style` with the style and its language. Called directly, it returns the locales that the style needs, in another language if it is given as the second argument. The function itself can be an argument since version 0.6 of citeprocx. `available` lists the languages, and `read` returns the XML for one of them.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
