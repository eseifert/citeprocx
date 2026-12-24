#!/bin/sh
# Runs the tests with the Ruby in PATH, which needs the gems ffi and minitest. The
# library must be in lib/citeprocx, and the locales have to be there (from
# ../locales/fetch.sh). Without arguments, the gems are taken from here. With
# `installed`, those that are installed are tested.
set -eu
cd "$(dirname "$0")"
paths="-Ilib -I../locales/ruby/lib"
if [ "${1:-}" = installed ]; then paths=; fi
# shellcheck disable=SC2086 # These are several options.
exec ruby -w $paths -Itest -e 'Dir["./test/test_*.rb"].each { |file| require file }'
