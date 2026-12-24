// Runs a test program that was compiled for wasm32-wasip1:
// CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $PWD/.github/wasi.mjs"

import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";

const args = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args, env: process.env, returnOnExit: true });
const module = await WebAssembly.compile(await readFile(args[0]));
const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
process.exitCode = wasi.start(instance);
