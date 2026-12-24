#!/bin/sh
# Checks what build.sh has made, with the Java in PATH. Formatting is only checked
# if GOOGLE_JAVA_FORMAT is the path of google-java-format 2.0.0 (all-deps.jar).
set -eu
cd "$(dirname "$0")"
out=../../target/java
version=$(sed -n 's:^  <version>\(.*\)</version>:\1:p' pom.xml)
separator=:
case $(uname -s) in MINGW* | MSYS*) separator=';' ;; esac
archives=$out/citeprocx-$version.jar$separator$out/citeprocx-locales-$version.jar
rm -rf "${out:?}/tests"
mkdir -p "$out/tests"
if [ -n "${GOOGLE_JAVA_FORMAT:-}" ]; then
  # shellcheck disable=SC2046 # The names have no spaces.
  java -jar "$GOOGLE_JAVA_FORMAT" --aosp --dry-run --set-exit-if-changed \
    $(find src test ../locales/java/src -name '*.java')
fi
javac -Xlint:all -Werror -cp "$archives" -d "$out/tests" test/*.java
java --enable-native-access=ALL-UNNAMED -cp "$archives$separator$out/tests" Tests

# The quick start of the README, as modules on the module path.
start=$out/tests/start
mkdir -p "$start"
cp ../cases/files/author-date.csl "$start/apa.csl"
sed -n '/^```java$/,/^```$/p' README.md | sed '/^```/d' > "$start/Example.java"
(
  cd "$start"
  java --module-path "../../citeprocx-$version.jar$separator../../citeprocx-locales-$version.jar" \
    --add-modules de.erichseifert.citeprocx.locales \
    --enable-native-access=de.erichseifert.citeprocx Example.java
) > "$out/tests/output" || { cat "$out/tests/output" && exit 1; }
cat > "$out/tests/expected" <<'END'
Doe, Jane. 2020. <i>On Citations</i>.
0 (Doe 2020, p. 12)
Doe, Jane. 2020. <i>On Citations</i>.
END
# Java writes the line endings of the system.
tr -d '\r' < "$out/tests/output" | diff "$out/tests/expected" -
echo "ok readme"
