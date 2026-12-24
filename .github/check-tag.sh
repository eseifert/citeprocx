#!/bin/sh
# Checks that a tag may start a release: check-tag.sh vX.Y.Z
# Nobody confirms a release later, so the signature of the tag is the approval.
set -eu
tag=$1
root=$(git rev-parse --show-toplevel)

fail() {
    echo "$tag: $1" >&2
    exit 1
}

[ "$(git cat-file -t "refs/tags/$tag")" = tag ] || fail "not an annotated tag"
# Someone else could push an old signed tag under a new name.
name=$(git cat-file tag "refs/tags/$tag" | sed -n 's/^tag //p' | head -n 1)
[ "$name" = "$tag" ] || fail "signed as $name"
git -c gpg.ssh.allowedSignersFile="$root/.github/allowed_signers" \
    verify-tag "refs/tags/$tag" || fail "no valid signature"

commit=$(git rev-parse "refs/tags/$tag^{commit}")
[ "$commit" = "$(git rev-parse HEAD)" ] || fail "not the commit that is checked out"
git merge-base --is-ancestor "$commit" refs/remotes/origin/main || fail "not on main"

version=$(python3 -I "$root/.github/version.py") || fail "the packages have different versions"
[ "v$version" = "$tag" ] || fail "the version of the packages is $version"
grep -qF "## [$version] - " "$root/CHANGELOG.md" || fail "not in the changelog"
echo "$tag: release of $version"
