// Installs the packages as a program would, and runs the quick start of the
// README with them.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL("..", import.meta.url));

test("the quick start of the README", () => {
  const directory = mkdtempSync(join(tmpdir(), "citeprocx-"));
  const run = (command: string, ...args: string[]) =>
    execFileSync(command, args, {
      cwd: directory,
      encoding: "utf8",
      shell: process.platform === "win32",
    });
  try {
    for (const name of [here, join(here, "../locales/js")]) run("npm", "pack", "--silent", name);
    writeFileSync(join(directory, "package.json"), '{ "type": "module" }');
    const files = readdirSync(directory)
      .filter((name) => name.endsWith(".tgz"))
      .map((name) => `./${name}`);
    assert.equal(files.length, 2);
    run("npm", "install", "--offline", "--ignore-scripts", "--no-audit", ...files);
    copyFileSync(join(here, "../cases/files/author-date.csl"), join(directory, "apa.csl"));
    const block = /```ts\n(import \{ readFile \}.*?)```/s.exec(
      readFileSync(join(here, "README.md"), "utf8"),
    );
    // Without the types, this is JavaScript.
    writeFileSync(join(directory, "start.js"), block![1]!.replace("] as const;", "];"));
    writeFileSync(
      join(directory, "german.js"),
      `import { readFileSync } from "node:fs";
       import { Style } from "citeprocx";
       import { withLocales } from "citeprocx-locales";
       const style = Style.parse(readFileSync("apa.csl"));
       const { lang, links, locales } = await withLocales(style, { lang: "de-DE", links: true });
       console.log(lang, links, locales.map((locale) => locale.lang).join(" "));`,
    );
    assert.equal(run("node", "german.js").trim(), "de-DE true de-DE en-US");
    const entry = "Doe, Jane. 2020. <i>On Citations</i>.";
    assert.deepEqual(run("node", "start.js").trim().split("\n"), [
      entry,
      "0 (Doe 2020, p. 12)",
      entry,
    ]);
  } finally {
    rmSync(directory, { recursive: true });
  }
});
