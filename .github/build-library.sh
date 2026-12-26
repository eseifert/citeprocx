#!/bin/bash
# Builds the library for the packages of all languages, on the platform on which it
# runs: build-library.sh DIRECTORY
# It writes DIRECTORY/PLATFORM with the shared library, the static one, the header
# and the licences, where PLATFORM is a name such as linux-x86_64-musl.
#
# For Linux, run it in the images of the Python Packaging Authority, whose C library
# is the oldest one that is supported. They have no Rust, so this installs it.
set -euo pipefail
dist=$1
cd "$(dirname "$0")/.."

install_rust() {
  local machine libc version=1.29.4 sum
  machine=$(uname -m)
  if [ -e "/lib/ld-musl-$machine.so.1" ]; then libc=musl; else libc=gnu; fi
  case $machine-$libc in
    x86_64-gnu) sum=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13 ;;
    aarch64-gnu) sum=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125 ;;
    x86_64-musl) sum=a397e77f0ad7c5238e11a33ac1b3dfe93afe226fe58eea5193b137046c9e1fce ;;
    aarch64-musl) sum=d1a89ace81f633bc00a712e34a95fb4131609ac7f1f1719657742709b18116c7 ;;
  esac
  curl --proto '=https' --tlsv1.2 -sSfo /tmp/rustup-init \
    "https://static.rust-lang.org/rustup/archive/$version/$machine-unknown-linux-$libc/rustup-init"
  echo "$sum  /tmp/rustup-init" | sha256sum -c - > /dev/null
  chmod +x /tmp/rustup-init
  /tmp/rustup-init -y --quiet --profile minimal --default-toolchain stable > /dev/null
  export PATH=$HOME/.cargo/bin:$PATH
}
command -v cargo > /dev/null || install_rust

target=$(rustc --print host-tuple)
flags=()
case $target in
  # A shared library must use the C library of the program.
  *-linux-musl) name=-musl flags=(-C target-feature=-crt-static) ;;
  # A fresh Windows has no vcruntime140.dll, and neither has Ruby for Windows.
  *-windows-msvc) flags=(-C target-feature=+crt-static) ;;
esac
case $target in
  *-linux-*) name=linux-${target%%-*}${name:-} shared=libciteprocx_ffi.so to=libciteprocx.so ;;
  *-darwin) name=macos-${target%%-*} shared=libciteprocx_ffi.dylib to=libciteprocx.dylib ;;
  *-windows-*) name=windows-${target%%-*} shared=citeprocx_ffi.dll to=citeprocx.dll ;;
esac
case $target in
  *-linux-*)
    # Small images such as Alpine have no libgcc_s, which the Rust standard library
    # asks for. The linker takes this file for it and uses the static one instead.
    static=$(mktemp -d)
    # On ARM, that one needs functions for atomics from libgcc.
    echo 'GROUP(-lgcc_eh -lgcc)' > "$static/libgcc_s.so"
    flags+=(-L "native=$static")
    ;;
esac
# No paths of this computer in the messages of panics.
flags+=("--remap-path-prefix=$(rustc --print sysroot)=/rust"
  "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" "--remap-path-prefix=$PWD=/citeprocx")
RUSTFLAGS="${flags[*]}" cargo rustc --package citeprocx-ffi --locked --profile release-package \
  --crate-type cdylib,staticlib

mkdir -p "$dist/$name"
cp crates/ffi/include/citeprocx.h "$dist/$name/"
built=${CARGO_TARGET_DIR:-target}/release-package
cp "$built/$shared" "$dist/$name/$to"
case $target in
  *-windows-*) cp "$built/citeprocx_ffi.lib" "$dist/$name/citeprocx_static.lib" ;;
  *) cp "$built/libciteprocx_ffi.a" "$dist/$name/libciteprocx.a" ;;
esac
if [[ $target = *-linux-* ]] && objdump -p "$dist/$name/$to" | grep 'NEEDED.*libgcc'; then
  exit 1
fi
case $target in
  *-windows-msvc)
    # The computer that builds has the file, so tests would not notice.
    if grep -aqi vcruntime "$dist/$name/$to"; then
      echo "the library needs the Visual C++ runtime" >&2
      exit 1
    fi
    ;;
  *-linux-gnu)
    # The READMEs promise that this version is enough.
    needed=$(objdump -T "$dist/$name/$to" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1)
    if [ "$(printf '%s\nGLIBC_2.28\n' "$needed" | sort -V | tail -n 1)" != GLIBC_2.28 ]; then
      echo "the library needs $needed" >&2
      exit 1
    fi
    ;;
  *-darwin)
    install_name_tool -id "@rpath/$to" "$dist/$name/$to"
    codesign --force --sign - "$dist/$name/$to"
    ;;
esac
python=$(command -v python3 || command -v python || echo /opt/python/cp313-cp313/bin/python)
cargo metadata --locked --format-version 1 --filter-platform "$target" |
  "$python" -I .github/licences.py citeprocx-ffi \
    "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" \
    > "$dist/$name/LICENSES-THIRD-PARTY.txt"
ls -l "$dist/$name"
