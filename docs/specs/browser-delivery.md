# Browser delivery

## Local checkout integration

The browser changes from merged PR #11 (`2870c2d`) and the vault integration
are available together. `browser_fill_login` routes through the session's
selected vault accounts and asks the user before releasing credentials to the page.
Submitted logins can be saved to a connected vault through an explicit choice.
Passwords remain in the shell/provider/page path and are removed before events
reach the reducer. Agent evaluation/screenshots are blocked while a fill is
pending and after credentials are placed or submitted, until the page changes.
The browser tool's response budget includes the vault approval interval.
`SUPERFIK_FILL_SMOKE=1` and `SUPERFIK_CAPTURE_SMOKE=1` verify the native paths.

## Engine and integration

The app uses the Superfik CEF engine, pinned to
[`cef-154.0.34-superfik.2`](https://github.com/brunozilio/superfik-browser/releases/tag/cef-154.0.34-superfik.2).
The archive SHA-256 is
`37918ef7d81d673a3192154371c327014e11bbf92ebe8f03c11f23d416d8afa1`.
Its Touch ID Keychain group stays team-less: the bundler rewrites it to
`F3BSQ3FZTF.superfik.webauthn.v1` (`bundle::passkeys`), the group v0.2.0
shipped with. `.3` (team compiled in) is superseded: its group would no
longer match that rewrite.
Private native preference ABI version 1 is required; an incompatible engine
fails explicitly. Ordinary app/adapter changes reuse that compiled artifact.

Seven engine patches provide native CPU/memory overrides and laboratory
GPU identity, seeded canvas/audio readbacks, font restrictions and WebRTC
policy. Screen and proxy integration use native CEF interfaces. Nothing replaces
GPU, hardware or browser API implementations through injected JavaScript.
Actual values remain the default, with no automatic identity rotation/GeoIP.
See [profile validation](browser-profile-validation.md) for precise coverage,
including HDR readback precision and actual GPU feature/device behavior.

Settings → Browser provides persistent named profiles, explicit conversation
assignment, stable seeds, validation, restore-real-values and restart notices.
Passwords remain in Keychain, separate from ordinary profile JSON.

## Agent capabilities

The review of
[Camofox at 39c8209](https://github.com/jo-inc/camofox-browser/tree/39c82094013480b373df6600d44c7f036f58356e)
identified agent interface patterns worth implementing independently over CEF:
semantic references, bounded waits, managed OAuth popups and file workflows.
Camofox wraps Firefox/Camoufox and Playwright; Superfik keeps Chromium/CEF.
Its API spoofing and anti-detection policies were not adopted.

| Capability | Delivered behavior |
| --- | --- |
| Snapshot | Native accessibility tree, closed shadow controls and nested frames; document-scoped stable refs. Password/input values omitted. |
| Long pages | 20,000-character output windows; follow `browser_snapshot offset=N` against the cached read. A fresh snapshot replaces that cache. |
| Actions | Native CDP pointer/input events, replacement typing, detached/disabled/covered checks. A navigation invalidates prior refs. |
| Waiting | Explicit text/URL/ref conditions, 100–30,000 ms limit; unmet conditions error. Evaluation awaits Promises. Navigation has a 20-second limit. |
| Popups | Real native opener and shared session, separate rendered surfaces, explicit tab selection; return to the opener on close. Conversation-scoped ids, maximum 16 live popups. |
| Files | `browser_files` reports staging/download paths; `browser_upload` attaches up to 16 staged files through an input or custom chooser button. Traversal/symlink escapes are rejected. |
| Downloads | Native completion/progress/error observations, unique reserved filenames, recent 128 records and saved paths. Files remain on disk across restart. |
| Dialogs | `browser_dialog` inspects a pending dialog and requires an explicit accept/dismiss decision; prompt text is optional. A dialog interrupts a blocked action with an inspectable response. |
| Persistence | Canonical cache roots avoid silently in-memory profiles on macOS; native cookie persistence/isolation tested across processes. |
| Closure/errors | Unfinished navigations error; closing during startup cancels pending requests instead of discarding them. |

These controls remain on the existing authenticated, run-scoped MCP connection.
The user's authorization rules still apply to purchases, messages, account
changes and vault sign-in. Dialog acceptance is never inferred automatically.

## Service and resource policy

Disable Google Sync, domain reliability reporting, Optimization Hints,
Media Router/Cast and Autofill server communication using native Chromium
switches/features. Feature names were checked in the pinned Chromium source
(`autofill_debug_features.cc`, `media_router_feature.cc`). System Keychain
login prompts are suppressed; the application's vault handles sign-in.

Component updates and navigation/security protections remain enabled. There
is no FPS cap, timer throttling or background-tab suspension. Output/ref/popup
limits bound agent-side work. A controlled local trial showed no consistent CPU saving and a roughly 2% lower median summed RSS.
This is not evidence of a general browser-wide saving. Removing these services alone does not eliminate all
Chromium network traffic.

## Verification and CI

The native harness runs against the actual pinned engine, temporary profiles,
loopback origins and authenticated local proxies. See its
[commands and mode matrix](../../crates/superfik-browser/examples/native_smoke/README.md).
It checks native profile surfaces, nine proxy cases and the agent workflows
above. Workspace tests, doctests, Clippy and architecture lint complement those
native checks; compiling the app alone does not validate native behavior.

On 2026-10-31 the Mac acceptance run passed all eleven agent modes (including
vault fill and submitted-login capture), extended native profile checks and all
nine proxy scenarios against `.2`. The workspace suite passed 1,392 tests, with
17 intentionally skipped live integrations. Doctests, Clippy, architecture lint
and the Portuguese save-login snapshot also passed.

The public engine repository hosts its source patches and compiled release.
App CI reuses the pinned artifact. Chromium compilation is needed only for
engine changes; Rust agent, Settings and CEF adapter changes compile the app.
CI packaging is ad hoc and does not use signing/notarization credentials.

The check job also sets `SUPERFIK_ADHOC=1`: native test bundles are signed ad
hoc, without a personal certificate, provisioning profile or developer
Keychain entitlements. Development falls back to this mode when the identity
is unavailable. Provisioned passkey groups require the normal developer signer.

Acceptance covers the controlled cases listed above, not every site's login
provider or bot detection. Non-user-gesture popup chains, arbitrary filesystem
uploads and automatic consent are intentionally unsupported.
