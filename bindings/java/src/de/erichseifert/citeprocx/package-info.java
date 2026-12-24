/**
 * A processor for the Citation Style Language (CSL). It turns references in CSL-JSON and a citation
 * style into citations and bibliographies, for whole documents and while somebody is writing.
 *
 * <p>A {@link de.erichseifert.citeprocx.Style} and {@link de.erichseifert.citeprocx.Locale}
 * objects are read from the files of the CSL project. They never change and can be shared by all
 * threads. A {@link de.erichseifert.citeprocx.Document} has the citations and the bibliography.
 *
 * <p>All of these files and the references can be untrusted. Broken input gives a {@link
 * de.erichseifert.citeprocx.CiteprocException}, and each {@link
 * de.erichseifert.citeprocx.Limit} bounds the work that it causes.
 *
 * <p>No method takes or returns {@code null} unless it says so.
 */
package de.erichseifert.citeprocx;
