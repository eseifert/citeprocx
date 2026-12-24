package io.github.eseifert.citeprocx.locales;

import io.github.eseifert.citeprocx.Locale;
import io.github.eseifert.citeprocx.Style;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Finds locale files. Those that were read once stay in memory. */
public final class Locales {
    private static final List<String> AVAILABLE =
            new String(resource("index.txt"), StandardCharsets.UTF_8).lines().toList();
    private static final Map<String, Locale> LOADED = new ConcurrentHashMap<>();

    private Locales() {}

    private static byte[] resource(String name) {
        try (InputStream in = Locales.class.getResourceAsStream(name)) {
            return in.readAllBytes();
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    /**
     * Returns the languages for which there is a file.
     *
     * @return languages such as {@code "en-US"}
     */
    public static List<String> available() {
        return AVAILABLE;
    }

    /**
     * Reads the file for a language.
     *
     * @param lang one of the available languages
     * @return the XML
     * @throws IllegalArgumentException if there is no file for the language
     */
    public static byte[] read(String lang) {
        if (!AVAILABLE.contains(lang)) {
            throw new IllegalArgumentException("there is no locale " + lang);
        }
        return resource("locales-" + lang + ".xml");
    }

    /**
     * Returns the locales that a document with this style needs, in the language of the style.
     *
     * @param style the style
     * @return the locales
     */
    public static List<Locale> forStyle(Style style) {
        return forStyle(style, "");
    }

    /**
     * Returns the locales that a document with this style needs.
     *
     * @param style the style
     * @param lang the language of the document, or an empty text for that of the style
     * @return the locales
     */
    public static List<Locale> forStyle(Style style, String lang) {
        return style.locales(lang).stream()
                .filter(AVAILABLE::contains)
                .map(name -> LOADED.computeIfAbsent(name, key -> Locale.parse(read(key))))
                .toList();
    }
}
