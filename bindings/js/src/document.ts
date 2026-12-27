// Documents with citations and a bibliography.

import {
  type Change,
  type Changes,
  type Citable,
  checkNote,
  type Entry,
  FORMATS,
  type Format,
  type Languages,
  type Limits,
  type Rendered,
  withCitation,
  withLanguages,
  withLimits,
} from "./data.js";
import { CiteprocError, Handle, type Library } from "./library.js";
import { jsonOf, type Locale, type References, type Style } from "./style.js";

export interface StyleOptions {
  /**
   * The locales that `Style.locales` lists for the same language, in any order.
   * `withLocales` in `citeprocx-locales` loads them.
   */
  readonly locales: Iterable<Locale>;
  /** The language of the document, by default that of the style. */
  readonly lang?: string | undefined;
}

export interface DocumentOptions extends StyleOptions {
  /** The form of all texts, by default `"html"`. */
  readonly format?: Format | undefined;
  /** Whether `URL`, `DOI`, `PMID` and `PMCID` become links, by default not. */
  readonly links?: boolean | undefined;
  readonly limits?: Limits | undefined;
}

/** Checks the locales and returns their addresses. */
function addresses(lib: Library, style: Style, options: StyleOptions): number[] {
  const given = [...options.locales];
  if ([style, ...given].some(({ handle }) => handle.library !== lib)) {
    throw new CiteprocError("the style or a locale was made before a failure", "internal");
  }
  const wanted = style.locales(options.lang);
  if (!given.some(({ lang }) => lang !== undefined && wanted.includes(lang))) {
    throw new CiteprocError(
      `none of the locales ${wanted.join(", ")} was given; load their files, or install ` +
        "citeprocx-locales and use `await withLocales(style)`",
      "invalid",
    );
  }
  return given.map(({ handle }) => handle.address);
}

/**
 * The citations and the bibliography of a document.
 *
 * Edits are cheap and only collected. `update` renders them and tells which
 * texts are new. Reading a text before that is an error.
 *
 * `using` frees a document at the end of the block, and `dispose` at any time.
 */
export class Document implements Disposable, Iterable<string> {
  readonly #handle: Handle;
  #isCurrent = true;
  #isDisposed = false;

  constructor(style: Style, options: DocumentOptions) {
    const { lang, format = "html", limits } = options;
    const which = FORMATS.indexOf(format);
    if (which < 0) throw new TypeError(`the format must be one of ${FORMATS.join(", ")}`);
    const { library: lib, address } = style.handle;
    const locales = addresses(lib, style, options);
    const document = withLimits(lib, limits, (raw) =>
      lib.with(() => {
        const settings = [...lib.pass(lang), ...lib.passNumbers(locales)];
        return lib.make("cpx_document_new", address, ...settings, which, raw);
      }),
    );
    this.#handle = new Handle(this, lib, document, "cpx_document_free");
    if (options.links) lib.run("cpx_document_set_links", document, 1);
  }

  /** Frees the document. It cannot be used any more. */
  dispose(): void {
    if (this.#isDisposed) return;
    this.#isDisposed = true;
    this.#handle.free();
  }

  [Symbol.dispose](): void {
    this.dispose();
  }

  #open(): Handle {
    if (this.#isDisposed) throw new Error("the document was disposed of");
    return this.#handle;
  }

  #current(): Handle {
    if (!this.#isCurrent) {
      throw new Error("the document has edits, call update() to render them");
    }
    return this.#open();
  }

  #edit(name: `cpx_document_${string}`, values: (lib: Library) => number[]): void {
    const { library: lib, address } = this.#open();
    lib.with(() => {
      lib.run(name, address, ...values(lib));
    });
    this.#isCurrent = false;
  }

  #check(index: number, count = this.length): number {
    if (!Number.isInteger(index) || index < 0 || index >= count) {
      throw new RangeError(`there is no citation ${index}`);
    }
    return index;
  }

  /** @internal */
  static renderBibliography(
    style: Style,
    references: References,
    options: DocumentOptions,
  ): Entry[] {
    const document = new Document(style, options);
    const lib = style.handle.library;
    const json = jsonOf(references);
    const list = withLimits(lib, options.limits, (raw) =>
      lib.with(() => lib.make("cpx_references_parse", ...lib.pass(json), raw)),
    );
    try {
      document.#edit("cpx_document_add_references", () => [list]);
      document.setUncited(lib.take(lib.make("cpx_references_ids", list)));
      document.update();
      return document.bibliography();
    } finally {
      lib.free("cpx_references_free", list);
      document.dispose();
    }
  }

  // References and settings

  /** Changes the style and the language, but keeps everything else. */
  setStyle(style: Style, options: StyleOptions): void {
    const locales = addresses(this.#open().library, style, options);
    this.#edit("cpx_document_set_style", (lib) => [
      style.handle.address,
      ...lib.pass(options.lang),
      ...lib.passNumbers(locales),
    ]);
  }

  /**
   * Adds references. One with a known `id` replaces the old one. They only
   * appear in the bibliography if they are cited or listed as uncited.
   */
  addReferences(references: References): void {
    const json = jsonOf(references);
    this.#edit("cpx_document_add_json", (lib) => lib.pass(json));
  }

  /** Removes a reference that is no longer cited. */
  removeReference(id: string): void {
    this.#edit("cpx_document_remove_reference", (lib) => lib.pass(id));
  }

  /** Sets the references that stand in the bibliography without a citation. */
  setUncited(ids: Iterable<string>): void {
    const list = [...ids];
    this.#edit("cpx_document_set_uncited", (lib) => {
      const texts = list.map((id) => lib.pass(id));
      const [starts] = lib.passNumbers(texts.map(([address]) => address));
      return [starts, ...lib.passNumbers(texts.map(([, length]) => length))];
    });
  }

  /**
   * Sets short forms for titles, places, institutions and numbers. There is a
   * list for each jurisdiction and one for all others:
   * `{ default: { "container-title": { "Journal of Biology": "J. Biol." } } }`
   */
  setAbbreviations(lists: Readonly<Record<string, object>> | string): void {
    const json = jsonOf(lists);
    this.#edit("cpx_document_set_abbreviations", (lib) => lib.pass(json));
  }

  /** Sets what is shown of fields that the data has in several languages. */
  setLanguages(languages: Languages): void {
    withLanguages(this.#open().library, languages, (raw) => {
      this.#edit("cpx_document_set_languages", () => [raw]);
    });
  }

  // Citations

  /** The number of citations. */
  get length(): number {
    const { library: lib, address } = this.#open();
    return lib.call("cpx_document_citation_count", address);
  }

  /**
   * Adds a citation at the end. It can be the `id` of a reference, a cite with
   * a locator, a list of both, or a citation with the number of its note.
   */
  push(citation: Citable): void {
    withCitation(this.#open().library, citation, (raw) => {
      this.#edit("cpx_document_push_citation", () => [raw]);
    });
  }

  /** Adds a citation in front of the one with this index. */
  insert(index: number, citation: Citable): void {
    this.#check(index, this.length + 1);
    withCitation(this.#open().library, citation, (raw) => {
      this.#edit("cpx_document_insert_citation", () => [index, raw]);
    });
  }

  /** Puts another citation at the place of the one with this index. */
  replace(index: number, citation: Citable): void {
    this.#check(index);
    withCitation(this.#open().library, citation, (raw) => {
      this.#edit("cpx_document_replace_citation", () => [index, raw]);
    });
  }

  /** Removes a citation. */
  remove(index: number): void {
    this.#check(index);
    this.#edit("cpx_document_remove_citation", () => [index]);
  }

  /** Moves a citation, so that it has the index `to` afterwards. */
  move(from: number, to: number): void {
    this.#check(from);
    this.#check(to);
    this.#edit("cpx_document_move_citation", () => [from, to]);
  }

  /** Changes the number of the note in which a citation stands. */
  setNote(index: number, note: number): void {
    this.#check(index);
    checkNote(note);
    this.#edit("cpx_document_set_note", () => [index, note]);
  }

  // Texts

  /**
   * Renders everything that has changed since the last update. If one citation
   * or entry exceeds a limit, the error names it. The document can be used again
   * after the cause is corrected.
   */
  update(): Changes {
    const { library: lib, address } = this.#open();
    const raw = lib.make("cpx_document_update", address);
    this.#isCurrent = true;
    try {
      return {
        citations: pairs(lib, raw, "cpx_changes_citations", "cpx_changes_citation_texts"),
        entries: pairs(lib, raw, "cpx_changes_entries", "cpx_changes_entry_texts"),
        order: lib.call("cpx_changes_order", raw) !== 0,
      };
    } finally {
      lib.free("cpx_changes_free", raw);
    }
  }

  /** The text of a citation. */
  citation(index: number): string {
    const { library: lib, address } = this.#current();
    return lib.text("cpx_document_citation", address, this.#check(index)) ?? "";
  }

  /** The texts of all citations. */
  citations(): string[] {
    const { library: lib, address } = this.#current();
    return lib.take(lib.make("cpx_document_citations", address));
  }

  /** Goes through the texts of all citations. */
  [Symbol.iterator](): Iterator<string> {
    return this.citations()[Symbol.iterator]();
  }

  /** The entries, or none if the style has no bibliography. */
  bibliography(): Entry[] {
    const { library: lib, address } = this.#current();
    return entries(lib, address);
  }

  /**
   * Renders a citation without adding it, for example for a preview. The
   * references must belong to the bibliography since the last update.
   */
  render(citation: Citable): string {
    const { library: lib, address } = this.#current();
    const list = withCitation(lib, citation, (raw) =>
      lib.make("cpx_document_render_citation", address, raw),
    );
    return lib.take(list)[0]!;
  }

  /**
   * Renders each reference as if it were the only one in a document. This is for
   * lists whose items stand on their own, such as the results of a search. The
   * document does not get the references, and those that it has make no
   * difference.
   *
   * One that exceeds a limit has an error in its place, which is returned and not
   * thrown.
   */
  renderEach(references: References): (Rendered | CiteprocError)[] {
    const { library: lib, address } = this.#open();
    const json = jsonOf(references);
    const [citations, texts, labels, errors] = lib.with(() =>
      lib.lists(4, "cpx_document_render_each_json", address, ...lib.pass(json)),
    );
    return citations!.map((citation, i) =>
      errors![i]
        ? new CiteprocError(errors![i], "limit")
        : { citation, text: texts![i]!, label: labels![i]! },
    );
  }
}

/** Renders a bibliography with all of these references. */
export function renderBibliography(
  style: Style,
  references: References,
  options: DocumentOptions,
): Entry[] {
  return Document.renderBibliography(style, references, options);
}

function pairs(
  lib: Library,
  changes: number,
  positions: `cpx_${string}`,
  texts: `cpx_${string}`,
): Change[] {
  const indices = lib.numbers(positions, changes);
  const all = lib.texts(lib.call(texts, changes));
  return indices.map((index, i) => ({ index, text: all[i]! }));
}

function entries(lib: Library, document: number): Entry[] {
  const [ids, texts] = lib.lists(2, "cpx_document_bibliography", document);
  const labels = lib.take(lib.make("cpx_document_labels", document));
  return ids!.map((id, i) => ({ id, text: texts![i]!, label: labels[i]! }));
}
