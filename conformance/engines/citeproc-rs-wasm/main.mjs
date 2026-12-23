// Adapter for citeproc-rs in WebAssembly, by its public API only. The package
// is MPL-2.0 licensed. It is downloaded for testing and never copied into this
// repository. Protocol: see conformance/adapter/src/lib.rs. It only renders
// whole documents, for the speed comparison.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { serve } from "../citeproc-js/serve.mjs";

const [enginePath, locales] = Deno.args;
const { Driver } = createRequire(import.meta.url)(enginePath);
const fetcher = { fetchLocale: (lang) => readFileSync(`${locales}/locales-${lang}.xml`, "utf8") };

async function render(job) {
  if (job.work !== "document") throw new Error(`unsupported: ${job.work}`);
  const driver = new Driver({ style: job.style, format: "html", fetcher });
  await driver.fetchLocales();
  driver.insertReferences(job.items);
  const id = (citation) => citation.citationID;
  driver.initClusters(job.citations.map((c) => ({ id: id(c), cites: c.citationItems })));
  driver.setClusterOrder(job.citations.map((c) => ({ id: id(c), note: c.properties.noteIndex })));
  const { allClusters, bibEntries } = driver.fullRender();
  driver.free();
  return {
    citations: job.citations.map((c) => allClusters[id(c)]),
    bibliography: bibEntries.map((entry) => entry.value).join("\n"),
  };
}

await serve(render);
