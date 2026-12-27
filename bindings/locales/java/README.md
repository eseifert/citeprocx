# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the library [`de.erichseifert:citeprocx`](https://central.sonatype.com/artifact/de.erichseifert/citeprocx).

```java
Style style = Style.load(Path.of("apa.csl"));
Document document = Document.builder(style).lang("de-AT").locales(Locales::forStyle).build();
```

The builder calls `Locales.forStyle` with the style and the language. Called directly, it returns the locales that the style needs, in another language if it is given as the second argument. The method itself can be an argument since version 0.6 of `citeprocx`. `available` lists the languages, and `read` returns the XML for one of them.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
