// For browsers and everything else that loads files over the network.

import { hasModule, setModule } from "./library.js";

export * from "./api.js";

/** Where the WebAssembly module comes from. */
export type Source = WebAssembly.Module | Response | URL | string | BufferSource;

let loading: Promise<void> | undefined;

async function load(source: Source): Promise<void> {
  if (source instanceof WebAssembly.Module) {
    setModule(source);
  } else if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    setModule(await WebAssembly.compile(source));
  } else {
    const response = source instanceof Response ? source : await fetch(source);
    if (!response.ok) throw new Error(`${response.url}: ${response.status}`);
    const isWasm = response.headers.get("content-type")?.startsWith("application/wasm");
    // A server that does not know the type only costs a little time.
    setModule(
      isWasm
        ? await WebAssembly.compileStreaming(response)
        : await WebAssembly.compile(await response.arrayBuffer()),
    );
  }
}

/**
 * Loads the WebAssembly module, which has to be done once before anything else.
 * By default it is the file `citeprocx.wasm` next to this one.
 */
export async function init(source?: Source): Promise<void> {
  if (hasModule()) return;
  loading ??= load(source ?? new URL("./citeprocx.wasm", import.meta.url));
  try {
    await loading;
  } finally {
    loading = undefined;
  }
}
