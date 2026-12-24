package io.github.eseifert.citeprocx;

import java.util.List;

/**
 * What an update has changed.
 *
 * @param citations the new texts of citations
 * @param entries the new texts of bibliography entries
 * @param order whether entries of the bibliography were added, removed or moved
 */
public record Changes(List<Change> citations, List<Change> entries, boolean order) {
    /**
     * A new text.
     *
     * @param index the position of the citation or entry
     * @param text the text
     */
    public record Change(int index, String text) {}

    /** Copies the lists. */
    public Changes {
        citations = List.copyOf(citations);
        entries = List.copyOf(entries);
    }
}
