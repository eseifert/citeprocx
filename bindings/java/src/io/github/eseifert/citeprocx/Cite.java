package io.github.eseifert.citeprocx;

import java.util.Objects;

/**
 * A reference within a citation. Parts that are missing are empty.
 *
 * @param id the id of the reference
 * @param locator the place in the source, for example a page
 * @param label the kind of locator, for example {@code "chapter"}; pages if it is empty
 * @param prefix the text in front of it, which may contain the same markup as a title
 * @param suffix the text behind it
 */
public record Cite(String id, String locator, String label, String prefix, String suffix) {
    /** Checks that nothing is null. */
    public Cite {
        Objects.requireNonNull(id);
        Objects.requireNonNull(locator);
        Objects.requireNonNull(label);
        Objects.requireNonNull(prefix);
        Objects.requireNonNull(suffix);
    }

    /**
     * Returns a cite of a whole source.
     *
     * @param id the id of the reference
     * @return the cite
     */
    public static Cite of(String id) {
        return new Cite(id, "", "", "", "");
    }

    /**
     * Returns the same cite with a page.
     *
     * @param page the number of the page, or several
     * @return a new cite
     */
    public Cite withPage(String page) {
        return withLocator(page, "page");
    }

    /**
     * Returns the same cite with a place in the source.
     *
     * @param locator the place
     * @param label the kind of place, for example {@code "chapter"}
     * @return a new cite
     */
    public Cite withLocator(String locator, String label) {
        return new Cite(id, locator, label, prefix, suffix);
    }

    /**
     * Returns the same cite with a text in front of it.
     *
     * @param prefix the text, usually with a space at its end
     * @return a new cite
     */
    public Cite withPrefix(String prefix) {
        return new Cite(id, locator, label, prefix, suffix);
    }

    /**
     * Returns the same cite with a text behind it.
     *
     * @param suffix the text
     * @return a new cite
     */
    public Cite withSuffix(String suffix) {
        return new Cite(id, locator, label, prefix, suffix);
    }
}
