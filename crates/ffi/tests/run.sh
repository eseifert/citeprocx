#!/bin/sh
# Builds the examples and the test of the C++ header against an installed
# library, with sanitizers and with CMake, and runs them:
#   cargo cinstall -p citeprocx-ffi --prefix "$PWD/target/prefix" --libdir lib
#   crates/ffi/tests/run.sh "$PWD/target/prefix"
# On Windows, only the examples are built.
set -eu
prefix=$1
root=$(cd "$(dirname "$0")/../../.." && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cat > "$out/references.json" <<'JSON'
[{"id": "a", "type": "book", "title": "A book", "author": [{"family": "Doe", "given": "Jane"}], "issued": {"date-parts": [[2020]]}}]
JSON
style=$root/fuzz/seeds/ffi/author-date.csl
locale=$root/fuzz/seeds/ffi/locale.xml

expect() {
  if [ "$1" != "$2" ]; then
    printf 'expected:\n%s\nfound:\n%s\n' "$2" "$1" >&2
    exit 1
  fi
}
c="(Doe 2020)
1Jane Doe2020“A Book”"
cpp="0: (see Beethoven 1810)
1: ( 2020)
1Ludwig van Beethoven1810“Letters”
2 2020“On Citations”"

if [ "${OS:-}" != Windows_NT ]; then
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
  expect "$("$out/cite_c" "$style" "$locale" "$out/references.json")" "$c"
  expect "$("$out/cite_cpp" "$style" "$locale")" "$cpp"
fi

for static in OFF ON; do
  cmake -S "$root/examples" -B "$out/$static" -DCMAKE_PREFIX_PATH="$prefix" \
    -Dciteprocx_USE_STATIC_LIBS=$static > "$out/log" || { cat "$out/log"; exit 1; }
  cmake --build "$out/$static" --config Release > "$out/log" || { cat "$out/log"; exit 1; }
  # Visual Studio has a directory for each configuration.
  PATH="$out/$static/Release:$out/$static:$prefix/bin:$PATH"
  expect "$(cite_c "$style" "$locale" "$out/references.json" | tr -d '\r')" "$c"
  expect "$(cite_cpp "$style" "$locale" | tr -d '\r')" "$cpp"
done
echo "The C and C++ programs work."
