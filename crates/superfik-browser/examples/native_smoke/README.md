# Native profile acceptance

Run against a validated custom CEF artifact, setting CEF_PATH for both building
and executing (the development bundler reads it at runtime):

```sh
CEF_PATH=/path/to/native-cef-artifact cargo run -p superfik-browser --example native_smoke
CEF_PATH=/path/to/native-cef-artifact SUPERFIK_EXTENDED_PROFILE_SMOKE=1 cargo run -p superfik-browser --example native_smoke
CEF_PATH=/path/to/native-cef-artifact SUPERFIK_PROXY_SMOKE=1 cargo run -p superfik-browser --example native_smoke
```

The test uses temporary profiles and a loopback HTTP fixture. It seeds profiles
in one child process, then starts a second process with two distinct hardware
identities. It checks page, srcdoc iframe and dedicated-worker values, both
device-memory client-hint headers, a default profile and a private context.
It does not read the user's application profile directory or imported cookies.

The test fails if any context, header or baseline disagrees. Artifact integrity
checks and a successful compilation alone do not imply this test passed.
Global macOS preferences are not changed: window restoration is disabled only
through the test child's launch arguments. The test reports observations and
automatically removes its temporary profile directory when the parent exits.

Extended mode also checks native canvas exports (including WebGL2 pixel buffers
and floating-point reads), offline audio, font filtering, WebGL/WebGPU identity,
screen metrics, WebRTC, explicit actual values and click coordinates at DPR 1/2.
Repeated child launches must retain the profile seed's results.

Proxy mode uses Python 3 and OpenSSL to create temporary local HTTP/TLS origins
and authenticated HTTP/TLS proxies. Nine cases check CONNECT, worker traffic,
credential isolation, unavailable proxies, invalid passwords, rejected TLS
certificates, direct fallback and WebRTC UDP traffic. Credentials are injected
test values; the harness does not access Keychain. The debug host can pin only
the generated certificate's SPKI, without changing system trust.

See `docs/specs/browser-profile-validation.md` for the supported surfaces and
precision limits. Run these modes sequentially because they share the example
application bundle.

Run the entire matrix with `bash scripts/check-browser-native.sh` and `CEF_PATH`
set. The app's CI runs this suite when the pinned-engine release is enabled;
it reuses the compiled engine and does not build Chromium.
Set `SUPERFIK_ADHOC=1` to reproduce CI signing without a personal certificate.
The test bundle's framework and helpers are signed, too; no provisioning
profile or developer Keychain entitlements are installed in this mode.

## Agent workflows

Set `SUPERFIK_AGENT_SMOKE=1` with the same `CEF_PATH` and command above. With no
additional flag, this checks semantic accessibility snapshots, stable refs,
closed shadow roots, native clicks, password-value omission and detached refs.
Run each additional flag separately, sequentially:

| Additional flag | Actual BrowserHost acceptance |
| --- | --- |
| `SUPERFIK_INTERACTION_SMOKE=1` | Cross-origin frame click, trusted replacement input, disabled/covered rejection, long snapshot pagination, navigation-invalidated refs. |
| `SUPERFIK_WAIT_SMOKE=1` | Delayed SPA text, explicit failed-condition timeout, awaited Promise evaluation. |
| `SUPERFIK_OAUTH_SMOKE=1` | Native opener, rendered popup tab, switching, postMessage, window.close and restoration. |
| `SUPERFIK_FILES_SMOKE=1` | File input/custom attach button, staging confinement, symlink rejection and repeated downloads without overwrite. |
| `SUPERFIK_DIALOG_SMOKE=1` | Explicit dismiss, accept and prompt text through native JavaScript dialogs. |
| `SUPERFIK_NAVIGATION_SMOKE=1` | An unfinished response returns an error after the 20-second navigation limit. |
| `SUPERFIK_COOKIE_SMOKE=1` | Cookies survive a process restart and stay isolated from another persistent profile and a private context. |
| `SUPERFIK_CLOSE_SMOKE=1` | Closing during profile startup answers the queued agent request with cancellation. |
| `SUPERFIK_FILL_SMOKE=1` | Local checkout: preserve existing vault fill while native snapshots and actions are enabled. |
| `SUPERFIK_CAPTURE_SMOKE=1` | Native typed submission reaches the host; secret Debug/snapshot output is redacted; raw agent fills require vault routing. |

These fixtures use disposable loopback origins and staging directories, without
reading the user's browser profiles or Keychain. Each child has a 75-second
process-group deadline. Keep `CEF_PATH` set at execution time, too.
