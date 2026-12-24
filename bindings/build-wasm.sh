#!/bin/sh
# Builds the WebAssembly module and puts it into the packages that contain it. It
# needs Rust with the target wasm32-unknown-unknown.
set -eu
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
# The same version of Rust makes the same file, wherever the directories are.
RUSTFLAGS="--remap-path-prefix=$(rustc --print sysroot)=/rust \
--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/citeprocx" \
  cargo rustc --package citeprocx-ffi --locked --profile release-wasm \
  --target wasm32-unknown-unknown --crate-type cdylib
module=$target/wasm32-unknown-unknown/release-wasm/citeprocx_ffi.wasm
licences=$target/LICENSES-THIRD-PARTY.txt
cargo metadata --locked --format-version 1 --filter-platform wasm32-unknown-unknown |
  python3 -I .github/licences.py citeprocx-ffi \
    "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" > "$licences"
mkdir -p bindings/js/dist
cp "$module" bindings/js/dist/citeprocx.wasm
cp "$module" bindings/go/citeprocx.wasm
cp "$licences" bindings/js/
cp "$licences" bindings/go/
sha256sum "$module"
