// What is special about this package. The texts are tested by the cases.

import assert from "node:assert/strict";
import { test } from "node:test";

import { CiteprocError, Document, Locale, parseRuns, renderBibliography, Style } from "citeprocx";
import { file, json } from "./files.ts";

const references = json("files/references.json");
const style = Style.parse(file("author-date.csl"));
const locales = [Locale.parse(file("locales-en-US.xml"))];

function start(format: "html" | "plain" = "plain"): Document {
  const document = new Document(style, { locales, format });
  document.addReferences(references);
  return document;
}

const coded = (code: string) => (error: unknown) =>
  error instanceof CiteprocError && error.code === code;

test("styles", () => {
  assert.equal(style.id, "http://example.org/styles/author-date");
  assert.equal(style.title, "Author and date");
  assert.equal(style.parent, undefined);
  assert.equal(style.defaultLocale, "en-US");
  assert.deepEqual([style.hasBibliography, style.usesNotes], [true, false]);
  const layout = (s: Style) => [s.hangingIndent, s.entrySpacing, s.lineSpacing, s.secondFieldAlign];
  assert.deepEqual(layout(style), [true, 1, 1, undefined]);
  const numeric = file("numeric.csl").toString();
  assert.deepEqual(layout(Style.parse(numeric)), [false, 1, 1, "flush"]);
  const margin = numeric.replace('"flush"', '"margin" entry-spacing="0" line-spacing="2"');
  assert.deepEqual(layout(Style.parse(margin)), [false, 0, 2, "margin"]);
  assert.deepEqual(style.warnings, []);
  assert.deepEqual(style.locales(), ["en-US"]);
  assert.deepEqual(style.locales("de-AT"), ["de-AT", "de-DE", "en-US"]);
  const dependent = Style.parse(file("dependent.csl"));
  assert.equal(dependent.parent, style.id);
  assert.deepEqual(dependent.warnings, []);
  assert.throws(() => dependent.locales(), { name: "TypeError", message: /only names its parent/ });
});

test("links and labels", () => {
  // An entry that has blocks of its own has no left margin.
  const linked = Style.parse(file("numeric.csl").toString().replace(' display="block"', ""));
  const data = ["a", "b"].map((id) => ({
    id,
    type: "book" as const,
    title: id,
    DOI: `10.1/${id}`,
  }));
  const target = "https://doi.org/10.1/b";
  for (const links of [false, true]) {
    const entries = renderBibliography(linked, data, { locales, links });
    assert.deepEqual(
      entries.map(({ label }) => label),
      ["[1]", "[2]"],
    );
    assert.equal(entries[1]!.text.includes(`<a href="${target}">`), links);
    const document = new Document(linked, { locales, links, format: "runs" });
    const item = document.renderEach(data)[1]!;
    assert(!(item instanceof CiteprocError));
    const runs = parseRuns(item.text);
    assert.equal(runs.find(({ text }) => text === "10.1/b")!.link, links ? target : undefined);
  }
});

test("references each for itself", () => {
  const document = start();
  document.push("doe");
  const each = document.renderEach(references);
  // Two works by Doe from 2020 need no letters if they stand alone.
  assert("citation" in each[1]!);
  assert.equal(each[1].citation, "(Doe 2020)");
  const text = "Doe, Jane. 2020. On Citations.";
  assert.deepEqual(each[0], { citation: "(Doe 2020)", text, label: "" });
  assert.deepEqual(document.renderEach([]), []);
  // The edit from above still waits for its update.
  assert.throws(() => document.citations(), /update/);
  document.update();
  document.renderEach(references);
  assert.deepEqual([document.citation(0), document.bibliography().length], ["(Doe 2020)", 1]);
  assert.throws(() => document.renderEach("["), coded("syntax"));
});

test("input as text, bytes and buffers", () => {
  const bytes = new Uint8Array(file("notes.csl"));
  for (const data of [bytes, bytes.buffer, new TextDecoder().decode(bytes)]) {
    assert.equal(Style.parse(data).title, "Notes");
  }
});

test("errors", () => {
  assert.throws(
    () => Style.parse("<style"),
    (error) => coded("syntax")(error) && typeof (error as CiteprocError).offset === "number",
  );
  assert.throws(() => Style.parse(file("notes.csl"), { xmlBytes: 10 }), coded("limit"));
  assert.throws(() => Style.parse("", { xmlBytes: -1 }), RangeError);
  assert.throws(() => Style.parse("<a/>", { xmlBytes: Number.MAX_SAFE_INTEGER }), coded("invalid"));
  // @ts-expect-error This is no format.
  assert.throws(() => new Document(style, { locales, format: "word" }), /html, plain/);
  assert.throws(() => new Document(style, { locales: [] }), /en-US.*citeprocx-locales/);
});

test("edits must be rendered before texts are read", () => {
  const document = start();
  assert.throws(() => document.bibliography(), /update/);
  document.update();
  assert.deepEqual(document.bibliography(), []);
  document.push("doe");
  assert.throws(() => document.citation(0), /update/);
  assert.throws(() => [...document], /update/);
  assert.throws(() => document.render("doe"), /update/);
  const changes = document.update();
  assert.deepEqual(changes.citations, [{ index: 0, text: "(Doe 2020)" }]);
  assert.equal(document.render({ id: "doe", locator: "3" }), "(Doe 2020, p. 3)");
  // An edit that fails changes nothing.
  assert.throws(() => document.push("unknown"), coded("invalid"));
  assert.equal(document.citation(0), "(Doe 2020)");
  document.push({ id: "doe", suffix: "x".repeat(10_000_000) });
  assert.throws(() => document.update(), coded("limit"));
  assert.throws(() => document.citation(0), /update/);
});

test("citations", () => {
  const document = start();
  document.push("doe");
  document.push(["mueller", { id: "tanaka", locator: "3" }]);
  document.insert(0, { cites: new Set(["none"]), note: 1 });
  document.insert(3, { id: "doe-b" });
  assert.equal(document.length, 4);
  document.update();
  assert.deepEqual(document.citations(), [
    "(“A <script>alert(1)</script> page”)",
    "(Doe 2020a)",
    "(Müller et al. 2019; 田中 n.d., p. 3)",
    "(Doe 2020b)",
  ]);
  for (const index of [4, -1, 0.5, Number.NaN]) {
    assert.throws(() => document.citation(index), RangeError);
    assert.throws(() => document.remove(index), RangeError);
    assert.throws(() => document.replace(index, "doe"), RangeError);
  }
  assert.throws(() => document.setNote(0, 2 ** 32), RangeError);
});

test("a document that was disposed of", () => {
  const document = start();
  // This is what `using` calls. Node 22 does not know the keyword yet.
  document[Symbol.dispose]();
  document.dispose();
  assert.throws(() => document.update(), /disposed/);
  assert.throws(() => document.length, /disposed/);
});

test("a bibliography without a document", () => {
  const entries = renderBibliography(style, references, { locales, format: "plain" });
  assert.deepEqual(
    entries.map(({ id }) => id),
    ["doe", "doe-b", "mueller", "tanaka", "none"],
  );
  assert.equal(entries[0]?.text, "Doe, Jane. 2020a. On Citations.");
  const limits = { references: 2 };
  assert.throws(() => renderBibliography(style, references, { locales, limits }), coded("limit"));
});

test("runs", () => {
  assert.deepEqual(parseRuns("a\x1bib\x1bbc\x1b/\x1b/"), [
    { text: "a", looks: [] },
    { text: "b", looks: ["italic"] },
    { text: "c", looks: ["italic", "bold"] },
  ]);
});

test("text that is no Unicode does not break anything", () => {
  const document = start();
  document.addReferences({ id: "\ud800", type: "book", title: "a\udc00b\0" });
  document.setUncited(["\ufffd"]);
  document.update();
  assert.deepEqual(document.bibliography(), [{ id: "\ufffd", text: "“a\ufffdb\0.”", label: "" }]);
});

test("memory is used again", () => {
  const long = "x".repeat(100_000);
  const work = () => {
    for (let i = 0; i < 200; i++) {
      const document = start();
      document.push({ id: "doe", suffix: long });
      document.update();
      assert.throws(() => document.push("unknown"), coded("invalid"));
      document.dispose();
    }
  };
  work();
  const before = process.memoryUsage().arrayBuffers + process.memoryUsage().external;
  work();
  work();
  const after = process.memoryUsage().arrayBuffers + process.memoryUsage().external;
  assert(after - before < 20_000_000, `${after - before} bytes more`);
});
