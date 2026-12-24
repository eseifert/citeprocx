/**
 * A processor for the Citation Style Language (CSL). It turns references in CSL-JSON and a citation
 * style into citations and bibliographies, for whole documents and while somebody is writing.
 *
 * <p>A {@link io.github.eseifert.citeprocx.Style} and {@link io.github.eseifert.citeprocx.Locale}
 * objects are read from the files of the CSL project. They never change and can be shared by all
 * threads. A {@link io.github.eseifert.citeprocx.Document} has the citations and the bibliography.
 *
 * <p>All of these files and the references can be untrusted. Broken input gives a {@link
 * io.github.eseifert.citeprocx.CiteprocException}, and each {@link
 * io.github.eseifert.citeprocx.Limit} bounds the work that it causes.
 *
 * <p>No method takes or returns {@code null} unless it says so.
 */
package io.github.eseifert.citeprocx;
