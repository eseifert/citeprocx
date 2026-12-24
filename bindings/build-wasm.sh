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
for package in js/dist go; do
  if [ -d "bindings/${package%/*}" ]; then
    mkdir -p "bindings/$package"
    cp "$module" "bindings/$package/citeprocx.wasm"
  fi
done
sha256sum "$module"
