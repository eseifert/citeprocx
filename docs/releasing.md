# Releasing

A signed tag on `main` is all that it takes. The [workflow](../.github/workflows/release.yml) checks the tag, runs everything that CI runs, publishes the crate on crates.io, and creates a GitHub release with the package and the archives of the C library, their checksums and their provenance. The archives are those that CI has built and tested. Nobody confirms anything later, and any failed check stops the release before something is published.

## Before the tag

1. Run the checks and all `conformance` commands. No fewer tests may pass than in the last release.
2. Refresh the benchmarks in [engine-comparison.md](engine-comparison.md) on an idle machine.
3. Run all fuzzers for an hour, see [fuzz](../fuzz/README.md).
4. Set the version in `Cargo.toml`, `crates/ffi/Cargo.toml` and `conformance/engines.json`, the minor version in the READMEs of both crates and in `examples/CMakeLists.txt`, and update both `Cargo.lock` files with `cargo update --workspace`, the second one in `fuzz`.
5. Give the section in [CHANGELOG.md](../CHANGELOG.md) the version and the date. It becomes the text of the release.
6. Commit, push, and wait for CI.

## The tag

```sh
git tag --sign v0.2.0 --message "citeprocx 0.2.0"
git push origin v0.2.0
```

The tag has to be signed with a key in [allowed_signers](../.github/allowed_signers), and its name has to be the version in `Cargo.toml`.

## Access to crates.io

No token is stored anywhere. The crate has this repository, the workflow `release.yml` and the environment `crates-io` as its [trusted publisher](https://crates.io/docs/trusted-publishing), so crates.io gives the workflow a new token for every release, which is valid for a few minutes. Only tags that start with `v` can use the environment. If one of these names changes, change it in the settings of the crate as well.

crates.io cannot create a crate in this way. The first release of another crate needs a token of its owner. For `citeprocx-ffi`, this is still to be done: after the release has published `citeprocx`, run `cargo publish --package citeprocx-ffi` from the tag, set the trusted publisher of the new crate, and add it to the workflow.

## If something is wrong

A version cannot be replaced on crates.io. Yank it with `cargo yank` if it does harm, and release the next patch version.
