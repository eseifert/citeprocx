// For Node, Deno and Bun, where the import loads the WebAssembly module.

import { readFileSync } from "node:fs";

import type { Source } from "./index.js";
import { setModule } from "./library.js";

export * from "./api.js";
export type { Source };

setModule(new WebAssembly.Module(readFileSync(new URL("./citeprocx.wasm", import.meta.url))));

/** Does nothing here. Programs for browsers have to call it. */
export async function init(_source?: Source): Promise<void> {}
