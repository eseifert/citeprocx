package de.erichseifert.citeprocx;

/** What a cite shows of the authors, or of what the style puts in their place. */
public enum Authors {
    /** As the style wants it. */
    SHOWN,
    /** They are left out, as in "(1999)", because they stand in the text. */
    HIDDEN,
    /** Nothing else is shown. For "Doe (1999)", add a second cite with {@link #HIDDEN}. */
    ONLY
}
