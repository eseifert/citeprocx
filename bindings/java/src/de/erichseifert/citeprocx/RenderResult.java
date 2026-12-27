package de.erichseifert.citeprocx;

/**
 * What {@link Document#renderEach} returns for a reference: its texts, or an exception if it exceeds
 * a {@link Limit}. A {@code switch} tells them apart.
 */
public sealed interface RenderResult permits Rendered, CiteprocException {}
