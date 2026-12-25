#!/bin/sh
# Builds the packages with the styles from fetch.sh: build.sh VERSION OUTPUT. It needs
# uv and npm. The one for Rust remains a directory, because Cargo publishes only that.
set -eu
mkdir -p "$2"
output=$(cd "$2" && pwd)
copy=$(mktemp -d)
trap 'rm -rf "$copy"' EXIT
# The version is not set here, because each release would have to change it.
cp -R "$(dirname "$0")/python" "$(dirname "$0")/js" "$copy"
mkdir -p "$output/rust"
for file in Cargo.toml Cargo.lock NOTICE README.md data src tests; do
  cp -R "$(dirname "$0")/rust/$file" "$output/rust"
done
cd "$copy"
sed "s/^__version__ = .*/__version__ = \"$1\"/" python/src/citeprocx_styles/__init__.py > init.py
mv init.py python/src/citeprocx_styles/__init__.py
uv build -q --wheel --out-dir "$output" python
cd js
npm pkg set "version=$1"
npm pack --silent --pack-destination "$output"
cd "$output/rust"
for file in Cargo.toml Cargo.lock; do
  sed "s/^version = \"0.0.0\"/version = \"$1\"/" "$file" > "$copy/$file"
  mv "$copy/$file" "$file"
done
