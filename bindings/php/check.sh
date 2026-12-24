#!/bin/sh
# Builds the extension with the phpize in PATH and runs its tests:
# check.sh LIBRARY [WORK], where LIBRARY is a libciteprocx.a and WORK a new directory
# for everything that is written.
set -eu
library=$(readlink -f "$1")
root=$(cd "$(dirname "$0")/../.." && pwd)
work=${2:-$(mktemp -d)}
mkdir -p "$work/bindings" "$work/crates/ffi"
cp -R "$root/bindings/php" "$root/bindings/cases" "$work/bindings/"
cp -R "$root/crates/ffi/include" "$work/crates/ffi/"
cd "$work/bindings/php"
phpize > /dev/null
./configure --quiet --enable-citeprocx --with-citeprocx-library="$library" CFLAGS="${CFLAGS:--O2} -Werror"
make -j 4 > /dev/null
export NO_INTERACTION=1 REPORT_EXIT_STATUS=1 TEST_PHP_ARGS="${TEST_PHP_ARGS:--q --show-diff}"
make test
