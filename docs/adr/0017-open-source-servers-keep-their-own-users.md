# 0017 — Open source: no accounts, licenses or payments; servers keep their own users

Status: accepted (2026-11-08)

Superfik is released under the Apache License 2.0. Nothing in it depends on an
outside account service any more: there is no Sofik sign-in, no license,
no plan, demo, seat count, payment or license renewal, and the app opens
without signing in to anything.

This supersedes ADR 0006 (licensing and billing), ADR 0008 (the license
service's repository) and ADR 0009 (the Sofik account is the identity), and
restores the server-side accounts ADR 0003 described, in a simpler form.

## Decision

- **Alone, nothing to sign in to.** The desktop runs its embedded server
  as the local owner, as before (ADR 0005). An optional lock asks for
  Touch ID as the app opens (`Preferences::lock`, Settings › General,
  `superfik-unlock`).
- **Teams self-host a server.** `superfik-server` installs with one
  command (`scripts/install-server.sh`: the release archive, a systemd
  service, Caddy for HTTPS on a domain) or Docker, and is run from its
  command line (`init`, `user add|code|role|remove|list`, `config
  domain|resend-key`, `install`).
- **Users belong to the server** (`superfik-identity`). An owner or admin
  adds a user by name; the server answers a first-access code (12 letters,
  7 days, kept as its hash). The user's first access (address, name, code)
  chooses their password (argon2id); later sign-ins are name and password.
  Each answers a sign-in token (90 days, kept as its hash), which the app
  keeps in the keychain and the browser in the session cookie. A new code
  ends the password and every sign-in (a forgotten password); removal ends
  them for good. Five wrong tries lock a name for 15 minutes. There is no
  e-mail address: none is needed to get in.
- **Settings › Server** connects the app (`Effect::JoinServer`): the form
  is the old sign-in screen, brought into the app. For owners and admins
  it also edits the domain and Resend's API key (`server.json`, never sent
  back) and manages users. The roles of ADR 0003 hold.
- **Updates** come from GitHub Releases: each release carries a signed
  manifest per platform (`superfik-<platform>.json`), still checked with
  the Ed25519 update key.

## Consequences

- `superfik-licensing`, `superfik-account` and the SaaS tenants are gone;
  `superfik-oauth` keeps only what plugins' and providers' sign-ins use.
- Budgets and the policy stay: they bound model spending, not Superfik's.
- SSO and SCIM stay deferred; the `Authenticator` seam is where they go.
- Resend's key is kept for e-mail the server sends; nothing sends any yet.
