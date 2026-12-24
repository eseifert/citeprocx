package io.github.eseifert.citeprocx;

import java.io.IOException;
import java.lang.foreign.MemorySegment;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;

/**
 * The terms, dates and punctuation of a language. It never changes, so any number of threads can
 * use it.
 */
public final class Locale {
    final MemorySegment handle;
    private final String lang;

    private Locale(byte[] xml, Map<Limit, Long> limits) {
        try (var call = new Library.Call()) {
            handle = Style.compile(call, Library.LOCALE_PARSE, Library.LOCALE_FREE, xml, limits);
            lang = call.text(Library.LOCALE_LANG, handle);
        }
    }

    /**
     * Reads a locale file, such as {@code locales-en-US.xml}.
     *
     * @param path the file
     * @return the locale
     * @throws IOException if the file cannot be read
     */
    public static Locale load(Path path) throws IOException {
        return parse(Files.readAllBytes(path));
    }

    /**
     * Reads the content of a locale file.
     *
     * @param xml the content
     * @return the locale
     */
    public static Locale parse(String xml) {
        return parse(Library.utf8(xml));
    }

    /**
     * Reads the content of a locale file.
     *
     * @param xml the content
     * @return the locale
     */
    public static Locale parse(byte[] xml) {
        return parse(xml, Map.of());
    }

    /**
     * Reads the content of a locale file.
     *
     * @param xml the content
     * @param limits bounds that differ from the defaults
     * @return the locale
     */
    public static Locale parse(byte[] xml, Map<Limit, Long> limits) {
        return new Locale(Objects.requireNonNull(xml), limits);
    }

    /**
     * Returns the language, such as {@code "de-AT"}.
     *
     * @return the language, if the file names it
     */
    public Optional<String> lang() {
        return Optional.ofNullable(lang);
    }
}
