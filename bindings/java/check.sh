#!/bin/sh
# Checks what build.sh has made, with the Java in PATH. Formatting is only checked
# if GOOGLE_JAVA_FORMAT is the path of google-java-format 2.0.0 (all-deps.jar).
set -eu
cd "$(dirname "$0")"
out=../../target/java
version=$(sed -n 's:^  <version>\(.*\)</version>:\1:p' pom.xml)
separator=:
case $(uname -s) in MINGW* | MSYS*) separator=';' ;; esac
archives=$out/citeprocx-$version.jar
rm -rf "${out:?}/tests"
mkdir -p "$out/tests"
if [ -n "${GOOGLE_JAVA_FORMAT:-}" ]; then
  # shellcheck disable=SC2046 # The names have no spaces.
  java -jar "$GOOGLE_JAVA_FORMAT" --aosp --dry-run --set-exit-if-changed \
    $(find src test -name '*.java')
fi
javac -Xlint:all -Werror -cp "$archives" -d "$out/tests" test/*.java
java --enable-native-access=ALL-UNNAMED -cp "$archives$separator$out/tests" Tests
