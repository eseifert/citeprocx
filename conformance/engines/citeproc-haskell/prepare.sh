#!/bin/sh
# Builds the adapter with the Haskell library citeproc into the directory $1,
# without changing the system. Needs Podman.
set -eu
podman run --quiet --rm --volume "$PWD:/src:ro" --volume "$1:/out" \
    docker.io/library/haskell:9.12-slim-bookworm sh -euc '
    cp -r /src /build
    cd /build
    cabal update >/dev/null
    cabal build -v1 --enable-executable-static
    cp "$(cabal list-bin --enable-executable-static engine-citeproc-haskell)" /out'
