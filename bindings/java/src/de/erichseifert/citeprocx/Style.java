package de.erichseifert.citeprocx;

import java.io.IOException;
import java.lang.foreign.MemorySegment;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;

/**
 * A compiled style. It never changes, so any number of documents and threads can use it. Compile a
 * style once and keep it.
 */
public final class Style {
    final MemorySegment handle;

    private Style(MemorySegment handle) {
        this.handle = handle;
    }

    static MemorySegment compile(
            Library.Call call,
            Library.Function parse,
            Library.Function free,
            byte[] data,
            Map<Limit, Long> limits) {
        return Limit.with(
                limits,
                raw ->
                        Library.owned(
                                call.make(parse, call.pass(data), (long) data.length, raw), free));
    }

    /**
     * Reads and compiles a style file.
     *
     * @param path the file
     * @return the style
     * @throws IOException if the file cannot be read
     */
    public static Style load(Path path) throws IOException {
        return parse(Files.readAllBytes(path));
    }

    /**
     * Compiles the content of a style file.
     *
     * @param xml the content
     * @return the style
     */
    public static Style parse(String xml) {
        return parse(Library.utf8(xml));
    }

    /**
     * Compiles the content of a style file.
     *
     * @param xml the content
     * @return the style
     */
    public static Style parse(byte[] xml) {
        return parse(xml, Map.of());
    }

    /**
     * Compiles the content of a style file.
     *
     * <p>Many styles for single journals only name another style. For them, {@link #parent} is the
     * address of the one to load instead.
     *
     * @param xml the content
     * @param limits bounds that differ from the defaults
     * @return the style
     */
    public static Style parse(byte[] xml, Map<Limit, Long> limits) {
        Objects.requireNonNull(xml);
        try (var call = new Library.Call()) {
            return new Style(compile(call, Library.STYLE_PARSE, Library.STYLE_FREE, xml, limits));
        }
    }

    private String text(Library.Function function) {
        try (var call = new Library.Call()) {
            return call.text(function, handle);
        }
    }

    /**
     * Returns the identifier, usually an address.
     *
     * @return the identifier
     */
    public String id() {
        return Objects.requireNonNullElse(text(Library.STYLE_ID), "");
    }

    /**
     * Returns the name for a list of styles.
     *
     * @return the name
     */
    public String title() {
        return Objects.requireNonNullElse(text(Library.STYLE_TITLE), "");
    }

    /**
     * Returns the identifier of the style to use instead of this one.
     *
     * @return the identifier, or nothing if this style can be used
     */
    public Optional<String> parent() {
        return Optional.ofNullable(text(Library.STYLE_PARENT));
    }

    /**
     * Returns the language that the style is meant for. If a style only names its parent, pass this
     * language to the document.
     *
     * @return the language, if the style has one
     */
    public Optional<String> defaultLocale() {
        return Optional.ofNullable(text(Library.STYLE_DEFAULT_LOCALE));
    }

    /**
     * Tells whether citations belong into footnotes or endnotes.
     *
     * @return whether they do
     */
    public boolean usesNotes() {
        return Library.test(Library.STYLE_USES_NOTES, handle);
    }

    /**
     * Tells whether the style has a bibliography.
     *
     * @return whether it does
     */
    public boolean hasBibliography() {
        return Library.test(Library.STYLE_HAS_BIBLIOGRAPHY, handle);
    }

    /**
     * Tells whether all lines of a bibliography entry but the first are indented. The application
     * lays out the entries, so it has to do this, and also what the next three methods tell.
     *
     * @return whether they are
     */
    public boolean hangingIndent() {
        return Library.test(Library.STYLE_HANGING_INDENT, handle);
    }

    /**
     * Returns the space between two bibliography entries.
     *
     * @return a multiple of the height of a line
     */
    public int entrySpacing() {
        return (int) Library.call(Library.STYLE_ENTRY_SPACING, handle);
    }

    /**
     * Returns the distance of the lines in the bibliography.
     *
     * @return a multiple of the height of a line
     */
    public int lineSpacing() {
        return (int) Library.call(Library.STYLE_LINE_SPACING, handle);
    }

    /**
     * Returns where the first field of a bibliography entry stands, such as its number.
     *
     * @return the place, or nothing if this field does not stand apart
     */
    public Optional<SecondFieldAlign> secondFieldAlign() {
        return switch ((int) Library.call(Library.STYLE_SECOND_FIELD_ALIGN, handle)) {
            case 1 -> Optional.of(SecondFieldAlign.FLUSH);
            case 2 -> Optional.of(SecondFieldAlign.MARGIN);
            default -> Optional.empty();
        };
    }

    /**
     * Returns problems that do not keep the style from working.
     *
     * @return a message for each problem
     */
    public List<String> warnings() {
        try (var call = new Library.Call()) {
            return Library.take(call.make(Library.STYLE_WARNINGS, handle));
        }
    }

    /**
     * Returns the languages of the locale files that a document in the language of the style needs.
     *
     * @return the languages, the most important one first
     */
    public List<String> locales() {
        return locales("");
    }

    /**
     * Returns the languages of the locale files that a document needs. If a file is missing, its
     * terms come from the next one. The codes are safe to use in file names.
     *
     * @param lang the language of the document
     * @return the languages, the most important one first
     */
    public List<String> locales(String lang) {
        byte[] raw = Library.utf8(lang);
        try (var call = new Library.Call()) {
            return Library.take(
                    call.make(Library.STYLE_LOCALES, handle, call.pass(raw), (long) raw.length));
        }
    }

    /**
     * For CSL-M: returns names of modules that could hold rules for these references. Load those
     * that exist, add them with {@link #withModules}, and ask again, because a module can refer to
     * another one.
     *
     * @param references the references of the document
     * @param lang the language of the document, or an empty text for that of the style
     * @return the names
     */
    public List<String> modules(References references, String lang) {
        byte[] raw = Library.utf8(lang);
        try (var call = new Library.Call()) {
            return Library.take(
                    call.make(
                            Library.STYLE_MODULES,
                            handle,
                            call.pass(raw),
                            (long) raw.length,
                            references.handle));
        }
    }

    /**
     * For CSL-M: returns a style that also has these modules.
     *
     * @param modules the content of the files by the names of the modules
     * @return a new style
     */
    public Style withModules(Map<String, byte[]> modules) {
        return withModules(modules, Map.of());
    }

    /**
     * For CSL-M: returns a style that also has these modules.
     *
     * @param modules the content of the files by the names of the modules
     * @param limits bounds that differ from the defaults
     * @return a new style
     */
    public Style withModules(Map<String, byte[]> modules, Map<Limit, Long> limits) {
        MemorySegment copy =
                Library.owned(Library.pointer(Library.STYLE_COPY, handle), Library.STYLE_FREE);
        return Limit.with(
                limits,
                raw -> {
                    modules.forEach((name, xml) -> addModule(copy, Library.utf8(name), xml, raw));
                    return new Style(copy);
                });
    }

    private static void addModule(
            MemorySegment style, byte[] name, byte[] xml, MemorySegment limits) {
        try (var call = new Library.Call()) {
            call.run(
                    Library.STYLE_ADD_MODULE,
                    style,
                    call.pass(name),
                    (long) name.length,
                    call.pass(xml),
                    (long) xml.length,
                    limits);
        }
    }
}
