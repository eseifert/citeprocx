// The locales of the Citation Style Language (CSL) for citeprocx. The files come
// from https://github.com/citation-style-language/locales and are licensed under
// CC BY-SA 3.0.

import { Locale } from "citeprocx";

import files from "./data/index.js";

export const available = Object.keys(files);

export async function read(lang) {
  if (!Object.hasOwn(files, lang)) throw new RangeError(`there is no locale ${lang}`);
  return (await files[lang]()).default;
}

export async function forStyle(style, lang) {
  const names = style.locales(lang).filter((name) => Object.hasOwn(files, name));
  return Promise.all(names.map(async (name) => Locale.parse(await read(name))));
}

export async function withLocales(style, options = {}) {
  return { ...options, locales: await forStyle(style, options.lang) };
}
