# Locales for citeprocx

The [locale files of the CSL project](https://github.com/citation-style-language/locales) for the library [`io.github.eseifert:citeprocx`](https://central.sonatype.com/artifact/io.github.eseifert/citeprocx).

```java
Style style = Style.load(Path.of("apa.csl"));
List<Locale> locales = Locales.forStyle(style);
```

`Locales.forStyle` returns the locales that the style needs, in another language if it is given as the second argument. `available` lists the languages, and `read` returns the XML for one of them.

The locale files come from the [Citation Style Language](https://citationstyles.org/) project and are licensed under the [Creative Commons Attribution-ShareAlike 3.0 Unported licence](https://creativecommons.org/licenses/by-sa/3.0/). They are not changed. The code of this package is under MIT or Apache-2.0.
