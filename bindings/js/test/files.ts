import { readFileSync } from "node:fs";

const cases = new URL("../../cases/", import.meta.url);

/** Reads a file for the cases. */
export const file = (name: string): Buffer => readFileSync(new URL(`files/${name}`, cases));
export const json = (name: string) => JSON.parse(readFileSync(new URL(name, cases), "utf8"));
