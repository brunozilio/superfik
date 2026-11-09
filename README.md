# Superfik

A native, GPU-rendered canvas for working with AI coding agents.

Superfik puts your prompt at the centre of a living canvas: the repository,
skills and reference images you attach flow into the composer;
research and sub-agents grow out of it. Every surface is a signed-distance
field rendered on the GPU, so nodes, connectors and popovers melt into each
other with the same gooey, physical motion.

- **Native Rust**, no web view and no Tauri: `winit` + `wgpu` (Metal on macOS).
- **Engines:** Claude Code today; Codex, Kiro and Copilot next, then
  Superfik's own engine calling provider APIs directly.
- **Local first, team ready:** alone, the app runs its own server
  in-process, with nothing to sign in to. A team installs `superfik-server`
  on a machine of its own and everyone connects from **Settings › Server**.
- **Open source** (Apache-2.0): no accounts, licenses or payments.

## Run a server for your team

On a Linux machine (x86-64; Debian 13, Ubuntu 24.04 or newer), as root:

```sh
curl -fsSL https://raw.githubusercontent.com/brunozilio/superfik/main/scripts/install-server.sh \
  | sudo sh -s -- --domain superfik.example.com
```

It installs the latest release as a systemd service behind Caddy (HTTPS
for the domain) and prints the first owner's **first-access code**. In the
app, open **Settings › Server**, choose **First access**, and enter the
domain, `admin` and the code; you choose your password there. Add the rest
of the team in the same pane (or `superfik-server user add <name>`): each
gets a code, used once, to choose their own password. Docker and every
option are in [docs/self-hosting.md](docs/self-hosting.md).

## Install on macOS

Download the release's `Superfik-<version>.dmg`, open it, and drag **Superfik**
onto **Applications** in the installer window. Open Superfik from Applications,
then eject the Superfik disk in Finder.

## Development requirements

- macOS 13+ (Windows and Linux are planned)
- Rust (stable, see `rust-version` in `Cargo.toml`)
- Connect an AI account in **Settings → AI**: ChatGPT Subscription or Claude
  Subscription through browser sign-in, or OpenAI API / Anthropic API with a key.
  Multiple accounts are supported. No Claude Code CLI installation is required.
  Local models can use the running Ollama service or the existing MLX runtime;
  select an installed model or enter another model in Settings → AI.
- `cmake` and `ninja` (`brew install cmake ninja`): the browser card builds
  CEF's wrapper library. The first build downloads CEF (~340 MB), and the
  app ships its framework (~320 MB).

## Run

```sh
cargo run -p superfik-app -- /path/to/a/repository
```

Drop a folder on the window to open it, drop images to add references, type
`/` for skills, `#` for plugin accounts. `⌘O` opens a repository. `⌘T`
opens a browser card beside the session; the agent browses it too.

On macOS the first `cargo run` lays out `target/debug/Superfik.app` (CEF
only runs from an app bundle) and continues from there.

## Build the macOS app

```sh
scripts/bundle-macos.sh
```

The app icon is a Blender scene, `assets/icon3d.py`. After editing it,
re-render `assets/icon.png` (the bundle script turns it into the `.icns`):

```sh
blender -b -P assets/icon3d.py -- "$PWD/assets/icon.png"
```

Produces `target/release/bundle/Superfik.app` and a DMG, signed with the
project's Developer ID certificate when it is in the keychain (ad-hoc
otherwise) and notarized once `xcrun notarytool store-credentials superfik`
has been run.

The DMG has a fixed icon layout, an Applications shortcut and installation
artwork. Packaging needs a logged-in macOS GUI session so Finder can save
the window layout. To rebuild only the DMG from an existing signed app:

```sh
bash scripts/create-dmg.sh target/release/bundle/Superfik.app /tmp/Superfik.dmg
```

## Snapshots

The UI can render headlessly, which is how its design is reviewed and
regression-tested:

```sh
cargo run -p superfik-app -- --snapshot out.png --scenario reference --scale 2
```

## Develop

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

See [docs/architecture.md](docs/architecture.md) and
[docs/design-system.md](docs/design-system.md).

## License

Superfik is open source under the [Apache License 2.0](LICENSE).
© 2026 Bruno Zilio; see [NOTICE](NOTICE).

## Third-party components

Components of other authors keep their own licences; they are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), which
`cargo run -p xtask -- notices` regenerates (run it when dependencies
change) and the release app carries in its `Resources`.
