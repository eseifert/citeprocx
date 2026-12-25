// Plain data that goes into the module and comes out of it.

import { type Library, library } from "./library.js";

/** The form of all texts of a document. */
export type Format =
  "html" | "plain" | "latex" | "typst" | "rtf" | "markdown" | "restructuredtext" | "runs";

export const FORMATS: readonly Format[] = [
  "html",
  "plain",
  "latex",
  "typst",
  "rtf",
  "markdown",
  "restructuredtext",
  "runs",
];

/** What a cite shows of the authors, or of what the style puts in their place. */
export type Authors = "shown" | "hidden" | "only";

const AUTHORS: readonly Authors[] = ["shown", "hidden", "only"];

/** A reference within a citation. */
export interface Cite {
  readonly id: string;
  /** The place in the source, for example a page. */
  readonly locator?: string;
  /** The kind of locator, for example `"chapter"`. Pages if it is missing. */
  readonly label?: string;
  /** The text in front of it. It may contain the same markup as a title. */
  readonly prefix?: string;
  readonly suffix?: string;
  /**
   * `"hidden"` leaves out the authors, as in "(1999)", because they stand in the text.
   * `"only"` shows nothing else. For "Doe (1999)", cite the reference with `"only"` and
   * then with `"hidden"`.
   */
  readonly authors?: Authors;
}

/** One or more references that are cited at the same place. */
export interface Citation {
  readonly cites: Iterable<Cite | string>;
  /** The number of its footnote or endnote, or zero in the text. */
  readonly note?: number;
}

/** What can be cited: the `id` of a reference is enough. */
export type Citable = Citation | Cite | string | Iterable<Cite | string>;

const PARTS = ["locator", "label", "prefix", "suffix"] as const;

/** Runs something with a handle for a citation. */
export function withCitation<T>(lib: Library, citable: Citable, body: (handle: number) => T): T {
  let cites: Iterable<Cite | string>;
  let note = 0;
  if (typeof citable === "string" || "id" in citable) {
    cites = [citable];
  } else if ("cites" in citable) {
    cites = citable.cites;
    note = citable.note ?? 0;
  } else {
    cites = citable;
  }
  checkNote(note);
  // The caller's iterator could throw or use the library, so it comes first.
  const list = [...cites];
  const handle = lib.call("cpx_citation_new", note);
  try {
    for (const cite of list) {
      lib.with(() => {
        if (typeof cite === "string") {
          lib.run("cpx_citation_add", handle, ...lib.pass(cite));
          return;
        }
        lib.run("cpx_citation_add", handle, ...lib.pass(cite.id));
        PARTS.forEach((part, index) => {
          const value = cite[part];
          if (value) lib.run("cpx_citation_set", handle, index, ...lib.pass(value));
        });
        if (cite.authors) {
          const authors = AUTHORS.indexOf(cite.authors);
          if (authors < 0) throw new TypeError(`the authors must be one of ${AUTHORS.join(", ")}`);
          lib.run("cpx_citation_set_authors", handle, authors);
        }
      });
    }
    return body(handle);
  } finally {
    lib.free("cpx_citation_free", handle);
  }
}

export function checkNote(note: number): void {
  if (!Number.isInteger(note) || note < 0 || note > 0xffff_ffff) {
    throw new RangeError(`${note} is no number of a note`);
  }
}

/** An entry of the bibliography. */
export interface Entry {
  readonly id: string;
  readonly text: string;
  /**
   * What stands in the left margin, for example `"[1] "`, without markup. It is
   * empty if the style has no such part, and it is also in the text.
   */
  readonly label: string;
}

/** A reference as it looks without any others. */
export interface Rendered {
  readonly citation: string;
  /** The entry of the bibliography, or empty if the style has none. */
  readonly entry: string;
  /** The label of the entry. */
  readonly label: string;
}

/** A new text and the position of its citation or bibliography entry. */
export interface Change {
  readonly index: number;
  readonly text: string;
}

/** What an update has changed. */
export interface Changes {
  readonly citations: readonly Change[];
  readonly entries: readonly Change[];
  /** Whether entries of the bibliography were added, removed or moved. */
  readonly order: boolean;
}

/**
 * Upper bounds for untrusted input. The others keep their defaults, which leave
 * ample room above all published styles. They are counted in bytes and items,
 * not in time, so that the same input always gives the same result.
 */
export interface Limits {
  /** Size of a style or locale file. */
  readonly xmlBytes?: number;
  /** Number of elements in a style or locale file. */
  readonly xmlElements?: number;
  /** Nesting of elements in a style or locale file. */
  readonly xmlDepth?: number;
  /** Nesting of macro calls in a style. */
  readonly macroDepth?: number;
  /** Size of the references in JSON. */
  readonly jsonBytes?: number;
  /** Nesting of arrays and objects in the references. */
  readonly jsonDepth?: number;
  /** Number of references that are added at once. */
  readonly references?: number;
  /** Work for one cite or bibliography entry. */
  readonly renderSteps?: number;
  /** Work for all cites and entries of one update, on average. */
  readonly averageRenderSteps?: number;
  /** Work to tell the ambiguous cites of a document apart. */
  readonly disambiguationSteps?: number;
  /** What each reference adds to the limit before. */
  readonly averageDisambiguationSteps?: number;
  /** Size of one citation or bibliography entry, without markup. */
  readonly outputBytes?: number;
  /** Size of all texts that a document keeps. */
  readonly documentBytes?: number;
}

/** In the order of the constants in the C interface. */
const LIMITS: readonly (keyof Limits)[] = [
  "xmlBytes",
  "xmlElements",
  "xmlDepth",
  "macroDepth",
  "jsonBytes",
  "jsonDepth",
  "references",
  "renderSteps",
  "averageRenderSteps",
  "disambiguationSteps",
  "averageDisambiguationSteps",
  "outputBytes",
  "documentBytes",
];

/** Runs something with a handle for limits, which is null for the defaults. */
export function withLimits<T>(
  lib: Library,
  limits: Limits | undefined,
  body: (handle: number) => T,
): T {
  if (limits === undefined) return body(0);
  const handle = lib.call("cpx_limits_new");
  try {
    LIMITS.forEach((name, which) => {
      const value = limits[name];
      if (value === undefined) return;
      if (!Number.isInteger(value) || value < 0) {
        throw new RangeError(`the limit ${name} must be a natural number`);
      }
      // The module cannot count further, so more is the same as no limit.
      lib.run("cpx_limits_set", handle, which, Math.min(value, 0xffff_ffff));
    });
    return body(handle);
  } finally {
    lib.free("cpx_limits_free", handle);
  }
}

export type Version = "original" | "transliteration" | "translation";

const VERSIONS: readonly Version[] = ["original", "transliteration", "translation"];

/** What is shown of a field that the data has in several languages. */
export interface Versions {
  /**
   * The original by default. It also takes the place of a version that the data
   * does not have.
   */
  readonly main?: Version;
  /** Further versions behind the main one, each between two texts: `[" [", "]"]`. */
  readonly original?: readonly [prefix: string, suffix: string];
  readonly transliteration?: readonly [prefix: string, suffix: string];
  readonly translation?: readonly [prefix: string, suffix: string];
}

const GROUPS = ["persons", "institutions", "titles", "journals", "publishers", "places"] as const;

/**
 * What a document shows of fields that the data has in several languages, as in
 * the `multi` objects of Jurism. The lists contain tags such as `"ja-alalc97"`
 * or `"en"`, the preferred one first.
 */
export interface Languages {
  readonly transliterations?: readonly string[];
  readonly translations?: readonly string[];
  /** The versions by which references are sorted instead of the original. */
  readonly sorting?: readonly string[];
  readonly persons?: Versions;
  readonly institutions?: Versions;
  /** Titles of works, series and events, and genres and media. */
  readonly titles?: Versions;
  /** Titles of journals and other containers, and names of archives. */
  readonly journals?: Versions;
  readonly publishers?: Versions;
  /** Places of publishers, events and archives, and jurisdictions. */
  readonly places?: Versions;
}

/** Runs something with a handle for languages. */
export function withLanguages<T>(
  lib: Library,
  languages: Languages,
  body: (handle: number) => T,
): T {
  const handle = lib.call("cpx_languages_new");
  try {
    const lists = [languages.transliterations, languages.translations, languages.sorting];
    lists.forEach((tags = [], index) => {
      for (const tag of tags) {
        lib.with(() => {
          lib.run("cpx_languages_add", handle, index + 1, ...lib.pass(tag));
        });
      }
    });
    GROUPS.forEach((name, fields) => {
      const group = languages[name];
      if (group === undefined) return;
      const main = VERSIONS.indexOf(group.main ?? "original");
      if (main < 0) throw new TypeError(`main must be one of ${VERSIONS.join(", ")}`);
      lib.run("cpx_languages_set_main", handle, fields, main);
      VERSIONS.forEach((version, index) => {
        const around = group[version];
        if (around === undefined) return;
        lib.with(() => {
          const texts = [...lib.pass(around[0]), ...lib.pass(around[1])];
          lib.run("cpx_languages_show", handle, fields, index, ...texts);
        });
      });
    });
    return body(handle);
  } finally {
    lib.free("cpx_languages_free", handle);
  }
}

const LOOKS = [
  "italic",
  "oblique",
  "bold",
  "light",
  "smallCaps",
  "underline",
  "superscript",
  "subscript",
  "startsPart",
  "paragraph",
  "leftMargin",
  "rightInline",
  "indent",
] as const;

/**
 * The look of a run. `"startsPart"` means that the run is the first one in one
 * of the parts whose names follow, or behind it.
 */
export type Look = (typeof LOOKS)[number];

/** A piece of text that looks the same everywhere. */
export interface Run {
  readonly text: string;
  readonly looks: readonly Look[];
  /** The target of the link to which the run belongs. */
  readonly link?: string;
}

/** Takes a text of a document with the format `"runs"` apart. */
export function parseRuns(text: string): Run[] {
  const lib = library();
  const runs = lib.with(() => lib.make("cpx_runs_parse", ...lib.pass(text)));
  try {
    const texts = lib.texts(lib.call("cpx_runs_texts", runs));
    const looks = lib.numbers("cpx_runs_looks", runs, texts.length);
    const links = lib.texts(lib.call("cpx_runs_links", runs));
    return texts.map((part, i) => ({
      text: part,
      looks: LOOKS.filter((_, bit) => (looks[i]! >> bit) & 1),
      ...(links[i] && { link: links[i] }),
    }));
  } finally {
    lib.free("cpx_runs_free", runs);
  }
}
