import type { Locale, Style } from "citeprocx";

/** The languages for which there is a file, such as `"en-US"`. */
export const available: readonly string[];

/** Loads the XML for one of the available languages. */
export function read(lang: string): Promise<string>;

/**
 * Loads the locales that a document with this style needs. `lang` is the
 * language of the document, by default that of the style.
 */
export function forStyle(style: Style, lang?: string): Promise<Locale[]>;
