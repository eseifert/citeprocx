// After a failure within the module, nobody knows the state of its memory.

import assert from "node:assert/strict";
import { test } from "node:test";

import { Document, Locale, Style } from "citeprocx";
import { library } from "../dist/library.js";
import { file } from "./files.ts";

const load = () => ({
  style: Style.parse(file("author-date.csl")),
  locales: [Locale.parse(file("locales-en-US.xml"))],
});

test("objects from before a failure are refused, and new ones work", () => {
  const { style, locales } = load();
  const document = new Document(style, { locales });
  // An address outside of the memory stands for a bug.
  assert.throws(() => library().call("cpx_texts_count", 0xffff_fff0), { code: "internal" });
  assert.throws(() => document.update(), { code: "internal" });
  assert.throws(() => style.title, { code: "internal" });
  document.dispose();

  const next = load();
  assert.throws(() => new Document(style, next), { code: "internal" });
  assert.throws(() => new Document(next.style, { locales }), { code: "internal" });
  const other = new Document(next.style, next);
  assert.deepEqual(other.update().citations, []);
});
