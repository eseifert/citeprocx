#!/bin/sh
# Builds the example with sanitizers against an installed library and runs it:
#   cargo cinstall -p citeprocx-ffi --prefix "$PWD/target/prefix" --libdir lib
#   crates/ffi/tests/run.sh "$PWD/target/prefix"
# The files of `conformance fetch` serve as input.
set -eu
prefix=$1
root=$(cd "$(dirname "$0")/../../.." && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cat > "$out/references.json" <<'JSON'
[{"id": "a", "type": "book", "title": "A book", "author": [{"family": "Doe", "given": "Jane"}], "issued": {"date-parts": [[2020]]}}]
JSON
style=$root/target/upstream/styles/apa.csl
locale=$root/target/upstream/locales/locales-en-US.xml

export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
flags="-Wall -Wextra -Wpedantic -Werror -g -fsanitize=address,undefined -fno-sanitize-recover=all"
libs="$(pkg-config --cflags --libs citeprocx) -Wl,-rpath,$prefix/lib"
# shellcheck disable=SC2086 # The variables hold several arguments.
${CC:-cc} -std=c99 $flags "$root/examples/c/cite.c" $libs -o "$out/cite_c"

expect() {
  if [ "$1" != "$2" ]; then
    printf 'expected:\n%s\nfound:\n%s\n' "$2" "$1" >&2
    exit 1
  fi
}
c="(Doe, 2020)
Doe, J. (2020). A book."
expect "$("$out/cite_c" "$style" "$locale" "$out/references.json")" "$c"
echo "The C program works."
