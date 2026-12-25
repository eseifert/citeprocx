#!/bin/sh
# Puts the styles into the packages: fetch.sh [latest | DIRECTORY]. By default, they
# are downloaded at the commit that the conformance tests use. The directory is a
# clone that is there already, such as target/upstream/styles.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

fetch() { # NAME ADDRESS COMMIT [OPTION]
  git init --quiet "$temporary/$1"
  git -C "$temporary/$1" fetch --quiet --depth=1 ${4:+"$4"} "$2" "$3"
}

styles=$(python3 -I -c 'import json, sys
print(json.load(open(sys.argv[1]))["styles"]["commit"])' "$here/../../conformance/upstream.json")
zotero=33d297e0d75c790f64b9e9efa3de9b2bb62119d8
if [ "${1:-}" = latest ]; then
  styles=HEAD
  zotero=HEAD
fi
case ${1:-} in
  "" | latest)
    source=$temporary/styles
    fetch styles https://github.com/citation-style-language/styles.git "$styles"
    git -C "$source" checkout --quiet FETCH_HEAD
    ;;
  *) source=$1 ;;
esac
# Only the names. The styles in this repository are copies.
fetch zotero https://github.com/zotero/bundled-styles.git "$zotero" --filter=blob:none
git -C "$temporary/zotero" ls-tree --name-only FETCH_HEAD | sed -n 's/\.csl$//p' > "$temporary/bundled"
commit=$(git -C "$source" rev-parse HEAD)
python3 -I "$here/distribute.py" "$source" "$commit" "$temporary/bundled" "$here"
