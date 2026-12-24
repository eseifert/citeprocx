#!/bin/sh
# Puts the locale files into the packages. The argument is a directory that has
# them already, such as target/upstream/locales. Without it, they are downloaded.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
source=${1:-}
if [ -z "$source" ]; then
  source=$(mktemp -d)
  trap 'rm -rf "$source"' EXIT
  pin=$(python3 -I -c 'import json, sys
pin = json.load(open(sys.argv[1]))["locales"]
print(pin["url"], pin["commit"])' "$here/../../conformance/upstream.json")
  git -C "$source" init --quiet
  # shellcheck disable=SC2086 # The address and the commit are two arguments.
  git -C "$source" fetch --quiet --depth=1 $pin
  git -C "$source" checkout --quiet FETCH_HEAD
fi
python3 -I "$here/distribute.py" "$source" "$here"
