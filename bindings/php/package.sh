#!/bin/sh
# Builds and tests the extension with the phpize in PATH, and packs it for PIE:
# package.sh LIBRARIES OUTPUT, where LIBRARIES is from .github/build-library.sh.
# It has to run on a system with the oldest C library that shall work.
set -eu
libraries=$(cd "$1" && pwd)
mkdir -p "$2"
output=$(cd "$2" && pwd)
cd "$(dirname "$0")"
machine=$(uname -m)
if [ "$machine" = arm64 ]; then machine=aarch64; fi
case $(uname -s) in
  Darwin) platform=macos-$machine system=darwin-bsdlibc ;;
  *)
    if [ -e "/lib/ld-musl-$machine.so.1" ]; then
      platform=linux-$machine-musl system=linux-musl
    else
      platform=linux-$machine system=linux-glibc
    fi
    ;;
esac
if [ "$machine" = aarch64 ]; then machine=arm64; fi
version=$(sed -n 's/^#define PHP_CITEPROCX_VERSION "\(.*\)"/\1/p' php_citeprocx.h)
php=$(php -r 'echo PHP_MAJOR_VERSION, ".", PHP_MINOR_VERSION;')
threads=$(php -r 'echo PHP_ZTS ? "zts" : "nts";')

work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
./check.sh "$libraries/$platform/libciteprocx.a" "$work"
mkdir "$work/package"
cp "$work/bindings/php/modules/citeprocx.so" "$work/package/"
case $system in
  darwin-*) strip -x "$work/package/citeprocx.so" && codesign -f -s - "$work/package/citeprocx.so" ;;
  *) strip --strip-unneeded "$work/package/citeprocx.so" ;;
esac
cp LICENSE-* citeprocx.stub.php "$libraries/$platform/LICENSES-THIRD-PARTY.txt" "$work/package/"
name=php_citeprocx-v${version}_php$php-$machine-$system-$threads.tgz
# PIE unpacks it with PHP, which refuses an entry with the name `.`.
(cd "$work/package" && tar -czf "$output/$name" -- *)
# shellcheck disable=SC2016 # These are variables of PHP.
php -r '(new PharData($argv[1]))->extractTo($argv[2]);' "$output/$name" "$work/unpacked"
cmp "$work/package/citeprocx.so" "$work/unpacked/citeprocx.so"
echo "$name"
