// Adapter for citeproc-rs in WebAssembly, by its public API only. The package
// is MPL-2.0 licensed. It is downloaded for testing and never copied into this
// repository. Protocol: see conformance/adapter/src/lib.rs. It renders whole
// documents and single citations, but no edits.
import { createRequire } from "node:module";
import { existsSync, readFileSync } from "node:fs";
import { serve } from "../citeproc-js/serve.mjs";

const [enginePath, locales] = Deno.args;
const { Driver } = createRequire(import.meta.url)(enginePath);
const fetcher = {
  async fetchLocale(lang) {
    const path = `${locales}/locales-${lang}.xml`;
    // Without a file, the engine falls back to another language.
    return existsSync(path) ? readFileSync(path, "utf8") : undefined;
  },
};

function cite(item) {
  const { id, prefix, suffix, locator, label } = item;
  const mode = item["suppress-author"] ? "SuppressAuthor" : item["author-only"] ? "AuthorOnly" : undefined;
  return { id, prefix, suffix, mode, ...(locator ? { locator, label: label || "page" } : {}) };
}

/** The bibliography with the markup of the test suite. */
function shown(entries) {
  const list = entries.map((entry) => `  <div class="csl-entry">${entry.value}</div>\n`);
  return `<div class="csl-bib-body">\n${list.join("")}</div>`;
}

async function render(job) {
  if (!["document", "clusters"].includes(job.work)) throw new Error(`unsupported: ${job.work}`);
  // The test suite leaves these empty, which this engine does not accept.
  const style = job.style
    .replace(/<id\s*\/>|<id>\s*<\/id>/, "<id>http://example.com/style</id>")
    .replace(/<title\s*\/>|<title>\s*<\/title>/, "<title>Test</title>");
  const formatOptions = { linkAnchors: false };
  const driver = new Driver({ style, format: "html", formatOptions, fetcher });
  await driver.fetchLocales();
  driver.insertReferences(job.items);
  if (job.work === "clusters") {
    driver.includeUncited("All");
    // Each one is shown as if it were the only citation.
    const text = (cluster) => {
      driver.initClusters([{ id: "only", cites: cluster.map(cite) }]);
      driver.setClusterOrder([{ id: "only" }]);
      return driver.builtCluster("only");
    };
    const citations = job.citations.map(text);
    const answer = { citations, bibliography: job.bibliography ? shown(driver.makeBibliography()) : null };
    driver.free();
    return answer;
  }
  const id = (citation) => citation.citationID;
  driver.initClusters(job.citations.map((c) => ({ id: id(c), cites: c.citationItems.map(cite) })));
  driver.setClusterOrder(job.citations.map((c) => ({ id: id(c), note: c.properties.noteIndex })));
  const { allClusters, bibEntries } = driver.fullRender();
  driver.free();
  return {
    citations: job.citations.map((c) => allClusters[id(c)]),
    bibliography: shown(bibEntries),
  };
}

await serve(render);
