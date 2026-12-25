package de.erichseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.util.Arrays;
import java.util.List;
import java.util.function.Function;

/**
 * One or more references that are cited at the same place.
 *
 * @param cites the references
 * @param note the number of the footnote or endnote, or zero in the text
 */
public record Citation(List<Cite> cites, long note) {
    private static final long LAST_NOTE = 0xffff_ffffL;

    /** Copies the list and checks the number. */
    public Citation {
        cites = List.copyOf(cites);
        checkNote(note);
    }

    static void checkNote(long note) {
        if (note < 0 || note > LAST_NOTE) {
            throw new IllegalArgumentException(note + " is no number of a note");
        }
    }

    /**
     * Returns a citation in the text.
     *
     * @param cites the references
     * @return the citation
     */
    public static Citation of(Cite... cites) {
        return new Citation(List.of(cites), 0);
    }

    /**
     * Returns a citation in the text without locators.
     *
     * @param ids the ids of the references
     * @return the citation
     */
    public static Citation of(String... ids) {
        return new Citation(Arrays.stream(ids).map(Cite::of).toList(), 0);
    }

    /**
     * Returns the same citation in a note.
     *
     * @param note the number of the note
     * @return a new citation
     */
    public Citation inNote(long note) {
        return new Citation(cites, note);
    }

    /** Runs something with a handle for this citation. */
    <T> T with(Function<MemorySegment, T> body) {
        MemorySegment handle = Library.pointer(Library.CITATION_NEW, (int) note);
        try (var call = new Library.Call()) {
            for (Cite cite : cites) {
                byte[] id = Library.utf8(cite.id());
                call.run(Library.CITATION_ADD, handle, call.pass(id), (long) id.length);
                set(call, handle, 0, cite.locator());
                set(call, handle, 1, cite.label());
                set(call, handle, 2, cite.prefix());
                set(call, handle, 3, cite.suffix());
                if (cite.authors() != Authors.SHOWN) {
                    call.run(Library.CITATION_SET_AUTHORS, handle, cite.authors().ordinal());
                }
            }
            return body.apply(handle);
        } finally {
            Library.call(Library.CITATION_FREE, handle);
        }
    }

    private static void set(Library.Call call, MemorySegment handle, int part, String value) {
        if (!value.isEmpty()) {
            byte[] raw = Library.utf8(value);
            call.run(Library.CITATION_SET, handle, part, call.pass(raw), (long) raw.length);
        }
    }
}
