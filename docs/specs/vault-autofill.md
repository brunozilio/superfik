# Vault login integration

Status: implemented (steps 1–4; see "Vault logins" in `docs/architecture.md`).
Modelled on the Bitwarden browser extension's autofill
(`bitwarden/clients`, `apps/browser/src/autofill`: `autofill.design.md`,
`orchestrator.design.md`, `autofill.service.ts`,
`insert-autofill-content.service.ts`, `libs/common/.../login-uri.view.ts`).

## User and agent flows

The key button in a browser card lists matching logins from the owner's connected
vaults. Choosing one or pressing ⌘\ fills the page. Folder scopes restrict agents;
the user's own browser picker can find logins anywhere in the connected vault.

An agent calls `browser_fill_login {"item":"GitHub"}` after navigating to the
saved login page. The account must be connected to the conversation and granted
to that run. The backend asks the user to approve the item/site before releasing
credentials to the page, and rechecks the account scope and saved URI. A denied
request returns an error. The tool returns the outcome without credentials.
Submitting the form remains a separate action. The response budget includes the
approval interval plus the normal browser timeout.

Filling on page load is on by default (Settings › Browser turns it off). It requires HTTPS and either
one matching login or the previously selected login for that site. It tries once
per document address and remains silent when the page has no form.

## Filling and matching

`superfik-core::autofill` owns the pure URI rules and field selection. URI rules
include domain/equivalent domains, host/port, prefix, exact, regular expression
and never. Field selection prefers a login form and its nearest username field,
including username-only steps.

The CEF host reads frames and fields through CDP in an isolated world. It considers
the top frame and eligible same-site/equivalent-site frames, preferring the focused
one. Cross-site frames are excluded. It checks the document again before committing
values, dispatches input/change events and reports Filled, Absent or Denied. One
fill may run per page, with an eight-second native timeout.

Manual filling on HTTP follows the user's explicit selection; it does not have
a separate HTTP confirmation dialog. Automatic filling requires HTTPS.

## Credential handling

`LoginSecret` travels from the backend through the shell straight to the native
page; it never reaches the reducer. The reducer holds candidate names/usernames,
the pending request and the outcome. Debug implementations redact passwords.

Agent evaluation and screenshots are blocked during a pending sign-in and after
credentials are filled or submitted on that document. Snapshots omit input values.
A denial clears the pending agent request; document navigation ends the filled
page restriction. These controls do not prevent the destination website itself
from reading credentials entered into its own form.

## Capture and explicit saving

An isolated-world listener observes form submission, submit-button interaction
and Enter in a password field. It captures the current form's URL, username and
password. This observes an attempted submission; it does not prove the server
accepted the login.

The shell retains the password and removes it before sending the event to the
reducer. A new login offers the connected accounts under “Save to …” and a
“Not now” choice. Saving requires an explicit account selection; it never happens
automatically. Existing matching usernames suppress the new-login offer; password
updates, identities, payment cards and passkeys remain separate flows.

Saving sends `NewLogin` directly from the shell to the backend. The Bitwarden
adapter writes a base64 item through the CLI's standard input, without passwords
in command arguments. Unlocked sessions are reused and refreshed periodically.
Native acceptance uses generated credentials and temporary profiles, with no real
vault reads or writes.

## Verification

- Session tests cover granted accounts, denial, pending/filled page restrictions,
  username-only navigation, candidate refresh, optional auto-fill and save offers.
- Provider tests cover URI matching, owner/run scopes, session refresh and saving
  through standard input.
- `SUPERFIK_FILL_SMOKE=1` exercises real native filling and page checks.
- `SUPERFIK_CAPTURE_SMOKE=1` exercises trusted typing/submission, native capture,
  redacted Debug output and the vault-only agent route.
- `browser-save-login` is the deterministic UI snapshot scenario.
