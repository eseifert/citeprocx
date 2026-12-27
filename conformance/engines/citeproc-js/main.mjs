// Adapter that runs citeproc-js as a black box: public API only.
// citeproc-js is CPAL/AGPL licensed. It is downloaded for testing and never
// copied into this repository. Protocol: see conformance/adapter/src/lib.rs.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { serve } from "./serve.mjs";

const [enginePath, locales, modules] = Deno.args;
// Its fork citeproc-ts has the same interface, but comes as a module.
const CSL = enginePath.endsWith(".mjs")
  ? (await import(enginePath)).CSL
  : createRequire(import.meta.url)(enginePath);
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

// CSL-M: `us:c9` with the variant `x` is in the file `juris-us+c9-x.csl`.
function retrieveStyleModule(jurisdiction, variant) {
  const name = jurisdiction.replaceAll(":", "+") + (variant ? `-${variant}` : "");
  if (!/^[A-Za-z0-9.+-]+$/.test(name)) return false;
  try {
    return readFileSync(`${modules}/juris-${name}.csl`, "utf8");
  } catch {
    return false;
  }
}

// CSL-M: finds an abbreviation in the list for a jurisdiction, for the larger
// ones that contain it, or in the general one. citeproc-js expects the entry
// in its own lists and the name of the list that has it.
function abbreviations(lists) {
  return (_style, known, jurisdiction, category, key) => {
    const chain = [];
    for (let rest = jurisdiction; rest && rest !== "default"; rest = rest.replace(/:?[^:]*$/, "")) {
      chain.push(rest);
    }
    const found = [...chain, "default"].find((name) => lists[name]?.[category]?.[key]) ?? "default";
    known[found] ??= new CSL.AbbreviationSegments();
    known[found][category] ??= {};
    const text = lists[found]?.[category]?.[key];
    if (text) known[found][category][key] = text;
    return found;
  };
}

// The ids of the entries. citeproc-js also lists those of references without
// any text, for which it returns no entry.
function entryIds(engine, [params, entries]) {
  const ids = params.entry_ids.map((ids) => ids.join(" "));
  if (ids.length === entries.length) return ids;
  const hasEntry = (value) =>
    engine.makeBibliography({ include: [{ field: "id", value }] })?.[1].length > 0;
  return ids.filter(hasEntry);
}

function render(job) {
  const items = new Map(job.items.map((i) => [String(i.id), i]));
  const sys = { retrieveLocale, retrieveItem: (id) => items.get(String(id)), ...job.options };
  if (modules && job.modules) sys.retrieveStyleModule = retrieveStyleModule;
  if (job.abbreviations) sys.getAbbreviation = abbreviations(job.abbreviations);
  const engine = new CSL.Engine(sys, job.style, job.lang, Boolean(job.lang));
  Object.assign(engine.opt.development_extensions, job.options);
  if (job.languages) engine.setLangPrefsForCites(job.languages);
  if (job.affixes) engine.setLangPrefsForCiteAffixes(job.affixes);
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
    if (bib && job.entry_ids) out.entry_ids = entryIds(engine, bib);
  }
  return out;
}

await serve(render);
