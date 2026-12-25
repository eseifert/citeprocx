// The styles of the Citation Style Language (CSL). The files come from
// https://github.com/citation-style-language/styles and are licensed under
// CC BY-SA 3.0.

import { readFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { inflateSync } from "node:zlib";

const file = (name) => new URL(`./data/${name}`, import.meta.url);

const [header, ...lines] = inflateSync(readFileSync(file("index.bin"))).toString().split("\n");
// The other columns of the styles, or the new name.
const rows = new Map(
  lines.map((line) => {
    const end = line.indexOf("\t");
    return [line.slice(0, end), line.slice(end + 1)];
  }),
);
let dictionary;

async function part(offset, length) {
  const styles = await open(file("styles.bin"));
  try {
    return (await styles.read(Buffer.alloc(length), 0, length, offset)).buffer;
  } finally {
    await styles.close();
  }
}

function row(name) {
  let current = name;
  let columns = rows.get(name)?.split("\t");
  if (columns?.length === 1) {
    [current] = columns;
    columns = rows.get(current)?.split("\t");
  }
  if (!columns) throw new RangeError(`there is no style ${name}`);
  const [title, lang, citationFormat, fields, place] = columns;
  return { name: current, title, lang, citationFormat, fields, place };
}

export const available = [...rows].filter(([, row]) => row.includes("\t")).map(([name]) => name);

export function find(name) {
  const { name: current, title, lang, citationFormat, fields, place } = row(name);
  return {
    name: current,
    title,
    lang: lang || undefined,
    parent: place.includes(" ") ? undefined : place,
    citationFormat,
    fields: fields ? fields.split(" ") : [],
  };
}

export async function read(name) {
  let { place } = row(name);
  if (!place.includes(" ")) ({ place } = row(place));
  dictionary ??= inflateSync(await part(0, Number(header.split("\t")[1])));
  const data = await part(...place.split(" ").map(Number));
  return inflateSync(data, { dictionary }).toString();
}
