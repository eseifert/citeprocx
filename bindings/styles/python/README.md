# Styles for citeprocx

The [styles of the CSL project](https://github.com/citation-style-language/styles) for [citeprocx](https://pypi.org/project/citeprocx/) and other processors: more than 2,800 styles, and the names of 8,000 journals that use them. All of them take 6 MB and need no network.

```sh
pip install "citeprocx[locales]" citeprocx-styles
```

```python
import citeprocx
import citeprocx_locales
import citeprocx_styles

info = citeprocx_styles.find("nature-genetics")
style = citeprocx.Style.parse(citeprocx_styles.read(info.name))
locales = citeprocx_locales.for_style(style, info.lang)

references = [{"id": "doe", "type": "book", "title": "On Citations", "author": [{"family": "Doe"}]}]
for entry in citeprocx.render_bibliography(style, references, locales=locales, lang=info.lang):
    print(entry.text)
```

- `find` returns the `name`, the `title`, the `lang`, the `parent`, the `citation_format` and the `fields` of a style. Many journals only use the style of another one, their `parent`, in their own language. Pass `lang` when you render, or the language that your users have chosen
- `read` returns the XML of a style. For a journal with a `parent`, that is the one of the parent
- `available` returns the names of all styles. With `find`, they can be filtered: every style has a citation format, such as `"numeric"`, while many name no scientific field. They are the file names of the CSL project and the last part of addresses such as `http://www.zotero.org/styles/apa`

`find` and `read` also know the former names of styles. For an unknown name, they raise `KeyError`.

The version is the date of the release. Styles change almost every day, and a new version comes out every month. Pin it if the output must stay the same.

The styles come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
