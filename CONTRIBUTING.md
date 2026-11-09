# Contributing to Superfik

Thanks for helping. Bug reports, ideas and pull requests are all welcome.
Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).

## Before you start

- **Bugs:** search the [issues](https://github.com/brunozilio/superfik/issues)
  first, then open one with steps to reproduce.
- **Larger changes:** open an issue to agree on the approach before writing
  much code. Architectural decisions are recorded in [`docs/adr`](docs/adr).
- **Security problems:** never in a public issue; see [SECURITY.md](SECURITY.md).

## Set up

You need Rust (the version in `rust-version` of [`Cargo.toml`](Cargo.toml)),
and on macOS `cmake` and `ninja` (`brew install cmake ninja`).

```sh
cargo run -p superfik-app -- /path/to/a/repository
```

Read [docs/architecture.md](docs/architecture.md) and
[docs/design-system.md](docs/design-system.md) before changing code.

## The rules the code follows

- Domain rules live in `superfik-core` or the app reducer (`state/`), never in
  views or components. The reducer is pure: IO happens through effects.
- UI components are stateless: props in, paint, return hit geometry.
- Every colour, size, font and duration comes from `superfik-ui/theme`.
- Every new behaviour gets a test; IO sits behind traits so logic is testable.
- Every command carries a `Principal`.
- No `unwrap()` outside tests. Files over ~300 lines get split.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p xtask -- lint
```

For UI changes, attach a before/after snapshot:
`cargo run -p superfik-app -- --snapshot out.png --scenario <name> --scale 2`.

## Pull requests

- Branch from `main`; one change per pull request.
- The **title** is a [Conventional Commit](https://www.conventionalcommits.org)
  (`feat: …`, `fix(browser): …`, `docs: …`); it becomes the squash commit and
  the changelog entry. CI checks it.
- Describe what changed, why, and how you tested it.
- Pull requests are squash-merged once CI is green and a maintainer approves.

By contributing, you agree that your contribution is licensed under the
[Apache License 2.0](LICENSE).
