#!/bin/sh
# Builds the examples and the test of the C++ header against an installed
# library, with sanitizers and with CMake, and runs them:
#   cargo cinstall -p citeprocx-ffi --prefix "$PWD/target/prefix" --libdir lib
#   crates/ffi/tests/run.sh "$PWD/target/prefix"
# The files of `conformance fetch` serve as input for the examples.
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
{
  ${CC:-cc} -std=c99 $flags "$root/examples/c/cite.c" $libs -o "$out/cite_c" &
  ${CXX:-c++} -std=c++17 $flags "$root/examples/cpp/cite.cpp" $libs -o "$out/cite_cpp" &
  ${CXX:-c++} -std=c++17 $flags "$root/crates/ffi/tests/wrapper.cpp" $libs -pthread -o "$out/wrapper" &
  wait
}
"$out/wrapper"

expect() {
  if [ "$1" != "$2" ]; then
    printf 'expected:\n%s\nfound:\n%s\n' "$2" "$1" >&2
    exit 1
  fi
}
c="(Doe, 2020)
Doe, J. (2020). A book."
cpp="0: (see Beethoven, 1810, p. 12)
1: (“On Citations,” 2020)
Beethoven, L. van. (1810). *Letters*.
On citations. (2020). *Journal of Examples*, 1–9."
expect "$("$out/cite_c" "$style" "$locale" "$out/references.json")" "$c"
expect "$("$out/cite_cpp" "$style" "$locale")" "$cpp"

for static in OFF ON; do
  cmake -S "$root/examples" -B "$out/$static" -DCMAKE_PREFIX_PATH="$prefix" \
    -Dciteprocx_USE_STATIC_LIBS=$static > "$out/log" || { cat "$out/log"; exit 1; }
  cmake --build "$out/$static" > "$out/log" || { cat "$out/log"; exit 1; }
  expect "$("$out/$static/cite_c" "$style" "$locale" "$out/references.json")" "$c"
  expect "$("$out/$static/cite_cpp" "$style" "$locale")" "$cpp"
done
echo "The C and C++ programs work."
