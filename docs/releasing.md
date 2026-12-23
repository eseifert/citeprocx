# Releasing

A signed tag on `main` is all that it takes. The [workflow](../.github/workflows/release.yml) checks the tag, runs everything that CI runs, publishes the crate on crates.io, and creates a GitHub release with the package, its checksum and its provenance. Nobody confirms anything later, and any failed check stops the release before something is published.

## Before the tag

1. Run the checks and all `conformance` commands. No fewer tests may pass than in the last release.
2. Refresh the benchmarks in [engine-comparison.md](engine-comparison.md) on an idle machine.
3. Run all fuzzers for an hour, see [fuzz](../fuzz/README.md).
4. Set the version in `Cargo.toml` and `conformance/engines.json`, and update both `Cargo.lock` files with `cargo update --workspace`, the second one in `fuzz`.
5. Give the section in [CHANGELOG.md](../CHANGELOG.md) the version and the date. It becomes the text of the release.
6. Commit, push, and wait for CI.

## The tag

```sh
git tag --sign v0.1.0 --message "citeprocx 0.1.0"
git push origin v0.1.0
```

The tag has to be signed with a key in [allowed_signers](../.github/allowed_signers), and its name has to be the version in `Cargo.toml`.

## Access to crates.io

The first release of a crate needs a token of its owner. It is the secret `CARGO_REGISTRY_TOKEN` of the environment `crates-io`, which only tags that start with `v` can use. After that release, add this repository, the workflow `release.yml` and the environment `crates-io` as a trusted publisher in the settings of the crate, delete the secret, and revoke the token. The workflow then gets a new token for every release, which is valid for a few minutes.

## If something is wrong

A version cannot be replaced on crates.io. Yank it with `cargo yank` if it does harm, and release the next patch version.
