#!/bin/sh
# Builds a gem for each library that .github/build-library.sh has made, and the one
# with the locales: build.sh LIBRARIES OUTPUT
set -eu
libraries=$(cd "$1" && pwd)
mkdir -p "$2"
output=$(cd "$2" && pwd)
cd "$(dirname "$0")"
for directory in "$libraries"/*/; do
  platform=$(basename "$directory")
  case $platform in
    linux-*-musl) machine=${platform#linux-} name=${machine%-musl}-linux-musl ;;
    linux-*) name=${platform#linux-}-linux-gnu ;;
    macos-aarch64) name=arm64-darwin ;;
    macos-*) name=${platform#macos-}-darwin ;;
    windows-x86_64) name=x64-mingw-ucrt ;;
    *) echo "unknown platform $platform" >&2 && exit 1 ;;
  esac
  rm -f lib/citeprocx/*citeprocx.so lib/citeprocx/*citeprocx.dylib lib/citeprocx/citeprocx.dll
  for library in libciteprocx.so libciteprocx.dylib citeprocx.dll; do
    if [ -e "$directory$library" ]; then cp "$directory$library" lib/citeprocx/; fi
  done
  cp "$directory"LICENSES-* .
  CITEPROCX_PLATFORM=$name gem build --strict --output "$output/$name.gem" citeprocx.gemspec
  version=$(ruby -r ./lib/citeprocx/version.rb -e 'puts Citeprocx::VERSION')
  mv "$output/$name.gem" "$output/citeprocx-$version-$name.gem"
done
cd ../locales/ruby
gem build --strict --output "$output/citeprocx-locales-$version.gem" citeprocx-locales.gemspec
