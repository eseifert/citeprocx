// A short test for Deno and Bun: `deno run --allow-read test/runtime.mjs`

import { readFileSync } from "node:fs";

import { Document, Locale, Style } from "../dist/node.js";

const file = (name) => readFileSync(new URL(`../../cases/files/${name}`, import.meta.url));
const style = Style.parse(file("author-date.csl"));
const document = new Document(style, { locales: [Locale.parse(file("locales-en-US.xml"))] });
document.addReferences(file("references.json"));
document.push("mueller");
const { citations } = document.update();
document.dispose();
if (citations[0].text !== "(Müller et al. 2019)") throw new Error(citations[0].text);
console.log("It works.");
