#!/bin/sh
# Downloads citeproc-java and compiles the adapter into the directory $1. Needs
# curl and a JDK.
set -eu
while read -r sum path; do
    jar=$1/$(basename "$path")
    curl -sSf -o "$jar" "https://repo1.maven.org/maven2/$path"
    echo "$sum  $jar" | sha256sum --quiet --check
done <SHA256SUMS
javac -cp "$1/*" -d "$1/classes" Main.java
