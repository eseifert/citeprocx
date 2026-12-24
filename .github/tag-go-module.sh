#!/bin/sh
# Publishes the Go module: tag-go-module.sh vX.Y.Z
# `go get` takes modules from the repository, but main does not contain the
# WebAssembly module. So the tag of Go points to a commit of its own, which adds it.
# The files must be in bindings/go already.
set -eu
tag=bindings/go/$1
if git ls-remote --exit-code origin "refs/tags/$tag" > /dev/null; then
  echo "$tag exists already"
  exit
fi
# The proxy of Go keeps a version forever, so nothing may be missing.
for file in citeprocx.wasm LICENSE-APACHE LICENSE-MIT LICENSES-THIRD-PARTY.txt; do
  if [ -L "bindings/go/$file" ] || [ ! -s "bindings/go/$file" ]; then
    echo "bindings/go/$file is missing or empty, or a link, which Go leaves out" >&2
    exit 1
  fi
done
git add --force bindings/go/citeprocx.wasm bindings/go/LICENSES-THIRD-PARTY.txt
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit --quiet --message "Add the WebAssembly module for the Go module $1"
git tag "$tag"
git push origin "refs/tags/$tag"
