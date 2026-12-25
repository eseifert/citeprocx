#!/bin/sh
# Puts the styles into the packages: fetch.sh [latest | DIRECTORY]. By default, they
# are downloaded at the commit that the conformance tests use. The directory is a
# clone that is there already, such as target/upstream/styles.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

fetch() { # NAME ADDRESS COMMIT
  git init --quiet "$temporary/$1"
  git -C "$temporary/$1" fetch --quiet --depth=1 "$2" "$3"
}

styles=$(python3 -I -c 'import json, sys
print(json.load(open(sys.argv[1]))["styles"]["commit"])' "$here/../../conformance/upstream.json")
if [ "${1:-}" = latest ]; then styles=HEAD; fi
case ${1:-} in
  "" | latest)
    source=$temporary/styles
    fetch styles https://github.com/citation-style-language/styles.git "$styles"
    git -C "$source" checkout --quiet FETCH_HEAD
    ;;
  *) source=$1 ;;
esac
commit=$(git -C "$source" rev-parse HEAD)
python3 -I "$here/distribute.py" "$source" "$commit" "$here"
