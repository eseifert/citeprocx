#!/bin/bash
# Builds the archive with the C library for the platform on which it runs:
#   build-c-library.sh DIRECTORY
# It needs Rust, cargo-c and Python. The archive can be unpacked anywhere.
set -euo pipefail
dist=$1
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
# Git Bash on Windows would turn `--prefix /` into its own directory.
export MSYS_NO_PATHCONV=1

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
target=$(rustc --print host-tuple)
name=citeprocx-c-$version-$target
rm -rf "target/$name"
cargo cinstall -p citeprocx-ffi --locked --profile release-capi --prefix / \
  --libdir lib --destdir "target/$name"

# The pkg-config file finds the prefix from its own place.
pc=target/$name/lib/pkgconfig/citeprocx.pc
sed 's|^prefix=.*|prefix=${pcfiledir}/../..|' "$pc" > "$pc.new"
mv "$pc.new" "$pc"

case $target in
  *-linux-gnu)
    # The README promises that this version is enough.
    needed=$(objdump -T "target/$name/lib/libciteprocx.so" |
      grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1)
    if [ "$(printf '%s\nGLIBC_2.34\n' "$needed" | sort -V | tail -n 1)" != GLIBC_2.34 ]; then
      echo "the library needs $needed" >&2
      exit 1
    fi
    ;;
  *-apple-darwin)
    # Programs find the library through their rpath, not in /lib.
    library=$(find "target/$name/lib" -name '*.dylib' -type f)
    install=$(basename "$(otool -D "$library" | tail -n 1)")
    install_name_tool -id "@rpath/$install" "$library"
    codesign --force --sign - "$library"
    ;;
esac

cp LICENSE-MIT LICENSE-APACHE CHANGELOG.md "target/$name/"
sed "s|](../../|](https://github.com/eseifert/citeprocx/blob/v$version/|g" \
  crates/ffi/README.md > "target/$name/README.md"
# The library contains code of these crates and of the Rust standard library.
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" \
  "target/$name/LICENSES-RUST.html"
cargo metadata --locked --format-version 1 --filter-platform "$target" |
  python3 -I .github/licences.py citeprocx-ffi > "target/$name/LICENSES-CRATES.txt"

mkdir -p "$dist"
case $target in
  *-windows-*) (cd target && 7z a "$name.zip" "$name" > /dev/null) && mv "target/$name.zip" "$dist/" ;;
  *) tar -czf "$dist/$name.tar.gz" -C target "$name" ;;
esac
echo "$name"
