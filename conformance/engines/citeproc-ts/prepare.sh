#!/bin/sh
# Downloads the npm package into the directory $1. Needs curl.
set -eu
curl -sSf -o "$1/package.tgz" https://registry.npmjs.org/citeproc-ts/-/citeproc-ts-0.2.5.tgz
echo "a4c3787ccadc15fe6956bf7a83c2d9916a47c56c03e89cc460a3880ecdf733f4  $1/package.tgz" | sha256sum --quiet --check
tar -xzf "$1/package.tgz" -C "$1"
