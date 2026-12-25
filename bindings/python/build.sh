#!/bin/sh
# Builds a wheel for each library that .github/build-library.sh has made, the source
# package, and the wheel with the locales: build.sh LIBRARIES OUTPUT. It needs uv.
set -eu
libraries=$(cd "$1" && pwd)
mkdir -p "$2"
output=$(cd "$2" && pwd)
cd "$(dirname "$0")"
for directory in "$libraries"/*/; do
  platform=$(basename "$directory")
  machine=${platform#*-}
  # The tags say what .github/build-library.sh and the Rust toolchain guarantee.
  case $platform in
    linux-*-musl) tag=musllinux_1_2_${machine%-musl} ;;
    linux-*) tag=manylinux_2_28_$machine ;;
    macos-aarch64) tag=macosx_11_0_arm64 ;;
    macos-x86_64) tag=macosx_10_12_x86_64 ;;
    windows-x86_64) tag=win_amd64 ;;
    *) echo "unknown platform $platform" >&2 && exit 1 ;;
  esac
  for library in libciteprocx.so libciteprocx.dylib citeprocx.dll; do
    if [ -e "$directory$library" ]; then found=$directory$library; fi
  done
  cp "$directory"LICENSES-* .
  CITEPROCX_LIBRARY=$found CITEPROCX_PLATFORM=$tag uv build -q --wheel --out-dir "$output" .
done
uv build -q --sdist --out-dir "$output" .
uv build -q --wheel --out-dir "$output" ../locales/python
