package de.erichseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.util.ArrayList;
import java.util.Collections;
import java.util.EnumSet;
import java.util.List;
import java.util.Set;

/**
 * A piece of text that looks the same everywhere.
 *
 * @param text the text without markup
 * @param looks how it looks
 * @param link the target of the link to which it belongs, or an empty text
 */
public record Run(String text, Set<Look> looks, String link) {
    /** A property of a run. */
    public enum Look {
        /** Italic. */
        ITALIC,
        /** Oblique. */
        OBLIQUE,
        /** Bold. */
        BOLD,
        /** Light. */
        LIGHT,
        /** Small capitals. */
        SMALL_CAPS,
        /** Underlined. */
        UNDERLINE,
        /** Superscript. */
        SUPERSCRIPT,
        /** Subscript. */
        SUBSCRIPT,
        /** The first run in one of the parts that the other names stand for, or behind it. */
        STARTS_PART,
        /** A paragraph of its own. */
        PARAGRAPH,
        /** The label in the margin. */
        LEFT_MARGIN,
        /** The text next to the label. */
        RIGHT_INLINE,
        /** An indented paragraph. */
        INDENT
    }

    /** Copies the set. */
    public Run {
        looks =
                Collections.unmodifiableSet(
                        looks.isEmpty() ? EnumSet.noneOf(Look.class) : EnumSet.copyOf(looks));
    }

    /**
     * Makes a run that belongs to no link.
     *
     * @param text the text without markup
     * @param looks how it looks
     */
    public Run(String text, Set<Look> looks) {
        this(text, looks, "");
    }

    /**
     * Takes a text of a document with the format {@link Format#RUNS} apart.
     *
     * @param text the text of a citation or an entry
     * @return the runs
     */
    public static List<Run> parse(String text) {
        byte[] raw = Library.utf8(text);
        try (var call = new Library.Call()) {
            MemorySegment handle = call.make(Library.RUNS_PARSE, call.pass(raw), (long) raw.length);
            try {
                List<String> texts = Library.texts(Library.pointer(Library.RUNS_TEXTS, handle));
                int[] looks =
                        Library.numbers(Library.pointer(Library.RUNS_LOOKS, handle), texts.size());
                List<String> links = Library.texts(Library.pointer(Library.RUNS_LINKS, handle));
                List<Run> runs = new ArrayList<>(texts.size());
                for (int i = 0; i < texts.size(); i++) {
                    runs.add(new Run(texts.get(i), looks(looks[i]), links.get(i)));
                }
                return Collections.unmodifiableList(runs);
            } finally {
                Library.call(Library.RUNS_FREE, handle);
            }
        }
    }

    private static Set<Look> looks(int bits) {
        Set<Look> looks = EnumSet.noneOf(Look.class);
        for (Look look : Look.values()) {
            if ((bits >> look.ordinal() & 1) != 0) {
                looks.add(look);
            }
        }
        return looks;
    }
}
