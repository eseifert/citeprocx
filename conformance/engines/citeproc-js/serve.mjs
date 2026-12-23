// The line protocol for engines that run in Deno. See
// conformance/adapter/src/lib.rs.
import { writeSync } from "node:fs";

const encoder = new TextEncoder();
function answer(value) {
  const bytes = encoder.encode(JSON.stringify(value) + "\n");
  for (let at = 0; at < bytes.length;) at += writeSync(1, bytes, at);
}

/** Answers jobs until standard input ends. */
export async function serve(render) {
  let pending = "";
  for await (const chunk of Deno.stdin.readable.pipeThrough(new TextDecoderStream())) {
    pending += chunk;
    const lines = pending.split("\n");
    pending = lines.pop();
    for (const line of lines) {
      try {
        const job = JSON.parse(line);
        const start = performance.now();
        const out = await render(job);
        out.elapsed_us = (performance.now() - start) * 1000;
        answer(out);
      } catch (e) {
        answer({ error: String(e?.message ?? e) });
      }
    }
  }
}
