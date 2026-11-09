# Passkeys in the browser card

Status: signing in with Bitwarden passkeys implemented (B1–B4), with
native acceptance (`SUPERFIK_PASSKEY_SMOKE=1`). N1: Chromium's Touch ID
Keychain group is the compile-time
`MAC_TEAM_IDENTIFIER_STRING "." MAC_BUNDLE_IDENTIFIER_STRING ".webauthn"`
(`chrome_web_authentication_delegate.cc`), team-less in Chromium builds.
The bundler already rewrites it to `F3BSQ3FZTF.superfik.webauthn.v1`
(`bundle::passkeys`, shipped in v0.2.0); the failing log came from a branch
without that rewrite. An engine with the team compiled in (`.3`, patch
0008) was tried and reverted: it defeats the rewrite and would move
existing passkeys to another group. B5 (creating passkeys) and conditional
mediation implemented and accepted natively. Confirmed on a real vault
(bw 2026.10.1): `bw list items` returns `login.fido2Credentials[]` with
`keyValue`, `credentialId`, `rpId`, `userHandle`, `userName`,
`discoverable`, `counter`, `creationDate`. Pending: N2 (Apple's
entitlement).

A page asking for a passkey (`navigator.credentials.get/create` with
`publicKey`) is answered from two sources that live side by side: the
passkeys kept in the owner's connected **Bitwarden** vault, as the
Bitwarden extension does, and the **native** authenticators Chromium
already reaches (Touch ID, a phone over hybrid/Bluetooth, a security key,
later iCloud Keychain). The user chooses each time; agents never do.

## Native authenticators

Chromium's own path. Already wired: the dev and release bundles are signed
with team `F3BSQ3FZTF`, the `F3BSQ3FZTF.superfik.webauthn.v1` Keychain
group the bundled framework is rewritten to ask for (provisioning
profile) and the Bluetooth usage string
(`bundle::relaunch`).

- **N1: Touch ID fails in development.** A run on 2026-10-31 logged
  `Signature validation of current process failed (-67030)` and then
  `Touch ID authenticator unavailable … Expected value:
  .org.chromium.Chromium.webauthn` (no team), although the bundle on disk
  verifies and carries the group. Diagnose with a native smoke mode
  (`SUPERFIK_PASSKEY_SMOKE=1`: a loopback `localhost` page that registers
  and asserts a passkey) before changing signing. Suspect: the bundle is
  re-assembled (another `cargo run`) while an app runs from it.
- **N2: iCloud Keychain passkeys** (the ones Safari and the iPhone keep)
  need Apple's restricted entitlement
  `com.apple.developer.web-browser.public-key-credential`, requested from
  Apple by the account holder, then added to the release entitlements and
  enabled in Chromium. Blocked on Apple; nothing to build before the grant.

## Bitwarden passkeys

### Rules (`superfik_core::passkey`, pure)

- Which passkeys belong to a request: the `fido2Credentials` of vault
  logins whose `rpId` is the request's, filtered by `allowCredentials`
  when given; discoverable ones only when it is empty.
- Whether an `rpId` is valid for the page's origin: HTTPS (or
  `localhost`), the origin's host equal to it or a subdomain of it, never
  a public suffix (`psl`).
- The ceremony bytes: `clientDataJSON` (type, base64url challenge,
  origin, `crossOrigin`), `authenticatorData` (SHA-256 of the rpId,
  flags UP|UV|BE|BS, counter, and for `create` the attested credential
  data: zero AAGUID, id, COSE ES256 key) and `attestationObject`
  (`fmt: "none"`). Tested against W3C/webauthn.io vectors.

### Keys stay in the backend

The private key never reaches the app or the page, unlike a password,
which must be typed into the form. `ClientCommand::FindPasskeys { browser,
rp_id }` answers `PasskeyCandidates` (item, user name, credential id); the
user's choice sends `SignPasskey { browser, origin, rp_id, credential,
client_data_hash }`: the backend checks the rpId against the origin again,
signs `authenticatorData ‖ clientDataHash` with ES256 and answers
`PasskeySigned` (authenticator data, signature, user handle).
`CreatePasskey` makes a P-256 key, keeps it in a login item (the existing
one with that user name for the rpId, else a new one in the account's
folder) through `bw edit`/`bw create` over standard input, and answers
the public parts. Counters stay 0, as Bitwarden keeps them.

### The page (`superfik-browser`)

A main-world script, installed only while a vault is connected, wraps
`navigator.credentials.get/create`. A `publicKey` request goes to the
shell through the DevTools binding the capture already uses; the shell
adds the origin from the frame's real URL (never from the script) and
sends `PageEvent::PasskeyRequested { request, kind, mediation }`. The
answer resolves the page's promise with a `PublicKeyCredential`-shaped
object (`response.getClientExtensionResults`, `authenticatorAttachment:
"platform"`). "Another device" or a cancel calls the original function,
so Touch ID, phones and security keys keep working. Conditional mediation
(`mediation: "conditional"`) waits silently and offers the passkeys in the
key button's list. Top frame and same-site frames only.

### The card

The request opens a sheet over the card: the vault's passkeys for the
site (name, user, account), then "Use another device", then Cancel; Enter
picks the first, Esc cancels (the original call then runs). Registering
asks "Save a passkey for <site> in <account>?". Sounds and i18n as the
login sheet; scenarios `browser-passkey`, `browser-passkey-create`.

### Agents

Never. An agent's `browser_click` that triggers a ceremony leaves the
sheet for the user; `browser_evaluate` and screenshots stay blocked while
it is open, as for a pending sign-in.

## Open question before B2

Whether `bw list items` returns `login.fido2Credentials[].keyValue`
decrypted. Check on one throwaway item; if it does not, the backend reads
it with `bw get item <id>` or the passkey path needs Bitwarden's SDK.

## Tickets, in order

1. N1: smoke mode, diagnose and fix Touch ID in development.
2. B1: `superfik_core::passkey` rules and ceremony bytes.
3. B2: backend commands, Bitwarden keys (after the open question).
4. B3: page shim, binding and `PageEvent::PasskeyRequested`.
5. B4: reducer, sheet, key-button list, scenarios.
6. B5: creating passkeys in the vault.
7. N2: iCloud Keychain, once Apple grants the entitlement.
