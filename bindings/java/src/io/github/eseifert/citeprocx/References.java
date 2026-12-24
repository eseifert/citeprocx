package io.github.eseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/**
 * References that are ready for use. They never change, so any number of documents and threads can
 * use them.
 */
public final class References {
    final MemorySegment handle;

    private References(byte[] json, Map<Limit, Long> limits) {
        try (var call = new Library.Call()) {
            handle =
                    Style.compile(
                            call, Library.REFERENCES_PARSE, Library.REFERENCES_FREE, json, limits);
        }
    }

    /**
     * Reads references in CSL-JSON.
     *
     * @param json an array of objects or a single object
     * @return the references
     */
    public static References parse(String json) {
        return parse(Library.utf8(json));
    }

    /**
     * Reads references in CSL-JSON.
     *
     * @param json an array of objects or a single object
     * @return the references
     */
    public static References parse(byte[] json) {
        return parse(json, Map.of());
    }

    /**
     * Reads references in CSL-JSON.
     *
     * @param json an array of objects or a single object
     * @param limits bounds that differ from the defaults
     * @return the references
     */
    public static References parse(byte[] json, Map<Limit, Long> limits) {
        return new References(Objects.requireNonNull(json), limits);
    }

    /**
     * Takes references that a program made.
     *
     * @param references the references
     * @return the references
     */
    public static References of(Reference... references) {
        return of(List.of(references));
    }

    /**
     * Takes references that a program made.
     *
     * @param references the references
     * @return the references
     */
    public static References of(Collection<Reference> references) {
        return ofMaps(references.stream().map(Reference::toMap).toList());
    }

    /**
     * Takes references as a library for JSON returns them.
     *
     * @param references maps with the names of CSL-JSON, whose values are maps, collections, texts,
     *     numbers, booleans or {@code null}
     * @return the references
     */
    public static References ofMaps(Collection<? extends Map<String, ?>> references) {
        return parse(Json.write(references));
    }

    /**
     * Returns the names by which the references are cited.
     *
     * @return the names
     */
    public List<String> ids() {
        try (var call = new Library.Call()) {
            return Library.take(call.make(Library.REFERENCES_IDS, handle));
        }
    }
}
