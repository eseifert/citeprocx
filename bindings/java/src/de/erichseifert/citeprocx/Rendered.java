package de.erichseifert.citeprocx;

/**
 * A reference as it looks without any others.
 *
 * @param citation the text of its citation
 * @param text the text of its entry in the bibliography, or an empty one if the style has none
 * @param label the label of the entry, as in {@link Entry#label}
 */
public record Rendered(String citation, String text, String label) implements RenderResult {}
