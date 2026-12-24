package io.github.eseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.util.Map;
import java.util.function.Function;

/**
 * Upper bounds for untrusted input. The defaults leave ample room above all published styles. They
 * are counted in bytes and items, not in time, so that the same input always gives the same result.
 *
 * <p>Methods that take limits want a map with those to change: {@code Map.of(Limit.REFERENCES,
 * 1_000L)}.
 */
public enum Limit {
    /** Size of a style or locale file. */
    XML_BYTES,
    /** Number of elements in a style or locale file. */
    XML_ELEMENTS,
    /** Nesting of elements in a style or locale file. */
    XML_DEPTH,
    /** Nesting of macro calls in a style. */
    MACRO_DEPTH,
    /** Size of the references in JSON. */
    JSON_BYTES,
    /** Nesting of arrays and objects in the references. */
    JSON_DEPTH,
    /** Number of references that are added at once. */
    REFERENCES,
    /** Work for one cite or bibliography entry. */
    RENDER_STEPS,
    /** Work for all cites and entries of one update, on average. */
    AVERAGE_RENDER_STEPS,
    /** Work to tell the ambiguous cites of a document apart. */
    DISAMBIGUATION_STEPS,
    /** What each reference adds to the limit before. */
    AVERAGE_DISAMBIGUATION_STEPS,
    /** Size of one citation or bibliography entry, without markup. */
    OUTPUT_BYTES,
    /** Size of all texts that a document keeps. */
    DOCUMENT_BYTES;

    /** Runs something with a handle for limits, which is null for the defaults. */
    static <T> T with(Map<Limit, Long> limits, Function<MemorySegment, T> body) {
        if (limits.isEmpty()) {
            return body.apply(MemorySegment.NULL);
        }
        MemorySegment handle = Library.pointer(Library.LIMITS_NEW);
        try (var call = new Library.Call()) {
            limits.forEach((limit, value) -> {
                if (value < 0) {
                    throw new IllegalArgumentException(limit + " must not be negative");
                }
                call.run(Library.LIMITS_SET, handle, limit.ordinal(), (long) value);
            });
            return body.apply(handle);
        } finally {
            Library.call(Library.LIMITS_FREE, handle);
        }
    }
}
