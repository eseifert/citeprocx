# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the gem [`citeprocx`](https://rubygems.org/gems/citeprocx).

```ruby
require "citeprocx-locales"

style = Citeprocx::Style.load("apa.csl")
document = Citeprocx::Document.new(style, lang: "de-AT", locales: Citeprocx::Locales)
```

The document calls `for_style` with the style and its language. Called directly, it returns the locales that the style needs, in another language with `lang: "de-AT"`. The module itself can be an argument since version 0.6 of `citeprocx`. `AVAILABLE` lists the languages, and `read` returns the XML for one of them.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this gem is under MIT or Apache-2.0.
