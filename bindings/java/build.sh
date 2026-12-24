#!/bin/sh
# Builds the package in target/java: build.sh [LIBRARIES]
# LIBRARIES has what .github/build-library.sh made on each platform. Without it, the
# package only works on this one. It needs nothing but Rust and a JDK (22 or later).
set -eu
libraries=${1:+$(cd "$1" && pwd)}
cd "$(dirname "$0")"
root=$(cd ../.. && pwd)
out=$root/target/java
inside=io/github/eseifert/citeprocx

rm -rf native
if [ -z "$libraries" ]; then
  libraries=$root/target/libraries
  "$root/.github/build-library.sh" "$libraries"
fi
for directory in "$libraries"/*/; do
  mkdir -p "native/$(basename "$directory")"
  for library in libciteprocx.so libciteprocx.dylib citeprocx.dll; do
    if [ -e "$directory$library" ]; then cp "$directory$library" "native/$(basename "$directory")/"; fi
  done
  cp "$directory"LICENSES-* .
done

# name=$1, the directory with its sources=$2, module path=$3
build() {
  version=$(sed -n 's:^  <version>\(.*\)</version>:\1:p' "$2/pom.xml")
  classes=$out/$1/classes
  rm -rf "${out:?}/${1:?}"
  mkdir -p "$classes/META-INF" "$out/$1/sources" "$out/$1/doc"
  cp LICENSE-* "$classes/META-INF/"
  find "$2/src" -name '*.java' > "$out/$1/files"
  javac --release 22 -Xlint:all -Werror --module-path "$3" -d "$classes" "@$out/$1/files"
  if [ -d "$2/resources" ]; then cp -R "$2/resources/." "$classes"; fi
  if [ "$1" = citeprocx ]; then
    cp LICENSES-* "$classes/META-INF/"
    cp -R native "$classes/$inside/"
  fi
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
