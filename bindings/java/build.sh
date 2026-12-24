#!/bin/sh
# Builds the package in target/java. It only needs a JDK (22 or later), and Rust if
# native/ does not contain the libraries yet. Their directories are named like
# linux-x86_64, linux-aarch64-musl, macos-aarch64 and windows-x86_64.
set -eu
cd "$(dirname "$0")"
root=$(cd ../.. && pwd)
out=$root/target/java
inside=io/github/eseifert/citeprocx

if [ ! -d native ]; then
  (cd "$root" && cargo rustc --package citeprocx-ffi --locked --profile release-package \
    --crate-type cdylib)
  built=$(cd "$root" && cd "${CARGO_TARGET_DIR:-target}/release-package" && pwd)
  machine=$(uname -m | sed 's/^arm64$/aarch64/')
  case $(uname -s) in
    Darwin) directory=macos-$machine from=libciteprocx_ffi.dylib to=libciteprocx.dylib ;;
    Linux)
      directory=linux-$machine from=libciteprocx_ffi.so to=libciteprocx.so
      for loader in /lib/ld-musl-*; do
        if [ -e "$loader" ]; then directory=linux-$machine-musl; fi
      done ;;
    *) directory=windows-$machine from=citeprocx_ffi.dll to=citeprocx.dll ;;
  esac
  mkdir -p "native/$directory"
  cp "$built/$from" "native/$directory/$to"
fi

# name=$1, the directory with its sources=$2, module path=$3
build() {
  version=$(sed -n 's:^  <version>\(.*\)</version>:\1:p' "$2/pom.xml")
  classes=$out/$1/classes
  rm -rf "${out:?}/${1:?}"
  mkdir -p "$classes/META-INF" "$out/$1/sources" "$out/$1/doc"
  cp LICENSE* "$classes/META-INF/"
  find "$2/src" -name '*.java' > "$out/$1/files"
  javac --release 22 -Xlint:all -Werror --module-path "$3" -d "$classes" "@$out/$1/files"
  if [ -d "$2/resources" ]; then cp -R "$2/resources/." "$classes"; fi
  if [ "$1" = citeprocx ]; then cp -R native "$classes/$inside/"; fi
  cp -R "$2/src/." "$out/$1/sources"
  javadoc -quiet -Xdoclint:all -Werror --release 22 --module-path "$3" -notimestamp --no-fonts \
    -d "$out/$1/doc" "@$out/$1/files"
  # With a fixed date, the same files give the same archives.
  date=2026-01-01T00:00:00Z
  jar --create --date "$date" --file "$out/$1-$version.jar" -C "$classes" .
  jar --create --date "$date" --file "$out/$1-$version-sources.jar" -C "$out/$1/sources" .
  jar --create --date "$date" --file "$out/$1-$version-javadoc.jar" -C "$out/$1/doc" .
  cp "$2/pom.xml" "$out/$1-$version.pom"
}

mkdir -p "$out"
rm -f "${out:?}"/*.jar "${out:?}"/*.pom
build citeprocx . "$out"
if [ -d ../locales/java/resources ]; then
  build citeprocx-locales ../locales/java "$out/citeprocx/classes"
else
  echo "there are no locales, see ../locales/README.md" >&2
fi
