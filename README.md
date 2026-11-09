<div align="center">

<img src="docs/assets/icon.png" width="112" alt="Superfik icon">

# Superfik

**A native, GPU-rendered canvas for AI coding agents.**

Your prompt sits at the centre of a living canvas. Repositories, skills and
references flow into it; sub-agents, research and browser cards grow out of it.

[![CI](https://github.com/brunozilio/superfik/actions/workflows/ci.yml/badge.svg)](https://github.com/brunozilio/superfik/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/brunozilio/superfik?label=release)](https://github.com/brunozilio/superfik/releases/latest)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97%2B-orange?logo=rust)](https://www.rust-lang.org)

[Install](#install) · [Run a team server](#run-a-server-for-your-team) · [Build from source](#build-from-source) · [Architecture](docs/architecture.md) · [Contributing](CONTRIBUTING.md)

<br>

<img src="docs/assets/canvas.png" alt="The Superfik canvas: a composer in the centre with the repository and references on the left and three sub-agents on the right" width="100%">

</div>

## Why Superfik

- **Native, not a web view.** Pure Rust on `winit` + `wgpu` (Metal on macOS).
  Every surface is a signed-distance field, so nodes, connectors and popovers
  melt into each other with the same physical motion.
- **Its own agent.** Superfik runs the agent loop itself and calls model
  providers directly: Anthropic, OpenAI, your Claude or ChatGPT subscription,
  or open models running on your Mac through MLX. No CLI to install.
- **Local first, team ready.** Alone, the app runs its server in-process with
  nothing to sign in to. A team runs `superfik-server` on a machine of its own
  and everyone connects to it.
- **Open source, no strings.** Apache-2.0. No accounts, licences or payments,
  and no cloud of ours in the path of your code.

## What it does

<table>
<tr>
<td width="50%" valign="top">

**Agents on a canvas.** Attach a repository, skills (`/`) and plugin accounts
(`#`); drop images in as references. Sub-agents appear beside the composer as
they work, and every tool call is a step you can open.

**Browser cards.** `⌘T` opens a real browser beside the session (Chromium via
CEF). You browse it; the agent browses it too, with logins from your vault.

**Memory, notes and skills.** Agents remember what a project taught them,
search it before they answer, and share it with the team when you say so.

</td>
<td width="50%" valign="top">

<img src="docs/assets/review.png" alt="Reviewing a pull request with inline comments from a teammate and the agent">

</td>
</tr>
<tr>
<td width="50%" valign="top">

<img src="docs/assets/routines.png" alt="Routines: scheduled agents, their reports and a message waiting for approval">

</td>
<td width="50%" valign="top">

**Pull requests.** Review diffs, comment, ask the agent about a line, and
publish the review, without leaving the app.

**Routines.** Agents that work on a schedule or a webhook and report back.
Anything that leaves the building (a WhatsApp reply, an e-mail) waits for your
approval.

**Voice.** Talk to the composer; local speech models, downloaded on first use.

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Your team's server.** Users with roles, first-access codes, a policy for
models, permission modes and budgets, an audit log, and agent runs isolated in
their own system user.

</td>
<td width="50%" valign="top">

<img src="docs/assets/server.png" alt="Settings, Server: the connected server, users and their roles">

</td>
</tr>
</table>

## Install

| Platform | |
|---|---|
| **macOS 13+** (Apple silicon) | Download `Superfik-<version>.dmg` from the [latest release](https://github.com/brunozilio/superfik/releases/latest), open it and drag **Superfik** onto **Applications**. Signed and notarized. |
| **Linux** (x86-64) | The release's `.deb` (`sudo apt install ./superfik_<version>_amd64.deb`) or `.tar.gz`. |
| **Windows** | In progress ([plan](docs/specs/windows.md)); build from source. |

Then open **Settings › AI** and connect a model: an API key for Anthropic or
OpenAI, a browser sign-in to your Claude or ChatGPT subscription, or an open
model running locally through MLX. Several accounts can be connected at once.

The app keeps itself up to date: every update is checked against an Ed25519
signature before it is installed.

## Run a server for your team

On a Linux machine (x86-64; Debian 13, Ubuntu 24.04 or newer), as root:

```sh
curl -fsSL https://raw.githubusercontent.com/brunozilio/superfik/main/scripts/install-server.sh \
  | sudo sh -s -- --domain superfik.example.com
```

The script verifies the release's signature, installs it as a hardened systemd
service behind Caddy (HTTPS for your domain) and prints the first owner's
**first-access code**. In the app, open **Settings › Server**, choose **First
access**, and enter the domain, `admin` and the code; you choose your password
there. Add the rest of the team in the same pane, or with
`superfik-server user add <name>`.

Docker, every option and how agent runs are isolated:
[docs/self-hosting.md](docs/self-hosting.md).

## Build from source

You need Rust (see `rust-version` in [`Cargo.toml`](Cargo.toml)), and on macOS
`cmake` and `ninja` (`brew install cmake ninja`) for the browser card's CEF
wrapper. The first build downloads CEF (~340 MB).

```sh
git clone https://github.com/brunozilio/superfik.git
cd superfik
cargo run -p superfik-app -- /path/to/a/repository
```

On macOS the first run lays out `target/debug/Superfik.app` (CEF only runs
from an app bundle) and continues from there.

| Task | Command |
|---|---|
| Tests | `cargo test --workspace` |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` and `cargo run -p xtask -- lint` |
| Render the UI headlessly | `cargo run -p superfik-app -- --snapshot out.png --scenario reference --scale 2` |
| macOS app and DMG | `scripts/bundle-macos.sh` |
| Linux packages | `scripts/bundle-linux.sh` |
| Server archive | `scripts/bundle-server.sh` |

The snapshot mode renders any of the app's scenarios to a PNG with no window;
it is how the design is reviewed and regression-tested.

## How it fits together

```
superfik-app ── winit window, effects, OS integration
   │
   ├── superfik-client ── pure reducer (state) + views ──► superfik-ui / superfik-render (wgpu)
   │
   └── Backend (protocol: commands carry a Principal, events fan out)
          ├── in-process server (alone)       superfik-backend + superfik-native (the agent)
          └── superfik-server (team)          the same backend, users, policy, audit
```

The UI talks to a `Backend` through a serialisable protocol, so the same app
drives an in-process server or a team's server unchanged. Domain rules live in
`superfik-core` and the reducer; IO happens through effects, behind traits.
Read [docs/architecture.md](docs/architecture.md),
[docs/design-system.md](docs/design-system.md) and the
[decision records](docs/adr).

## Contributing

Issues and pull requests are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md); everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md). Found a vulnerability? Please report it
privately, as described in [SECURITY.md](SECURITY.md).

## License

Superfik is licensed under the [Apache License 2.0](LICENSE); see
[NOTICE](NOTICE). © 2026 Bruno Zilio.

Components of other authors keep their own licences. Every build ships their
notices (`THIRD_PARTY_NOTICES.md`, generated by
`cargo run -p xtask -- notices <out>`). Brand marks shown for connected
services are their owners' trademarks, used only to identify those services.
