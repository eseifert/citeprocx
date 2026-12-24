#!/bin/sh
# Uploads a bundle to Maven Central and waits until it is published:
# publish-maven.sh BUNDLE.zip NAME
# MAVEN_USERNAME and MAVEN_PASSWORD are a token from https://central.sonatype.com.
set -eu
api=https://central.sonatype.com/api/v1/publisher
# The token comes from standard input, because everybody can read arguments.
request() {
  printf 'header = "Authorization: Bearer %s"\n' \
    "$(printf '%s:%s' "$MAVEN_USERNAME" "$MAVEN_PASSWORD" | base64 --wrap=0)" |
    curl --config - --silent --show-error --fail-with-body --request POST "$@"
}
name=$(printf '%s' "$2" | tr ' ' '-')
id=$(request --form "bundle=@$1" "$api/upload?name=$name&publishingType=AUTOMATIC")
echo "deployment $id"
for _ in $(seq 80); do
  sleep 30
  status=$(request "$api/status?id=$id")
  case $status in
    *'"deploymentState":"PUBLISHED"'*) echo "published" && exit ;;
    *'"deploymentState":"FAILED"'*) echo "$status" >&2 && exit 1 ;;
  esac
done
echo "still not published: $status" >&2
exit 1
