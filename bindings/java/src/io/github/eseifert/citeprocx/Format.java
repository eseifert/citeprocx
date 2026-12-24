package io.github.eseifert.citeprocx;

/** The form of all texts of a document. */
public enum Format {
    /** HTML, in which the texts are escaped. */
    HTML,
    /** Text without markup. It is not escaped, so a template must do it. */
    PLAIN,
    /** LaTeX. */
    LATEX,
    /** Typst. */
    TYPST,
    /** Rich Text Format. */
    RTF,
    /** CommonMark. */
    MARKDOWN,
    /** reStructuredText. */
    RESTRUCTURED_TEXT,
    /** For programs that draw the text themselves. {@link Run#parse} takes it apart. */
    RUNS
}
