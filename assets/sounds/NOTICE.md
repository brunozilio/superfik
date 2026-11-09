# UI sound packs

Two packs with the same set of cues, so the app can switch between them
without any code change:

| Folder | Character |
|---|---|
| `piano/` | Soft piano notes (default). |
| `sine/` | Short sine tones; minimal and quiet. |

Files per pack: `button`, `select`, `tap_01..05`, `type_01..05`,
`swipe_01..05`, `toggle_on`, `toggle_off`, `transition_up`,
`transition_down`, `notification`, `caution`, `disabled`, `celebration`.
Mono, 44.1 kHz, 16-bit WAV.

Source: Material Design sound resources (`SND01_sine`, `SND02_piano`),
distributed under CC BY 4.0: attributed in `THIRD_PARTY_NOTICES.md`.

To add a pack: drop a folder with the same file names here, add a
`PackId` variant and an `include` line in `crates/superfik-sound/src/pack.rs`.
