#!/bin/sh
# Signs what build.sh has made and packs it for Maven Central: bundle.sh OUTPUT.zip
# MAVEN_GPG_KEY is the private key as text, and MAVEN_GPG_PASSPHRASE unlocks it.
set -eu
mkdir -p "$(dirname "$1")"
output=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")/../../target/java"
work=$(mktemp -d)
trap 'gpgconf --homedir "$work/gpg" --kill all; rm -rf "${work:?}"' EXIT
mkdir -m 700 "$work/gpg"
gpg() { command gpg --homedir "$work/gpg" --batch --quiet "$@"; }
printf '%s\n' "$MAVEN_GPG_KEY" | gpg --import
for pom in *.pom; do
  base=${pom%.pom}
  version=$(sed -n 's:^  <version>\(.*\)</version>:\1:p' "$pom")
  directory=$work/bundle/io/github/eseifert/${base%-"$version"}/$version
  mkdir -p "$directory"
  cp "$pom" "$base.jar" "$base-sources.jar" "$base-javadoc.jar" "$directory/"
  for file in "$directory"/*; do
    printf '%s' "${MAVEN_GPG_PASSPHRASE:-}" |
      gpg --pinentry-mode loopback --passphrase-fd 0 --armor --detach-sign "$file"
    md5sum < "$file" | cut -d ' ' -f 1 > "$file.md5"
    sha1sum < "$file" | cut -d ' ' -f 1 > "$file.sha1"
  done
done
rm -f "$output"
(cd "$work/bundle" && zip --quiet --recurse-paths "$output" .)
