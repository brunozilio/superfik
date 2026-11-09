# The Sofik account is the identity

> **Superseded by ADR 0017.** The app opens without signing in to
> anything; a team's server keeps its own users (a first-access code, then
> a password), managed from its command line and Settings › Server.

Everyone signs in to Superfik with a **Sofik account**, held by Sofik's
account service at `accounts.sofik.ai`, which also signs licenses
(repository brunozilio/sofik-accounts).
Organizations, their members and subscriptions are managed in the Sofik
console (`console.sofik.ai`); the app reads them and links there.
The app signs in through the browser (OAuth 2.1 authorization code with
PKCE, redirect to a loopback port), proving the address with a code sent
to it; afterwards it unlocks the kept refresh token with Touch ID. The
service answers with a short-lived access token (15 minutes, Ed25519,
signed with the same key as licenses and checked offline with the public
key every app and server ships with) and a refresh token that rotates on
every use.

The account carries the license: a Personal plan it paid for, else a
14-day **demo**, once per account and with no grace. There is no local
trial any more, and local mode is read-only until an account signs in.
Organizations, their members, roles and invitations move to Sofik too:
an organization's server (self-hosted or ours) will accept the access
token instead of its own passwords.

This replaces the password accounts of ADR 0003 (and the local trial of
ADR 0006). We chose it so that enterprise control (who belongs to which
organization, with which role) lives in one place we run, and so a person
has one account across their own computer and every organization.

## Consequences

- An organization's server needs to reach Sofik to admit members; there
  is no fully disconnected self-hosted mode.
- Signing in needs e-mail delivery (Resend); until it is configured the
  service only logs codes (`MAIL_DEV`).
- No build skips the account, development ones included. Sofik's public
  key is a constant in the source, not a build variable, so there is no
  switch that could leave a shipped app open.
- A member of an organization whose Company plan is paid runs their own
  computer under the organization's license, while it has a seat.
- Every server knows Sofik's key and admits only Sofik tokens. The
  password path is gone: no set-up, password, invitation-code or two-step
  pages, no server-issued sign-in tokens, and no join sheet in the app;
  the server lists members, and Sofik invites, removes and sets roles.
  Tests sign tokens with a stand-in key (`superfik_server::testing`).
