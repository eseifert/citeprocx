// Adapter that runs citeproc-js as a black box: public API only.
// citeproc-js is CPAL/AGPL licensed. It is downloaded for testing and never
// copied into this repository. Protocol: see conformance/adapter/src/lib.rs.
import { createRequire } from "node:module";
import { readFileSync, writeSync } from "node:fs";

const [enginePath, locales] = Deno.args;
const CSL = createRequire(import.meta.url)(enginePath);
console.log = console.warn = () => {};

const localeCache = new Map();
function retrieveLocale(lang) {
  if (!localeCache.has(lang)) {
    let xml = false;
    if (/^[A-Za-z-]+$/.test(lang)) {
      try {
        xml = readFileSync(`${locales}/locales-${lang}.xml`, "utf8");
      } catch { /* citeproc-js then falls back by itself */ }
    }
    localeCache.set(lang, xml);
  }
  return localeCache.get(lang);
}

function render(job) {
  const items = new Map(job.items.map((i) => [String(i.id), i]));
  const engine = new CSL.Engine({ retrieveLocale, retrieveItem: (id) => items.get(String(id)) }, job.style);
  const ids = [...items.keys()];
  const out = { citations: [], updated: null, bibliography: null, append_us: [] };
  let wantBibliography = job.bibliography;

  if (job.work === "clusters") {
    engine.updateItems(ids);
    out.citations = job.citations.map((c) => engine.makeCitationCluster(c));
  } else if (job.work === "steps") {
    const texts = new Map();
    let order = [], last = [];
    for (const [citation, before, after] of job.citations) {
      last = engine.processCitationCluster(citation, before, after)[1];
      for (const [, text, id] of last) texts.set(id, text);
      order = [...before.map((p) => p[0]), citation.citationID, ...after.map((p) => p[0])];
    }
    const changed = new Set(last.map((u) => u[2]));
    out.citations = order.map((id) => texts.get(id) ?? "");
    out.updated = order.map((id) => changed.has(id));
  } else if (job.work === "document") {
    out.citations = engine.rebuildProcessorState(job.citations).map((c) => c[2]);
    wantBibliography = true;
  } else {
    const before = [], texts = new Map();
    for (const citation of job.citations) {
      const start = performance.now();
      const [, updates] = engine.processCitationCluster(citation, before.slice(), []);
      out.append_us.push((performance.now() - start) * 1000);
      for (const [, text, id] of updates) texts.set(id, text);
      before.push([citation.citationID, citation.properties.noteIndex]);
    }
    out.citations = job.citations.map((c) => texts.get(c.citationID) ?? "");
    wantBibliography = true;
  }
  if (wantBibliography) {
    const bib = engine.makeBibliography();
    out.bibliography = bib ? bib[0].bibstart + bib[1].join("") + bib[0].bibend : null;
  }
  return out;
}

const encoder = new TextEncoder();
function answer(value) {
  const bytes = encoder.encode(JSON.stringify(value) + "\n");
  for (let at = 0; at < bytes.length;) at += writeSync(1, bytes, at);
}

let pending = "";
for await (const chunk of Deno.stdin.readable.pipeThrough(new TextDecoderStream())) {
  pending += chunk;
  const lines = pending.split("\n");
  pending = lines.pop();
  for (const line of lines) {
    try {
      const job = JSON.parse(line);
      const start = performance.now();
      const out = render(job);
      out.elapsed_us = (performance.now() - start) * 1000;
      out.peak_kb = Math.round(Deno.memoryUsage().rss / 1024);
      answer(out);
    } catch (e) {
      answer({ error: String(e?.message ?? e) });
    }
  }
}
