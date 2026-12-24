// Cites two references: node cite.ts apa.csl locales-en-US.xml

import { readFileSync } from "node:fs";

import { Document, Locale, type Reference, Style } from "citeprocx";

const references: Reference[] = [
  {
    id: "letters",
    type: "book",
    title: "Letters",
    author: [{ family: "Beethoven", given: "Ludwig", "dropping-particle": "van" }],
    issued: { "date-parts": [[1810]] },
  },
  {
    id: "citations",
    type: "article-journal",
    title: "On citations",
    "container-title": "Journal of Examples",
    page: "1-9",
    issued: { raw: "2020-05-17" },
  },
];

const [stylePath = "apa.csl", ...localePaths] = process.argv.slice(2);
const style = Style.parse(readFileSync(stylePath));
const locales = localePaths.map((path) => Locale.parse(readFileSync(path)));

using document = new Document(style, { locales, format: "markdown" });
document.addReferences(references);
document.push({ id: "letters", locator: "12", prefix: "see " });
document.push("citations");
// A program that edits a document only has to replace these texts.
for (const { index, text } of document.update().citations) console.log(index, text);
for (const { text } of document.bibliography()) console.log(text);
