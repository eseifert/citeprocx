// The entry point for browsers, which loads the module itself.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { test } from "node:test";

import { init, Style } from "../dist/index.js";
import { file } from "./files.ts";

const wasm = readFileSync(new URL("../dist/citeprocx.wasm", import.meta.url));

test("loading", async () => {
  const parse = () => Style.parse(file("notes.csl")).title;
  assert.throws(parse, /await init\(\)/);
  const server = createServer((request, response) => {
    const isKnown = request.url === "/citeprocx.wasm";
    response.writeHead(isKnown ? 200 : 404, { "content-type": "application/wasm" });
    response.end(isKnown ? wasm : undefined);
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  try {
    const { port } = server.address() as AddressInfo;
    await assert.rejects(init(`http://127.0.0.1:${port}/missing`), /404/);
    // It can be tried again after a failure, and from two places at once.
    const url = new URL(`http://127.0.0.1:${port}/citeprocx.wasm`);
    await Promise.all([init(url), init(url)]);
  } finally {
    server.close();
  }
  assert.equal(parse(), "Notes");
  await init();
});
