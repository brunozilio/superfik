# Browser laboratory profiles

## Scope and decisions already made

Manage browser profiles in Settings → Browser, alongside the existing login
controls. Do not add an engine selector or an active-engine indicator. The
Superfik engine is the selected engine for development and CI.

A profile is chosen manually for a conversation and remains stable across
launches. Actual platform values remain the default. Profile settings must be
implemented in native Chromium/CEF code, without JavaScript API replacements.
Do not derive profile values from GeoIP or rotate them automatically.

The initial native engine already supports per-context CPU and device-memory
values. This delivery extends that model to GPU identification, canvas, audio,
fonts, screen, WebRTC and HTTP(S) proxy configuration.

## Current implementation

- Delivered in app PR #7 with the published `cef-154.0.34-superfik.2` engine.
- Settings includes a persistent named profile library and explicit conversation
  assignment, validation, restore-real-values, delete and pending-restart state.
- The profile library takes precedence over legacy `superfik-identity.json`;
  explicit actual-value assignments cannot reactivate a legacy experiment.
- Renderer processes receive immutable values from their own BrowserContext.
  CPU/memory acceptance covers documents, frames, dedicated workers and
  negotiated device-memory headers. Private contexts retain actual values.
- A changed profile in an existing process currently requires a restart. The
  host refuses silently mixing old and new values in a live context.
- Native integration uses the vendored welding adapter. Proxy configuration is
  applied before navigation; passwords are stored in Keychain, with redacted
  diagnostics and context/host/port-scoped authentication.

## Settings and persistence

Provide a named profile library with create, edit, save, restore-real-values
and delete actions. Keep the current conversation's assignment explicit.
Deleting an assigned profile must not silently change a running browser.
Show whether saved changes require restarting before they can take effect.

Persist ordinary profile data separately from credentials. Store proxy
passwords in the system Keychain; retain only a credential reference in profile
data. Never put the password in renderer command-line arguments, engine
manifests or browser identity JSON. Configuration and persistence errors must
be visible in the editor without discarding the draft.

## Delivered native coverage

| Surface | Native behavior and acceptance scope |
| --- | --- |
| CPU/memory | Reuse the native implementation; preserve validation and header agreement. |
| GPU | Configure exposed WebGL and WebGPU identity together. Actual supported features and device execution still come from the real adapter. |
| Canvas | Apply the selected readback policy to 2D, WebGL and image exports, including OffscreenCanvas/worker paths. Do not bypass origin-clean checks. |
| Audio | Apply the selected policy to offline audio results and their channel reads. Preserve normal API lifetime and error behavior. |
| Fonts | Restrict local font access through native font matching and enumeration. Keep web fonts distinct from local font exposure and retain a usable fallback. |
| Screen | Configure logical screen metrics and device scale coherently with native offscreen rendering, CSS queries and pointer coordinates. |
| WebRTC | Offer native network policies; explicitly constrain direct UDP when a proxy profile requires it. Verify emitted ICE candidates rather than only checking a preference. |
| Proxy | Apply fixed HTTP(S) proxy settings before the first request in the context, including workers. Route authentication only to that context's configured proxy. Fail closed when the proxy or its authentication fails. |

Preserve existing cookies and storage when saving profiles. Do not change
security checks, add JavaScript shims, or introduce background tab suspension,
FPS limits or timer throttling as part of this work.

## Implementation sequence (completed)

1. Confirm canvas/audio policy and the acceptance boundaries below.
2. Add the validated domain model and profile persistence/credential seam.
3. Add the Settings editor and explicit conversation assignment through the
   existing reducer/effect/backend architecture; translate all UI strings.
4. Extend native per-context preferences and renderer transport, then implement
   the surfaces as separately reviewable native patches. New native options
   must fail clearly against an older engine instead of being ignored.
5. Build the updated engine locally and run isolated native acceptance. Reuse
   the source/build cache while preserving the existing provenance checks.
6. Package and publish a new candidate after review; update its consumer pin
   and enable it locally/CI only after the candidate has passed acceptance.

The accepted candidate was published as `.2` and pinned for development and
CI. Source changes alone do not update the binary; the final native acceptance
used the published artifact.

## Approved acceptance boundaries

1. User-visible Settings behavior: create/save/select a profile and restore it
   after reopening the app. Validate errors and the pending-restart state.
2. BrowserHost and a real native engine: compare actual values and two distinct
   profiles in pages, frames and workers; verify same-profile stability across
   restarts and consistency between related APIs/headers. Confirm private
   contexts do not inherit experiments and capture visual/interaction checks.
3. Controlled local origins/proxies: verify HTTP(S), proxy authentication,
   worker requests and failed-proxy behavior; observe that failure does not
   generate a direct origin request. Verify WebRTC policy with ICE observations.

Baseline before this delivery: 1,119 Rust tests passed, 17 skipped; workspace
Clippy passed. The existing public engine's earlier acceptance does not count
as validation of these new surfaces.

## Canvas/audio decision

The approved policy is deterministic profile-seeded readback, with a stable
profile UUID. Actual values remain the default. Real native acceptance passed
for distinct profiles, restart stability and private/default isolation.
See `browser-profile-validation.md` for precision limits and
`browser-delivery.md` for the final delivery and repeatable commands.
