package io.github.eseifert.citeprocx;

/**
 * An entry of the bibliography.
 *
 * @param id the id of the reference
 * @param text the text in the format of the document
 */
public record Entry(String id, String text) {}
