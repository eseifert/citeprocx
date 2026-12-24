// Styles and locales.

import type { Reference } from "./csl-json.js";
import { type Limits, withLimits } from "./data.js";
import { type Data, Handle, library } from "./library.js";

/**
 * References as objects with the names of CSL-JSON, or as CSL-JSON itself.
 */
export type References = Data | Reference | Iterable<Reference>;

export function jsonOf(references: References | object): Data {
  if (
    typeof references === "string" ||
    references instanceof Uint8Array ||
    references instanceof ArrayBuffer
  ) {
    return references;
  }
  return JSON.stringify(Symbol.iterator in references ? [...references] : references);
}

/** The terms, dates and punctuation of a language. It never changes. */
export class Locale {
  /** @internal */
  readonly handle: Handle;

  private constructor(lib = library(), address: number) {
    this.handle = new Handle(this, lib, address, "cpx_locale_free");
  }

  /** Reads a locale file, such as `locales-en-US.xml`. */
  static parse(xml: Data, limits?: Limits): Locale {
    const lib = library();
    const address = withLimits(lib, limits, (raw) =>
      lib.with(() => lib.make("cpx_locale_parse", ...lib.pass(xml), raw)),
    );
    return new Locale(lib, address);
  }

  /** The language, such as `"de-AT"`. */
  get lang(): string | undefined {
    return this.handle.library.text("cpx_locale_lang", this.handle.address);
  }
}

/** A compiled style. It never changes, so any number of documents can use it. */
export class Style {
  /** @internal */
  readonly handle: Handle;

  private constructor(lib = library(), address: number) {
    this.handle = new Handle(this, lib, address, "cpx_style_free");
  }

  /**
   * Reads and compiles a style file.
   *
   * Many styles for single journals only name another style. For them, `parent`
   * is the address of the one to load instead.
   */
  static parse(xml: Data, limits?: Limits): Style {
    const lib = library();
    const address = withLimits(lib, limits, (raw) =>
      lib.with(() => lib.make("cpx_style_parse", ...lib.pass(xml), raw)),
    );
    return new Style(lib, address);
  }

  #text(name: `cpx_${string}`): string | undefined {
    return this.handle.library.text(name, this.handle.address);
  }

  /** The identifier, usually an address. */
  get id(): string {
    return this.#text("cpx_style_id") ?? "";
  }

  /** The name for a list of styles. */
  get title(): string {
    return this.#text("cpx_style_title") ?? "";
  }

  /** The identifier of the style to use instead of this one. */
  get parent(): string | undefined {
    return this.#text("cpx_style_parent");
  }

  /**
   * The language that the style is meant for. If a style only names its parent,
   * pass this language to the document.
   */
  get defaultLocale(): string | undefined {
    return this.#text("cpx_style_default_locale");
  }

  /** Whether citations belong into footnotes or endnotes. */
  get usesNotes(): boolean {
    return this.handle.library.call("cpx_style_uses_notes", this.handle.address) !== 0;
  }

  get hasBibliography(): boolean {
    return this.handle.library.call("cpx_style_has_bibliography", this.handle.address) !== 0;
  }

  /**
   * Whether all lines of a bibliography entry but the first are indented. The
   * application lays out the entries, so it has to do this, and also what the
   * next three properties tell.
   */
  get hangingIndent(): boolean {
    return this.handle.library.call("cpx_style_hanging_indent", this.handle.address) !== 0;
  }

  /** The space between two entries, as a multiple of the height of a line. */
  get entrySpacing(): number {
    return this.handle.library.call("cpx_style_entry_spacing", this.handle.address);
  }

  /** The distance of the lines, as a multiple of the height of a line. */
  get lineSpacing(): number {
    return this.handle.library.call("cpx_style_line_spacing", this.handle.address);
  }

  /**
   * Where the first field of an entry stands, such as its number. With `"flush"`,
   * it starts at the margin of the text, and the rest is aligned next to it. With
   * `"margin"`, it stands in the margin.
   */
  get secondFieldAlign(): "flush" | "margin" | undefined {
    const { library: lib, address } = this.handle;
    const choices = [undefined, "flush", "margin"] as const;
    return choices[lib.call("cpx_style_second_field_align", address)];
  }

  /** Problems that do not keep the style from working. */
  get warnings(): string[] {
    const { library: lib, address } = this.handle;
    return lib.take(lib.make("cpx_style_warnings", address));
  }

  /**
   * The languages of the locale files that a document needs, the most important
   * one first. If a file is missing, its terms come from the next one. The codes
   * are safe to use in file names. The language of the document is that of the
   * style unless it is given.
   */
  locales(lang?: string): string[] {
    const { library: lib, address } = this.handle;
    return lib.take(lib.with(() => lib.make("cpx_style_locales", address, ...lib.pass(lang))));
  }

  /**
   * CSL-M: names of modules that could hold rules for these references. Load
   * those that exist, add them with `withModules`, and ask again, because a
   * module can refer to another one.
   */
  modules(references: References, lang?: string): string[] {
    const { library: lib, address } = this.handle;
    const json = jsonOf(references);
    const list = lib.with(() => lib.make("cpx_references_parse", ...lib.pass(json), 0));
    try {
      return lib.take(
        lib.with(() => lib.make("cpx_style_modules", address, ...lib.pass(lang), list)),
      );
    } finally {
      lib.free("cpx_references_free", list);
    }
  }

  /** CSL-M: returns a style that also has these modules. */
  withModules(modules: Readonly<Record<string, Data>>, limits?: Limits): Style {
    const { library: lib, address } = this.handle;
    const style = new Style(lib, lib.call("cpx_style_copy", address));
    withLimits(lib, limits, (raw) => {
      for (const [name, xml] of Object.entries(modules)) {
        lib.with(() => {
          const texts = [...lib.pass(name), ...lib.pass(xml)];
          lib.run("cpx_style_add_module", style.handle.address, ...texts, raw);
        });
      }
    });
    return style;
  }
}
