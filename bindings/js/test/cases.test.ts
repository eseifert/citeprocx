// Runs the cases that all packages have in common.

import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";

import * as citeprocx from "citeprocx";
import { file, json } from "./files.ts";

// The cases are JSON of a known form.
type Json = any;

/** `render_steps` becomes `renderSteps`. */
const camel = (name: string) => name.replace(/_(.)/g, (_, letter: string) => letter.toUpperCase());

function styleOf(value: Json, references: Json, limits: citeprocx.Limits): citeprocx.Style {
  const style = citeprocx.Style.parse(file(value.style), limits);
  const known = Object.entries<string>(value.modules ?? {});
  const names = style.modules(references, value.lang);
  const modules = known.filter(([name]) => names.includes(name));
  return style.withModules(Object.fromEntries(modules.map(([name, xml]) => [name, file(xml)])));
}

const optionsOf = (value: Json) => ({
  locales: value.locales.map((name: string) => citeprocx.Locale.parse(file(name))),
  lang: value.lang,
});

function act(
  document: citeprocx.Document,
  step: Json,
  references: Json,
  limits: citeprocx.Limits,
): unknown {
  switch (step.do) {
    case "add_references":
      return document.addReferences(step.references);
    case "remove_reference":
      return document.removeReference(step.id);
    case "set_uncited":
      return document.setUncited(step.ids);
    case "append":
      return document.push(step.citation);
    case "insert":
      return document.insert(step.index, step.citation);
    case "replace":
      return document.replace(step.index, step.citation);
    case "remove":
      return document.remove(step.index);
    case "move":
      return document.move(step.from, step.to);
    case "set_note":
      return document.setNote(step.index, step.note);
    case "set_style":
      return document.setStyle(styleOf(step, references, limits), optionsOf(step));
    case "render":
      return { text: document.render(step.citation) };
    case "render_each": {
      const each = document.renderEach(step.references);
      return {
        each: each.map((x) =>
          x instanceof citeprocx.CiteprocError ? { error: x.code } : [x.citation, x.text, x.label],
        ),
      };
    }
    case "update": {
      const { citations, entries, order } = document.update();
      const pairs = (list: readonly citeprocx.Change[]) => list.map((c) => [c.index, c.text]);
      return { citations: pairs(citations), entries: pairs(entries), order };
    }
    default:
      throw new Error(`unknown step ${step.do}`);
  }
}

const runs = (text: string) =>
  citeprocx
    .parseRuns(text)
    .map((run) => [
      run.text,
      run.looks.map((look) => look.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`)),
      run.link ?? "",
    ]);

for (const name of readdirSync(new URL("../../cases/", import.meta.url))) {
  if (!name.endsWith(".json")) continue;
  test(name, () => {
    const value = json(name);
    const references = json(`files/${value.references}`);
    const names = Object.entries(value.limits ?? {});
    const limits = Object.fromEntries(names.map(([key, limit]) => [camel(key), limit]));
    const document = new citeprocx.Document(styleOf(value, references, limits), {
      ...optionsOf(value),
      format: value.format,
      links: value.links,
      limits,
    });
    document.addReferences(references);
    if (value.languages) document.setLanguages(value.languages);
    if (value.abbreviations) document.setAbbreviations(value.abbreviations);
    for (const step of value.steps) {
      let answer: unknown;
      try {
        answer = act(document, step, references, limits);
      } catch (error) {
        assert(error instanceof citeprocx.CiteprocError, String(error));
        answer = { error: error.code };
      }
      assert.deepEqual(answer, step.expect);
    }
    const entries = document.bibliography();
    assert.deepEqual([...document], value.citations);
    assert.deepEqual(
      entries.map(({ id, text, label }) => [id, text, label]),
      value.bibliography,
    );
    if (value.runs) {
      const texts = [...document, ...entries.map(({ text }) => text)];
      assert.deepEqual(texts.map(runs), value.runs);
    }
  });
}
