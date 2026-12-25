/** What is known about a style without reading it. */
export interface Info {
  /** The current name, such as `"nature-genetics"`. */
  name: string;
  title: string;
  /** The language of the style, for the option `lang` of a document. */
  lang?: string;
  /** The name of the style that this one uses under its own title, if any. */
  parent?: string;
  citationFormat: "author" | "author-date" | "label" | "note" | "numeric";
  /** The scientific fields in the terms of CSL. Many styles name none. */
  fields: string[];
}

/** The names of all styles, such as `"apa"`, without former ones. */
export const available: readonly string[];

/**
 * The style with this name, which can be a former one. Throws a `RangeError` if
 * there is none.
 */
export function find(name: string): Info;

/**
 * Reads the XML of a style, or of its parent if it has one. The promise is
 * rejected with a `RangeError` if there is none with this name.
 */
export function read(name: string): Promise<string>;
