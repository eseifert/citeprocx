// Tests the installed packages: copy this file to where citeprocx, citeprocx-locales
// and citeprocx-styles are in node_modules, and run it with `node --test`.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";

import { Style } from "citeprocx";
import { available, find, read } from "citeprocx-styles";

test("finding a style", async () => {
  assert.deepEqual(find("nature-genetics"), {
    name: "nature-genetics",
    title: "Nature Genetics",
    lang: "en-GB",
    parent: "nature",
    citationFormat: "numeric",
    fields: ["biology", "medicine"],
  });
  // The name before the 18th edition.
  const chicago = find("chicago-note-bibliography");
  assert.ok(available.includes(chicago.name));
  assert.equal(chicago.parent, undefined);
  for (const unknown of ["", "APA", "../data/index", "constructor", "__proto__"]) {
    assert.throws(() => find(unknown), RangeError);
    await assert.rejects(read(unknown), RangeError);
  }
});

test("all styles can be used", async () => {
  assert.ok(available.length > 10_000);
  for (const name of available) {
    const { title, parent, citationFormat } = find(name);
    assert.match(citationFormat, /^(author|author-date|label|note|numeric)$/);
    if (parent) {
      assert.equal(find(parent).parent, undefined);
    } else {
      const style = Style.parse(await read(name));
      assert.deepEqual([style.title, style.parent], [title, undefined]);
    }
  }
  assert.equal(await read("nature-genetics"), await read("nature"));
});

test("the quick start of the README", () => {
  const readme = new URL("README.md", import.meta.resolve("citeprocx-styles"));
  const [, code] = /```ts\n(.*?)```/s.exec(readFileSync(readme, "utf8"));
  // Without the types, this is JavaScript.
  writeFileSync("start.mjs", code.replace("] as const;", "];"));
  assert.match(execFileSync("node", ["start.mjs"], { encoding: "utf8" }), /Doe/);
});
