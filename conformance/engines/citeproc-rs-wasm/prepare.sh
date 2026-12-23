#!/bin/sh
# Downloads the npm package into the directory $1. Needs curl.
set -eu
curl -sSf -o "$1/package.tgz" https://registry.npmjs.org/@citeproc-rs/wasm/-/wasm-0.2.0.tgz
echo "1e35a8876e5cf05ed836f3c0bf8abbea05b1141f7053937642ba8dd424712470  $1/package.tgz" | sha256sum --quiet --check
tar -xzf "$1/package.tgz" -C "$1"
