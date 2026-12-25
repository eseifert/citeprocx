package de.erichseifert.citeprocx;

/**
 * An entry of the bibliography.
 *
 * @param id the id of the reference
 * @param text the text in the format of the document
 * @param label what stands in the left margin, for example {@code "[1] "}, without markup; it is
 *     empty if the style has no such part, and it is also in the text
 */
public record Entry(String id, String text, String label) {
    /**
     * Makes an entry without a label.
     *
     * @param id the id of the reference
     * @param text the text in the format of the document
     */
    public Entry(String id, String text) {
        this(id, text, "");
    }
}
