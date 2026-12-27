# Releasing

A signed tag on `main` is all that it takes. The [workflow](../.github/workflows/release.yml) checks the tag, runs everything that CI runs, and then publishes the packages of all languages under the same version. They are the files that CI has built and tested. Nobody confirms anything later, and any failed check stops the release before something is published.

| Where | What |
|---|---|
| [crates.io](https://crates.io) | `citeprocx`, `citeprocx-ffi`, `citeprocx-locales` |
| [PyPI](https://pypi.org) | `citeprocx`, `citeprocx-locales` |
| [npm](https://www.npmjs.com) | `citeprocx`, `citeprocx-locales` |
| [RubyGems](https://rubygems.org) | `citeprocx`, `citeprocx-locales` |
| [Maven Central](https://central.sonatype.com) | `de.erichseifert:citeprocx`, `de.erichseifert:citeprocx-locales` |
| GitHub release | The crates except for the locales, the archives of the C library, and the PHP extension for [PIE](https://github.com/php/pie), with checksums and provenance |
| [Packagist](https://packagist.org) | `eseifert/citeprocx`, which only points to the tag |
| Tag `bindings/go/vX.Y.Z` | The Go module. Its commit adds the WebAssembly module, which `main` does not contain. This comes last, because the proxy of Go never forgets it |

## When

Every new version is work for applications, which raise a pin and compare texts. So changes are collected under "Unreleased" in the changelog.

- A minor version comes about once a month. Only a serious bug is a reason for an earlier one, for example if common references are rendered wrongly.
- A patch version changes neither the interface nor a rendered text, so applications can take it without a comparison. It is for security problems, crashes and broken packages, and comes as soon as it is ready.
- New locale files change texts as well. So the commit of the locales in [upstream.json](../conformance/upstream.json) only changes for a minor version.
- The [styles](#styles) have versions of their own, which can change texts every month.

## Before the tag

1. Run the checks and all `conformance` commands. No fewer tests may pass than in the last release.
2. List the changed texts with `conformance changes` and the tag of the last release. For a patch version, both tables have to be empty. For a minor version, the first one goes into [text-changes.md](text-changes.md). There, each row of the second one needs a reason, or it is a fault.
3. Compare the time, the memory and the size of the library with the last release, by running the engines of both versions in turns. An increase of more than a few percent needs a reason. Refresh the tables in [engine-comparison.md](engine-comparison.md) if they are no longer right, on an idle machine at its full clock speed. `scaling_max_freq` in `/sys/devices/system/cpu/cpu0/cpufreq` shows whether it is limited, for example by the control program of a laptop.
4. Run all fuzzers for an hour, see [fuzz](../fuzz/README.md).
5. Set the version of all packages with `python3 .github/version.py X.Y.Z`.
6. Give the section in [CHANGELOG.md](../CHANGELOG.md) the version and the date. It becomes the text of the release.
7. Commit, push, and wait for CI.

## The tag

```sh
git tag --sign vX.Y.Z --message "citeprocx X.Y.Z"
git push origin vX.Y.Z
```

The tag has to be signed with a key in [allowed_signers](../.github/allowed_signers), and its name has to be the version of the packages.

## Access to the registries

Except for Maven Central, no secret is stored anywhere. The registries trust the workflow `release.yml` of this repository together with an environment, and give it a token that is valid for a few minutes. Every environment in the settings of the repository only allows tags that start with `v`. If one of these names changes, change it in the registry as well.

Each registry has to be prepared once, before the first release that publishes there:

| Registry | Environment | What to do |
|---|---|---|
| crates.io | `crates-io` | crates.io only trusts a workflow for crates that exist. So publish a version `0.0.0` of a new crate by hand, and set the [trusted publisher](https://crates.io/docs/trusted-publishing) in its settings |
| PyPI | `pypi`, `pypi-locales` | Add a [pending publisher](https://pypi.org/manage/account/publishing/) for each project, `citeprocx` with the first environment and `citeprocx-locales` with the second one |
| npm | `npm` | npm only trusts a workflow for packages that exist. So publish a version `0.0.0` of both by hand, and set the [trusted publisher](https://docs.npmjs.com/trusted-publishers) right afterwards. Allow `npm publish` there, because npm only allows `npm stage publish` otherwise. It expires if nothing is published within 2 days |
| RubyGems | `rubygems` | Add a [pending trusted publisher](https://rubygems.org/profile/oidc/pending_trusted_publishers) for each gem. It expires after 12 hours. For the first version of a gem, the action in the workflow also needs the ID of the account as `owner`. Without it, push that version by hand (`gem push`), and set the trusted publisher in the settings of the gem |
| Maven Central | `maven-central` | The account needs the namespace `de.erichseifert`, which belongs to the domain erichseifert.de. Store a user token as the secrets `MAVEN_USERNAME` and `MAVEN_PASSWORD` of the environment, and a GPG key as `MAVEN_GPG_KEY` (`gpg --armor --export-secret-keys`) and `MAVEN_GPG_PASSPHRASE`. Send its public key to `keys.openpgp.org` |
| Packagist | none | [Submit](https://packagist.org/packages/submit) the address of the repository. With the GitHub hook, it finds new tags by itself |

An empty npm package can be made and published like this:

```sh
cd "$(mktemp -d)"
npm init --yes --init-version 0.0.0 && npm pkg set name=citeprocx && npm publish --access public
npm pkg set name=citeprocx-locales && npm publish --access public
```

## Styles

The [packages with the styles](../bindings/styles/README.md) do not belong to a version of citeprocx. Another [workflow](../.github/workflows/styles.yml) publishes the latest styles on the second day of every month as `citeprocx-styles` on PyPI, npm and crates.io. The version is the date, such as `2027.1.2`. First, the workflow checks the licence of every style, and that the released citeprocx can use it. If a check fails, nothing is published, and GitHub sends a message.

To publish them at another time, start the workflow on `main` with `gh workflow run styles.yml`. GitHub stops the schedule when nothing has happened in the repository for 60 days.

The registries need this once:

| Registry | Environment | What to do |
|---|---|---|
| PyPI | `pypi-styles` | Add a pending publisher for `citeprocx-styles` with the workflow `styles.yml` |
| npm | `npm-styles` | Publish an empty version `0.0.0` as above, and set the trusted publisher with the workflow `styles.yml` |
| crates.io | `crates-io-styles` | Publish a version `0.0.0` by hand, and set the trusted publisher with the workflow `styles.yml` |

All three environments only allow the branch `main`.

## If something is wrong

If a registry cannot be reached or refuses a package, correct the cause and run the failed jobs again. They leave out what is there already.

A version cannot be replaced in any registry. If it does harm, withdraw it with `cargo yank`, `gem yank`, `npm deprecate`, or on the website of PyPI, and release the next patch version. For Go, add a `retract` line to `bindings/go/go.mod`. Maven Central has nothing like it.
