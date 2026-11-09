# Superfik engine consumption

Superfik downloads a versioned Chromium/CEF engine from
[superfik-browser](https://github.com/brunozilio/superfik-browser).
That repository owns the engine source lock, native patches, build and publishing
scripts, and [profile protocol](https://github.com/brunozilio/superfik-browser/blob/main/native/cef/PROFILE_PROTOCOL.md).
Make engine changes and compile Chromium there.

This repository owns the Rust integration (`crates/superfik-browser`), profile UI,
engine installer and artifact validation. The separate repository and Rust crate
share a name but have different responsibilities.

## Install and bundle

`release.lock.json` pins the engine repository, release tag, asset, archive SHA-256
and provenance SHA-256. The current engine is `cef-154.0.34-superfik.2`.

```sh
python3 scripts/fetch_engine.py
SUPERFIK_BROWSER_RELEASE_LOCK=native/cef/release.lock.json scripts/bundle-macos.sh
```

The installer checks the archive checksum, safely extracts the distribution and
validates the manifest, file hashes, symlinks, CEF ABI and provenance. The verified
installation is cached in `target/browser-engine/<tag>`. Cached installations
require a matching archive receipt and are revalidated before use. Invalid
artifacts fail instead of selecting stock CEF.

For an archive already downloaded from the pinned release:

```sh
python3 scripts/fetch_engine.py --archive /path/to/engine.tar.gz
```

To bundle an existing custom distribution matching the pin:

```sh
CEF_PATH=/path/to/distribution scripts/bundle-macos.sh
```

Choose either `CEF_PATH` or `SUPERFIK_BROWSER_RELEASE_LOCK`. Bundling probes the
compiled native marker before Cargo runs and before signing changes the bytes.
CI and release workflows download the engine when
`SUPERFIK_BROWSER_RELEASE_ENABLED=true`; they do not compile Chromium.

## Update the release pin

Build, validate and publish a candidate in `superfik-browser`, then update
`release.lock.json` here with the published asset and archive checksum. Compute
`provenance_sha256` from the candidate's `superfik-engine.json`: SHA-256 of the
UTF-8 JSON object containing its `patches` and `build` fields, with sorted object
keys, compact separators (`,`, `:`), and patch array order preserved. The helper
`scripts/cef_artifact.py::provenance_digest` implements this encoding. This keeps
acceptance tied to the exact patch series and build configuration without
copying engine sources into the application repository.

Run the consumer checks before rolling out a new pin:

```sh
python3 -m unittest discover -s scripts -p 'test_cef_*.py'
```

A checksum manifest and marker identify an artifact; only consume artifacts from
a trusted builder. Profile behavior and application acceptance are documented in
[profile validation](../../docs/specs/browser-profile-validation.md).
