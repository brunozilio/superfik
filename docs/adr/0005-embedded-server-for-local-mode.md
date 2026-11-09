# The desktop runs the same server for local use

People who do not want a remote server run the Superfik server on their own
machine: the desktop embeds it, as an organization of one, storing in
`<app data>` (SQLite). It replaces today's `LocalBackend` path rather than
living beside it, so local and self-hosted are one code path, tested once.
The app only chooses an address: "this computer" or the company's server.
(ADR 0010: one of them, never both at once.)

## Consequences

- Local mode still needs no network for its work, only for its license.
- `LocalOwner` stays as the principal of the embedded server.
