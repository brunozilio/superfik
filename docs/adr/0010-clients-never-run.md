# Clients never run; one server per connection

A client (the desktop app, and the web app at `app.superfik.com`) only
shows and asks. Everything else happens on the **one** server it is
connected to: runs, git, memory, notes, plugins, vaults, browser pages,
settings and canvas layout. That server is either the one embedded in the
desktop (local use, an organization of one) or the organization's
(self-hosted or ours). The client never holds two backends at once and
never routes commands between them: `Hybrid`, `ClientCommand::home()`,
`SubmitOnServer` and `/server` go away, and `SubmitPrompt` is the only way
to start a run.

The embedded server still lives in the desktop's process (ADR 0005), but
the client reaches it only through `Backend`, exactly as it reaches a
remote one. So a rule exists once, on the server, and is tested once; the
policy and budgets become binding instead of a best effort on each member's
machine.

This replaces the execution half of ADR 0001: there is no runner apart
from the server. We rejected keeping runs on the member's desktop: it
duplicated every rule (a device path and a server path), let the policy be
bypassed, and cannot serve a browser client, which has no machine to run
on.

## Consequences

- A member of an organization, on the desktop, runs agents on the
  server's checkout of the project (`superfik-server/src/checkouts.rs`),
  not on their local clone. Local checkouts are used only with the
  embedded server.
- Opening a workspace on a remote server means choosing a project; the
  server clones or updates it. Folder dialogs exist only with the embedded
  server, which says so when it welcomes the client.
- With no local fallback, the client reconnects on its own and signs in
  again when its token cannot be renewed.
- Every per-user store lives in the server's data folder (per tenant on
  our SaaS), never in the process's home.
- Settings and the canvas layout are per user on the server; there is no
  `settings.json` and no environment variable that changes a preference.
- Clients authenticate with a session cookie, the same for the desktop and
  the browser.
- Browser pages run on the server; the client receives their frames (a
  zero-copy texture from the embedded server, video from a remote one) and
  sends input where the client allows it.
- Agents run arbitrary commands on the server, so they run as their own
  OS user (`superfik-runner`), apart from the server's stores and secrets;
  our SaaS also separates tenants.
