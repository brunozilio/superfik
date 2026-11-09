# Browser profile validation

The engine candidate is built locally; CI continues to consume published
artifacts. No JavaScript API replacements are used. JavaScript in the smoke
fixture only observes native APIs and exercises normal canvas/audio calls.

## Implemented controls

Settings → Browser has a named profile library, an editor and an explicit
assignment to the current conversation. Real values remain the default.
Profile seeds persist across launches. An explicit real-values selection also
supersedes legacy conversation-local identity files. Cookies and storage stay
in their existing conversation directories.

The editor supports CPU, device memory, WebGL/WebGPU identity, seeded canvas
and audio reads, a local font list, screen size/scale/depth, WebRTC policy and
HTTP(S) proxies. Profile changes require restarting the app before changing an
already-open context. Deleting an assigned profile requires unassignment first.

Passwords are masked in the editor and redacted in debug output. Closing or
canceling Settings discards the password draft. Saving validates required
credentials, writes passwords to Keychain and atomically replaces the profile
library; a failed file save attempts to restore the previous credential.
There is no engine selector/status row.

## Native behavior

- GPU overrides change exposed identifiers in WebGL and WebGPU. Actual GPU
  execution, supported features and limits continue to come from the adapter.
- Canvas experiments modify exported readbacks; displayed backing stores are
  untouched. Canonical RGB values use an 8-bit grid with seeded low bits;
  floating-point reads are converted back to their requested representation.
  This mode can reduce precision in HDR/readback workflows; use actual values
  when the experiment requires unmodified pixel data.
- Audio changes offline rendering results and analyser readbacks. Zero/silent
  and non-finite samples are preserved. It does not select/emulate an audio
  device or microphone.
- Font restrictions affect native local-font matching and enumeration. System,
  emoji and last-resort fallback remain available; downloaded web fonts retain
  their behavior.
- Screen settings use CEF's native screen information and the same scale for
  rendering and physical-to-CSS input conversion.
- WebRTC can retain system policy, disable direct UDP or reject peer connection
  creation. A configured proxy always disables non-proxied UDP.
- Proxies use fixed server rules without a DIRECT alternative and remove the
  implicit loopback bypass. Authentication is supplied only to the configured
  proxy host/port. Server authentication never receives proxy credentials.

## Acceptance

The isolated BrowserHost fixture compares a real/default context, private
context, two different profiles and explicit real values over an older identity
file. It checks pages, frames, dedicated workers, memory hints, WebGL/WebGPU,
canvas exports, local fonts, offline audio, screen metrics and WebRTC. Native
clicks must work at DPR 1 and 2. Repeated process launches must return the same
profile results.

The proxy fixture uses temporary loopback HTTP/TLS origins and authenticated
HTTP/TLS proxies. It covers HTTP and HTTPS destinations, CONNECT tunnels,
workers, failed proxies, wrong passwords, untrusted certificates and WebRTC
traffic. Origin/proxy/UDP counters detect direct fallback or credential leakage.

Only the debug fixture can trust its generated certificate's exact SPKI. It
does not install a system trust anchor or change normal app certificate policy;
an untrusted-proxy case verifies rejection without that fixture pin. Credentials
in this fixture are disposable and use an injected in-memory adapter. Tests do
not read or replace real browser cookies or Keychain entries.

```sh
export CEF_PATH=/path/to/validated/candidate
SUPERFIK_EXTENDED_PROFILE_SMOKE=1 cargo run -p superfik-browser --example native_smoke
SUPERFIK_PROXY_SMOKE=1 cargo run -p superfik-browser --example native_smoke
```

Broader live-site compatibility and the separate agent snapshot/wait/pop-up
improvements remain outside this profile delivery. Engine publication and app
consumer rollout follow review of the candidate.
