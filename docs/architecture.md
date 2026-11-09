# Architecture

Superfik is a Cargo workspace of small crates with one-way dependencies.
Business rules never depend on IO, and UI components never depend on
business rules.

```
superfik-app ──► superfik-client ──► superfik-ui ──► superfik-render ──► wgpu / cosmic-text
     │          (state, view)      └────────► superfik-motion
     ├──► superfik-i18n ─► superfik-core
     ├──► superfik-sound ─► rodio / cpal
     ├──► superfik-voice ─► sherpa-onnx (Nemotron, Kokoro) / rodio
     ├──► superfik-haptics ─► MultitouchSupport / AppKit
     ├──► superfik-dock ─► AppKit
     ├──► superfik-menu ─► AppKit
     ├──► superfik-unlock ─► LocalAuthentication (Touch ID)
     ├──► superfik-server ──► superfik-backend, superfik-identity
     ├──► superfik-backend ──► superfik-native ──► (provider APIs, MLX)
     │          ├────────────► superfik-engine ──► (claude CLI process, retiring)
     │          ├────────────► superfik-gateway ─► (MLX)
     │          ├────────────► superfik-workspace ─► (git, filesystem)
     │          └────────────► superfik-plugins
     └──► superfik-protocol ─► superfik-core   (everything speaks core)
```

| Crate | Responsibility |
|---|---|
| `superfik-core` | Domain model: turns, context, agents, engine events, ids, `Principal`. Pure. |
| `superfik-engine` | `AgentEngine` trait, `EngineRegistry`, shared locator for planned engines and "Soon" descriptors for Codex, Kiro, Copilot. The Claude Code executable adapter was removed. |
| `superfik-native` | Superfik's own engine (ADR 0015): the agent loop, its tools, the system prompt, sessions and the providers' APIs (`model`: Anthropic Messages, OpenAI Responses, Chat Completions for local models), HTTP behind `Http` and tested against recorded streams. |
| `superfik-gateway` | Local MLX runtime and shared transport/conversion utilities. The application calls MLX directly from the native engine; it no longer starts the CLI compatibility gateway. |
| `superfik-protocol` | Serialisable `ClientCommand` / `ServerEvent` in an `Envelope` carrying the `Principal`. |
| `superfik-backend` | `Backend` trait; `LocalBackend` runs commands in-process behind an `Authorizer`. |
| `superfik-workspace` | Git inspection and branch switching behind traits. |
| `superfik-plugins` | Plugin manifests (`superfik-plugin.json`), the embedded catalog, packages, the Claude Code plugin layout (`materialize`), per-account MCP configuration (`mcp_config`), `PluginBook`; skill and custom-agent discovery in Claude Code's layout (`claude_home`). |
| `superfik-channels` | Channels agents talk to people through (ADR 0012): the `Opener`/`Channel` seam, a `Recorder`, WhatsApp by QR through `whatsapp-rust` (feature `whatsapp`, on its own Tokio runtime), e-mail, and the official APIs (feature `official`: HTTP behind `Http`, webhook signatures). The rules (pace, ceilings, takeover) are in `superfik_core::channel`. `cargo run -p superfik-channels --example link` pairs a real number in the terminal. |
| `superfik-server` | A team's server: workers over the command handler, connections, the `Hub` fanning events out by `Recipient`, sign-in (`sign_in`), its settings (`settings`) and its command line (`cli`: `init`, `user`, `config`, `install`). Embedded in the app for local mode. |
| `superfik-identity` | A server's own users (ADR 0017): usernames, first-access codes, argon2id passwords, sign-in tokens, roles, throttling. Time is passed in; `FileAccounts` reads the file again when the command line changes it. |
| `superfik-unlock` | The system's unlock (Touch ID) behind the `Unlock` seam, for the app's lock. |
| `superfik-oauth` | The app's side of a browser sign-in (plugins, providers): PKCE and the loopback redirect. |
| `superfik-keychain` | Secrets in the system store (Keychain, Credential Manager), values of any size kept in chunks under Windows' cap. On macOS they live in the data protection keychain under the access group `F3BSQ3FZTF.superfik.credentials` (in every signed build's entitlements), so no build of the team asks to allow them; items of the file keychain move there when first read, and a process without the group (tests, bare or ad hoc binaries) keeps the file keychain (`migrate`). |
| `superfik-process` | Starting console tools the same way everywhere: no console window on Windows (`command`), and `Tree`, a process with everything it starts, ended together (Job Object on Windows, process group on Unix). |
| `superfik-private-file` | Files only the current user can read: mode `0600` on Unix, a protected DACL on Windows. |
| `superfik-update` | Superfik updating itself: the release manifest attached to the latest GitHub release, the archive's download, size, SHA-256 and Ed25519 checks, staging and the swap that relaunches it. |
| `superfik-motion` | Easing, springs, tweens, presence. Driven by explicit time; deterministic. |
| `superfik-render` | The GPU renderer: SDF goo surfaces, quads with procedural patterns, text, sprites. |
| `superfik-ui` | Design tokens, icons (Hugeicons, MIT, in `icons/`) and stateless components painting into a `Painter`. |
| `superfik-i18n` | Interface languages: `Language`, the typed `Text` catalog and `Strings`, one file per language. Pure. |
| `superfik-pages` | Browser cards' pages on the server: who owns each, the loop running CEF, GPU readback, streaming frames. |
| `superfik-frames` | Browser pages streamed from the server: damage by tiles, the `PageEncoder` seam (`JpegTiles`), tile decoding. Pure. |
| `superfik-sound` | UI sound cues: embedded, swappable packs; a pure soundboard; the speakers behind a `Player` trait. |
| `superfik-voice` | The voice agent: the model catalog (Nemotron checkpoints, Kokoro voices), `VoicePrefs`, the device's vocabulary, a reply's `Sentences`, Brazilian Portuguese phonemes (`g2p`), all pure; the device (microphone → Nemotron, Kokoro → speakers, model downloads) behind the `native` feature and the `VoiceDevice` trait. |
| `superfik-haptics` | Trackpad pulses: semantic `Haptic`s, a throttled facade, the trackpad (MultitouchSupport, AppKit fallback) behind an `Actuator` trait. |
| `superfik-menu` | The app menu: the Settings… item (AppKit) behind an `AppMenu` trait, with `Plain` and `Recorder` stand-ins. |
| `superfik-dock` | The Dock tile: an `Image` seam and the macOS application icon (AppKit) behind a `Tile` trait, with `Plain` and `Recorder` stand-ins. |
| `superfik-client` | The client the desktop and the web app share (ADR 0010): the state reducer, view composition and the snapshot scenarios. Pure; builds for wasm32. |
| `superfik-app` | The desktop shell: window, input, effects, snapshots, over `superfik-client`. |

## The app: state → view → effects

`state` and `view` live in `superfik-client`, so the desktop (`superfik-app`)
and the web app share them; `superfik-app` re-exports them as
`crate::state` and `crate::view`.

- `state::Session::apply(Action) -> Vec<Effect>` is a pure reducer. Every
  product rule (submitting, skills from `/` tokens, agent lifecycle, run
  events) is unit-tested there.
- `view` turns a session plus animation state (`Motions`) into a `Scene` and a
  `HitMap`. It never mutates the session.
- `input` (also in `superfik-client`) maps keys, the pointer and the wheel
  to actions (`controller`, `keys`, `pointer`), purely, for every shell.
- `app` executes effects (backend commands, native dialogs, settings) and
  feeds the device's input to `input`.

## Sound

Every action may make a sound. `state::sound` is the product rule: it
takes a `Trigger` (what the action was) and a `Probe` of the session before
and after it, and returns a `superfik_sound::Cue` (`Button`, `Select`,
`Tap`, `Type`, `Swipe`, `ToggleOn/Off`, `TransitionUp/Down`,
`Notification`, `Caution`, `Disabled`, `Celebration`). `Session::apply`
appends it as `Effect::Sound(cue)`; the reducer never touches audio.

Cues are voiced by a pack. All packs embed the same file set from
`assets/sounds/<pack>/`, so `PackId` (`piano`, default; `sine`) switches
the whole app's voice. `Soundboard` picks the clip (rotating through
`tap_01..05`-style variants) and is pure; `Speakers` (rodio) is the only
IO, behind `Player`, with `Silent` and a `Recorder` for tests. To add a
pack: a folder with the same file names, one `PackId` variant and one
`pack!` line.

## Voice

The voice agent: the user talks to the agent and hears it answer, with
every model running on this computer. The mic button in the composer,
or `/voice`, turns it on or off (`Action::Voice(VoiceAction::Toggle)`).

- **Listening.** NVIDIA Nemotron streaming recognition, through
  sherpa-onnx's int8 exports. `superfik_voice::Recognizer` is the
  checkpoint: `Nemotron35(chunk)` (`nvidia/nemotron-3.5-asr-streaming-0.6b`,
  June 2026, 40 locales, Brazilian Portuguese among the
  transcription-ready ones; the default, at 560 ms) or
  `NemotronEnglish(chunk)` (`nemotron-speech-streaming-en-0.6b`, English
  only; no longer offered: `Preferences::voice_prefs` always listens with
  Nemotron 3.5, keeping a saved chunk). The chunk (80, 160, 560, 1120 ms)
  trades latency for accuracy. The language is the interface's (`pt-BR`
  or `en-US`), the stream's `language` option; the English checkpoint
  takes none (`VoicePrefs::heard_language`). Endpoint rules end an utterance after
  1 s of silence; half a second of silence is fed before each one, or the
  encoder drops the first word.
- **Speaking.** Kokoro-82M (`kokoro-multi-lang-v1_0`, 24 kHz) through
  sherpa-onnx, voice `pm_santa` by default (`Voice`: Santa, Alex, Dora in
  Portuguese, Heart and Michael in English). Kokoro's Portuguese voices
  read espeak-ng's phonemes, but espeak-ng is GPL and sherpa-onnx 2 no
  longer bundles it, so `superfik_voice::g2p` spells Portuguese out
  itself: numbers and acronyms to words, then each word to IPA by rule
  (stress from the spelling, nasal vowels, reduced finals, `t`/`d` before
  `i`, the open `r`, `l` closing a syllable), sent as
  `phoneme_codepoints`. English voices read through the lexicon Kokoro
  ships with. `cargo run -p superfik-voice --features native --example
  talk -- roundtrip` speaks sentences and has Nemotron transcribe them
  back; `-- listen` prints what the microphone hears.
- **Turn-taking** (`state/voice.rs`, pure). Off → Preparing (the device
  fetches what `VoicePrefs` needs into `<app data>/models/voice`, about
  650 MB for a recognizer and 330 MB for Kokoro, then loads it) →
  Listening (what is heard fills the composer after its draft; a pause
  sends it with `submit`, like Enter) → Waiting → Speaking (each
  `TextDelta` of that conversation's run goes through `Sentences`, which
  drops code blocks, tables, link addresses and marks, and cuts at the end
  of each sentence, so the first is said while the rest streams in) →
  Listening again once the run ended and the device reports `Spoken`.
  Half duplex: the microphone is closed while the agent works and speaks,
  so it never hears itself. Cancelling the run hushes it. A change of a
  voice setting or of the interface's language while it is on prepares
  again. A failure (no microphone,
  a download) turns it off with `Notice::Voice`. A pause with nothing
  said is reported too (`Heard` empty and ended) and leaves the composer
  alone; it tells the reducer how long the user stayed silent.
- **Wake word** (`state/wake.rs`, `superfik_voice::wake`, pure). With
  `Preferences::wake` on (off by default: it keeps the microphone open),
  the microphone waits for the word ("Piratinha", editable) whenever no
  conversation is on: `VoicePhase::Watching` after `Prepare`
  (`Goal::Watch`), `VoiceCall::Watch { prefs, word }`. The device
  (`native/watch.rs`) runs the microphone through Silero's voice activity
  detector (`silero_vad.onnx`, 2 MB, fetched with the other models), so
  silence costs next to nothing, and transcribes each phrase it closes
  with the loaded Nemotron; `wake::find` looks for the word (case, accents
  and punctuation ignored, split in two pieces, one edit per eight
  letters) and reports `Woke { rest }`. The word alone starts listening
  with a chime (`Cue::Notification`); with words after it they go out as
  the prompt at once. A conversation the word started (`woken`) returns
  to watching after `motion::WAKE_IDLE` (20 s) of silence; turning the
  conversation off (mic button, `/voice`) also returns to watching. The
  mic button and `/voice` work the same with it off. The mic button shows
  a dot while watching (`MicState::Watching`). `talk -- wake` checks the
  word against Kokoro's voices, `talk -- watch` against the microphone,
  `talk -- watchfeed` runs Kokoro's audio at 48 kHz through the same
  detector. The shell logs every phase change (`voice phase`, with the
  action's variant only, never what was said).
- **Holding ⌘** (either one; macOS; `input::push_to_talk`, `state/push_to_talk.rs`,
  `shell/talk.rs`). Held alone for `motion::PUSH_TO_TALK_HOLD` (0.35 s) it
  opens the microphone (`VoiceAction::HoldTalk`, `Push::Held`): pauses only
  gather what was said. Letting go (`ReleaseTalk`) sends
  `VoiceCall::Finish`, so the device decodes what is left and reports it
  ended, and everything said goes out. Another key or a click while it is
  held is a shortcut: it never starts, and a talk already started is
  dropped (`DropTalk`), as is one whose window loses focus. One message:
  once the reply is said, the voice goes back to off or watching. A
  conversation already on is left alone.
- **Spoken prompts** (`superfik_core::spoken`). While the voice is on,
  a prompt carries speaking instructions ahead of the user's words
  (`for_speech`, a `<voice_mode>` block: transcription tolerance, short
  conversational replies, no markup the speech cannot say), so a spoken
  turn and a typed one each get the reply they need; the transcript shows
  the words alone. Its `Persona` names the agent after the wake word and
  has it call the user `Preferences::voice_address` ("Capitão" unless
  changed).
- **Device.** `VoiceDevice` (`call(VoiceCall)`, `poll() -> Vec<VoiceEvent>`)
  is the seam; `native::LocalVoice` runs a listening thread (rodio's
  microphone, downmixed, into the recognizer) and a speaking thread
  (Kokoro into a rodio `Player`; `Hush` clears it and drops what was
  queued), and wakes the loop after each report; `NoVoice` and `Recorder`
  stand in. The shell holds it in `EffectRunner` (`app::voice`;
  `SUPERFIK_VOICE=off` leaves it out) and polls it in `drain_backend`.
  The voice runs on the device even with an organization's server: audio
  never leaves the computer. `Platform::WEB` has no voice (no button, no
  Voice pane).
- **Settings › Voice** (`view/settings_screen/voice.rs`): a switch that
  offers the voice or not (`Preferences::voice_enabled`, on by default;
  off, the mic button is gone, `/voice` does nothing, a voice that was on
  stops, and the other choices wait), the wake word's switch and, while it
  is on, the word, then what the agent calls the user, each written in
  place (`rows::Control::Field`, `Session::voice_field_edit`,
  `state/voice_field.rs`: Enter, another field, a click away or closing
  Settings keeps it, Escape drops it, empty goes back to the default;
  `superfik_voice::short_text` keeps both inline), the response time (the chunk) and the voice, kept in
  `Preferences::voice` (`Session::offers_voice`). Scenarios `voice`
  (listening, the composer filling), `settings-voice` and
  `settings-voice-wake`.
- macOS asks for the microphone with `NSMicrophoneUsageDescription`; the
  signed release needs `com.apple.security.device.audio-input`.

## Haptics

Gestures are felt on a Force Touch trackpad. A `superfik_haptics::Haptic`
names what the hand should feel and maps to an AppKit pattern:

| Haptic | When | Pattern |
|---|---|---|
| `Level` | sliding the effort meter to the next level (not the press itself: that is the trackpad's own click) | LevelChange |

Detection is pure and tested where the gesture lives (the effort meter in
`input::pointer`). The shell plays them through `Haptics`, which drops pulses
closer than `motion::HAPTIC_GAP` so fast gestures never buzz. (`Lift`,
`Contact` and `Align` remain in the crate for gestures that move things;
nodes are no longer dragged.) `Trackpad` is the only IO: it strikes the trackpad's actuator
through Apple's private MultitouchSupport framework (loaded with `dlopen`;
AppKit's public patterns are too faint to notice mid-drag), with a
`Strike` per haptic (`Contact` firm, `Lift`/`Threshold` medium,
`Align`/`Level` light), and falls back to `NSHapticFeedbackManager` when
the framework is missing. `Still` and a `Recorder` serve tests;
`cargo run -p superfik-haptics --example pulse` plays each one. Haptics are gesture feedback, so the
reducer does not emit them. They are a setting (`Preferences::haptics`,
on by default); the shell follows it after every action.

## Platform

`Session::platform` (`state::Platform`) says what the client on screen
can do. `Platform::DESKTOP` can do everything. `Platform::WEB` has no
sound, haptics, Get Started, Touch ID, login import, native dialogs or
page input, and leaves the browser its own shortcuts. The shell sets it
at launch. The reducer never asks for what the platform lacks: no
`Effect::Sound`, no Get Started, no `ImportLogins`. The views hide it
too: `SettingsPane::offered` drops the Sound pane, and the Browser pane
keeps only the clearing row. `input::keys::for_platform` turns a shortcut
the browser keeps (`KeyCommand::kept_by_browser`: ⌘N ⌘W ⌘T ⌘L ⌘R ⌘[ ⌘]
⌘O ⌘, ⌘1–9 ⌘= ⌘- ⌘0) into `Ignore`; the same actions stay a click
away. Nothing below the shell uses `cfg` for this.

Windows is a first-class desktop (ADR 0013; plan, audit and checklist in
`docs/specs/windows.md`). It gets its own `Platform::WINDOWS`: Ctrl is
the primary modifier where macOS has ⌘, there are no haptics, no
system unlock yet (`superfik_unlock` has only Touch ID, so Settings does
not offer the lock: `Session::offers_lock`), and login import and page
input turn on as their Windows phases land. Small state lives in Roaming `%APPDATA%\Superfik`,
models, worktrees, browser profiles and logs in `%LOCALAPPDATA%\Superfik`.
CI runs the workspace on `windows-latest`; from the Mac,
`cargo xwin clippy --target x86_64-pc-windows-msvc` checks the target.

Linux gets `Platform::LINUX`, like Windows but with browser cards and
login import: Ctrl as the primary modifier, no haptics, no system unlock
before a kept sign-in; pages run in CEF (see Browser cards). Windows
has no browser cards yet (`Platform::pages` is off until CEF runs
there): Ctrl+T raises `Notice::NoWebPages` instead of a blank card, and
an agent's browser call is answered at once with an error.
Credentials go to the Secret Service (GNOME Keyring, KWallet) when it has
a default keyring; otherwise (a session signed in automatically never
gets GNOME's "Login" keyring, and creating one asks for a password, or no
Secret Service at all) to `$XDG_CONFIG_HOME/superfik/credentials.json`,
`0600`, like Chromium's `password-store=basic`, which then stays the
store (`superfik_keychain::file_store`); with no session bus, to
keyutils, which forgets them on restart (`superfik_keychain::store`;
every credential is made through `superfik_keychain::entry`, which
chooses once). State lives in
`$XDG_CONFIG_HOME/superfik`. The prebuilt ONNX Runtime needs GCC 14's
libstdc++ (Debian 13, Ubuntu 24.04 or newer). One ONNX Runtime serves
memory's embeddings and the voice: sherpa-onnx's archive brings its own,
which GNU ld refuses beside `ort`'s, so the vendored `sherpa-onnx-sys`
(`vendor/sherpa-onnx-sys/SUPERFIK.md`) leaves it out on Linux and links
`ort-sys`'s, reaching it through the versioned C API. The GPU is Vulkan, else
OpenGL through EGL (the window hands wgpu its display,
`GpuContext::new`). The window's Wayland app id and X11 class are
`superfik` (`app::window::LINUX_APP_ID`), the name of the desktop entry
(`assets/linux/superfik.desktop`) whose icon the desktop shows.
`scripts/bundle-linux.sh` builds a `.deb` and a `.tar.gz` (binary,
entry, icons); the release's `publish-linux` job attaches the x86-64
ones. CI runs the workspace on `ubuntu-24.04`; from the Mac, a
`rust:1-trixie` container does, and a desktop one (XFCE on Xvfb, over
VNC, with GNOME Keyring) runs the real app.

## Settings

`Session::preferences` (`state::preferences`) holds what the Settings
window edits: `sound` (on/off and the pack: piano, sine), `haptics` (on, off), `language` (English, Português) and `theme`
(system, light, dark). `Action::ChooseSetting` changes one field and returns
`Effect::Persist`, which re-points the speakers and sends them, with the
recent workspaces, to the server as `SaveSettings` (ADR 0010: the server
keeps each user's settings, `SettingsStore`, opaque JSON; there is no
settings file on the client and no environment variable overrides
them). At launch the shell asks `LoadSettings` and waits briefly for the
answer (`shell/user_settings.rs`), so the first frame has the right
language and theme; a later `Settings` (another server welcomed the app)
is applied the same way. The `settings.json` of earlier versions is
handed to the server once and removed.

Settings is a full-window screen, like the review: the shared
header (back to the canvas, the title), a column of sections at the left
and the chosen pane centred in what is left, its title and caption over
groups of settings drawn as cards (`components::FormCard`: title and
detail at the left, a `Switch` or a `Segmented` choice at the right).
`Session::settings` (`state/settings.rs`) says whether it is open and which
pane it shows (`SettingsPane::General`: language, theme and, where the
system can unlock, the app lock; `SettingsPane::Sound`: sounds, pack,
haptics; `Integrations` and `Vaults`: plugins, see Plugins; `Server`:
connecting to a team's server and, for its admins, its domain, Resend
key, users and governance, see Servers and users); the pane is kept while it is
closed. `Action::OpenSettings` comes from the gear at the sidebar's foot,
⌘, and the app menu's "Settings…" item; `CloseSettings` from the back
chip, Esc or ⌘W; `ShowSettingsPane` from a section. While it is open the
shell routes keys to `controller::settings_key` only (nothing types into
the hidden composer) and the wheel and pinch leave the canvas still. What
each pane lists is pure (`view/settings_screen/rows.rs`: groups of lines,
each control knowing what it sets); `view/settings_screen` paints it in
the overlay pass and registers its hits as
`Target::Settings`. Adding a field is a variant in `preferences.rs` plus
its line in `rows.rs`.

The app menu item lives in `superfik-menu`: `AppMenu` is the seam,
`MacMenu` inserts "Settings…" (⌘,) after "About" in the menu winit builds
and wakes the loop (`Wake::OpenSettings`) when chosen; `app/menu.rs`
retitles it when the language changes. The `settings` and
`settings-sound` scenarios snapshot the screen.

The theme resolves to an `Appearance` (light or dark):
`Session::appearance()` is `theme.resolve(system_appearance)`. The shell
reports the OS appearance with `Action::SystemAppearance`, at launch and on
`WindowEvent::ThemeChanged` while the theme is System. It also pins the window
chrome (`app::window::chrome`) to an explicit theme. Each frame,
`view::palette(session)` picks `colors::LIGHT` or `colors::DARK`, and that
palette goes to every `Painter::new`. Components read it through
`p.palette()`.

## Tooltips

A label shortened with "…" shows its whole text when the pointer rests on
it. `Painter::label_fit` (and `label_fit_for`, for text already cut, like a
path) notes every label it shortens as an `Elided` (rect after offset and
clip, whole text); hand-fitted labels call `note_elided`. The shell takes
each pass's notes (`take_elided`, canvas rects mapped through the camera)
into `view::tooltip::ElidedLabels`, which finds the topmost one under the
pointer not covered by a later pass's screen hits. `TooltipHover` waits
`motion::TOOLTIP_DELAY`, fades in over `HOVER`, and a click hides it until
the pointer reaches another label. `components::Tooltip` paints it on the
overlay pass, below the pointer, kept inside the window.

## Get Started

On first launch a screen covers the window and introduces the app
(`state/get_started.rs`, `view/get_started.rs`,
`components::GetStarted`). `Settings::onboarded` (in the user's settings)
says whether it was ever dismissed; the shell copies it to
`Session::onboarded` and, while it is false, dispatches
`Action::ShowGetStarted`. It waits under the lock screen when the app is
locked (`Session::shows_get_started`), which has the keys and clicks,
and opens once unlocked. Continue, Enter or Escape send
`Action::DismissGetStarted`, which hides it and, the first time, returns
`Effect::Persist` so it never opens again. While it shows, keys never
reach the composer and every pixel is a screen hit; Continue becomes a
hit only once it shows, at the end of the intro (Enter and Escape work
throughout). It is painted last in the overlay pass, opens over
`GET_STARTED_OPEN` and fades away over `GET_STARTED_CLOSE`. The opening
has a sound (`view::intro_score`): each beat of the choreography
(`Beat::cast_at`, `card_at`, `action_at`) is voiced by a cue of the current
pack — Notification for the greeting, a Tap per member of the cast, Swipe
as it leaves, a Type per card and Select as Continue lands. The shell
advances `IntroScore` with the elapsed time the view returns each frame,
plays the cue that frame passed (only the latest, after a long frame) and
rewinds it when the screen closes. Snapshot:
`--scenario get-started --at <seconds>` (about 2 for the greeting and
cast, 7 for the settled page).

## Language

Every string the user reads comes from `superfik-i18n`. `Strings` (built by
`Session::strings()` from `preferences.language`, cheap to copy) turns a
`Text` key, with typed parameters (`Text::Steps(3)`,
`Text::OpeningRepository(slug)`), into a sentence, and also translates
domain values from core: `activity`, `day` (Today, weekdays, dates),
`effort`, agent `role`/`status`/`summary`, `step_verb`, `engine_problem`.
Each language is one file implementing `Catalog` (`en.rs`, `pt_br.rs`), and
an exhaustive `match` means a missing translation does not compile.

- Core and the reducer keep facts, not sentences: `Session::notice` is a
  `state::Notice` (`Engine`, `BusySwitch`, `Opening(slug)`, `Raw(text)`…)
  translated when painted, so changing the language updates everything at
  once. Text from git, the backend or the model (`Raw`, replies, research
  titles, progress) is shown as it came.
- `superfik-ui` components know no language: labels arrive as props
  (`ComposerProps::research_label`, `Timeline::new_label`).
- Not translated on purpose: text sent to the model (`AgentRole::brief`,
  skill instructions), tool names (`Bash`, `Grep`, MCP tools), and names
  (Claude Code, Ultracode, the sound packs).
- At launch the language is the one saved in settings, else the first
  offered among the system's preferred
  locales (`sys-locale`), else English (`app::launch::initial_language`).
  Snapshots take `--lang`.

To add a language, add a `Language` variant (with its tag and its name in
itself, and a `from_locale` match), plus a file implementing `Catalog`
wired into `Strings::new`.

## Browser cards

A conversation can show one live web page beside the composer (⌘T / ⌘L;
⌘R reloads, ⌘[ ⌘] step through history). `superfik-browser` runs Chromium
through CEF in accelerated off-screen mode (`welding`): each page paints
into an IOSurface imported as a texture on the app's own wgpu device, so
it pans, zooms and composites like any other node — no web view.

On Linux the same host runs: the vendored `welding`'s macOS producer is
compiled there too, the paint differing only in what CEF hands over
(`accelerated_frame`: DMABUF planes, dup'ed and imported into Vulkan).
The app's device is opened for it (`superfik_browser::open_device` →
`GpuContext::opening`, external memory on Vulkan); where that fails, or
CEF has no GPU process (a software GPU, Xvfb), CEF paints a CPU bitmap
(`OnPaint`, `cpu-paint-fallback`) uploaded as the frame. CEF's loop
needs no timer there: with `external_message_pump` it runs its own GLib
loop, so `pump` does the work between winit's dispatches
(`cef::events`). Chromium takes SIGTERM, SIGINT and SIGHUP over as it starts and quits only its own loop, so the shell takes them back (`shell::quit_signals`: a pipe, then `Wake::Quit`). Keys carry XKB keycodes (`cef::native_keys`). CEF's
files (`libcef.so`, its `.pak`s, `icudtl.dat`, locales) sit beside the
executable: the build copies them there, the binary finds `libcef.so`
through its `$ORIGIN` runpath (`superfik-app`'s `build.rs`), and the
package installs both under `/usr/lib/superfik` with `/usr/bin/superfik`
a link. Subprocesses are the executable itself (`helper::run_if_helper`).
CEF needs a display even off screen. `cargo run -p superfik-browser
--example page_probe -- <url> <out.png>` opens one page without a
window and saves its first settled frame.

- `state::browser` is the product rule: one `BrowserCard` per
  conversation, its address bar (`TextEdit`), focus (address or page) and
  what the page last reported. It drives the page with
  `Effect::Browser(superfik_browser::Call)`; pages answer with
  `Action::Page(id, PageEvent)`. Each conversation browses in its own
  persistent profile (`Profile::Persistent(conversation id)`), so cookies
  and logins never mix.
- `BrowserHost` is the seam (`Recorder` for tests). `app::pages` owns the
  host, shows each page's newest frame (`Renderer::show_texture`) and keeps
  it rendering at its painted size × the device scale. `shell::page_input`
  forwards pointer, wheel and keys over the page; while the page has the
  keys the app keeps only its own shortcuts (`controller::app_owns_key`).
  ⌘C ⌘X ⌘V ⌘A ⌘Z ⌘⇧Z become `EditCommand`s run in the page (a windowless
  page never sees the Edit menu), through the system clipboard. The canvas
  glides (zooming out if it must) to bring a new card into view.
- The incognito button reopens the page in a profile kept in memory only
  (`Profile::Ephemeral`), and back.
- **Pages on the server** (ADR 0010). The page's vocabulary is pure,
  in `superfik_core::page`: its input, `Profile`, `PageCursor`, the
  `PageCall`s a client sends as `ClientCommand::Page`, the
  `PageReport`s it hears as `ServerEvent::Page` (a `PageEvent` without
  sign-ins and passkeys, which stay on the server) and the `PageFrame`s
  it receives: the rectangles that changed, each a JPEG tile
  (`superfik-frames`). The backend hands calls to
  `LocalServices::pages` (`PageService`; `NoPages` fails every open).
  The desktop in local mode keeps its own pages, as below.
  `superfik-server` runs them through `superfik-pages`: `ServerPages` is
  the service, `PageLoop` runs the usual `BrowserHost` (CEF) on the main
  thread while serving moves to another (`browser_pages`; on macOS the
  binary relaunches from its own `Superfik Server.app`, CEF's helpers
  named after it; on Linux CEF's files sit beside it, as in the image
  `deploy/Dockerfile` lays out, and with no display Chromium draws with
  Ozone's headless platform, `services::switches`; `SUPERFIK_PAGES=off`
  turns it off, other systems have none).
  `Owners` lets only the principal that opened a page drive it and keeps
  each member's persistent profiles apart (`profile_of`). Each round the
  loop sends a page's reports to its owner and, when it painted (at most
  every `FRAME_GAP`), draws its texture into one of ours on a headless
  GPU (`Gpu::read`), maps it and sends what changed (`JpegTiles`);
  `PageCall::Refresh` asks for the whole page again.
  The web client drives them (`Platform::WEB` has `page_input`):
  `superfik_client::pages` sizes pages for both shells (`PageSizes`) and
  turns the reducer's `Effect::Browser` calls into commands
  (`RemotePages`, which also keeps each page's cursor and asks for every
  page again when the link is restored). `WebClient` decodes frames into
  `Io::PaintPage`; the page writes each tile into that page's texture
  (`streamed.rs`) and shows it as the card's image. Pointer and wheel over
  a page, and keys while it has the keyboard (`dom_keys::page_key`: the
  DOM's `code` gives Chromium its key code), go to it as `PageInput`; ⌘C,
  ⌘X, ⌘Z run as edit commands and what the page copies reaches the
  clipboard. Agents drive it through the same tools: the reducer's
  `Call::Agent` travels like any call and the answer comes back as a
  report.
- **Agents drive the same page.** Every prompt run gets the
  `superfik-browser` MCP tools (`backend::browser`: a loopback server with
  a token per run, like the vault): navigate, back/forward/reload,
  snapshot (the page as text, with `[ref=N]` on what can be clicked or
  typed into), click, type, press a key, scroll, screenshot and evaluate.
  A call becomes `EngineEvent::Browse` for the client; the reducer sends it
  to the card of the conversation that owns the run (opening it if
  needed; an "Agent" badge shows while the run lasts), the page runs it
  (`superfik_browser::cef::agent`: a click on a ref first asks the page
  where it is; a click on a link or a submit waits for the load) and the
  answer returns as `ClientCommand::AnswerBrowse`, with its `Principal`.
  The page lives with the client, so a remote server's agents still drive
  the page the user sees.
- **Bringing logins over.** Settings › Browser (`SettingsPane::Browser`,
  `view/settings_screen/logins.rs`) lists the Chromium-family browsers
  found at launch (`import::BrowserKind`: Chrome, Dia, Arc, Brave, Edge,
  Chromium, Vivaldi), each with an Import button
  (`Action::ImportLogins` → `Effect::ImportLogins`). `app::logins` reads
  every cookie that browser keeps on a thread (`import::read_all`,
  `import::chromium`: AES-128-CBC, the key derived from its Keychain item,
  which macOS asks the user to allow; on Linux, from `~/.config` or a
  snap, `v11` values with the secret the browser keeps in the Secret
  Service and `v10` ones with Chromium's fixed password; `--example
  logins_probe` lists what it reads), sets them in every open page's
  profile and reloads it, and answers `Action::LoginsImported`. A good
  import is remembered (`Preferences::logins`) and what it read is kept
  beside the profiles (`app::login_seed`, `logins-seed.json`, `0600`): a
  persistent profile that does not exist yet takes those cookies as its
  page opens, so new sessions start signed in and each keeps its own
  profile from then on. The browser is read only when the user imports
  (so the Keychain never asks at launch); importing again renews the
  seed, clearing cookies forgets it. A page given cookies as it opens
  loads its address again, since its first load starts before they land.
  Private pages never take them.
- **Vault logins** (after the Bitwarden extension; plan in
  `docs/specs/vault-autofill.md`). The rules are pure, in
  `superfik_core::autofill`: which saved URIs belong to a page
  (`UriRule`: Domain by registrable domain via `psl`, Host, StartsWith,
  Exact, RegularExpression, Never) and which fields take the username and
  the password (`plan`). Once a web page loads and a vault is connected, the
  reducer (`state/autofill.rs`) sends `FindLogins`; the backend
  (`vault::Logins`, over every vault account the owner connected, unlocked
  sessions kept per owner) answers `LoginCandidates` (names, usernames).
  The user's lookups and fills reach the whole vault an account opens
  (`VaultProvider::logins`: `bw list items --url`), as the extension does,
  a login two accounts reach listed once; an agent's keep to the account's
  folder (`items`). A lookup that fails only logs: it runs on every load.
  While some belong to the page (`BrowserCard::logins`), a key shows in
  the toolbar (`BrowserPart::Logins`, left of private); it opens
  `PopoverKind::Logins`, a menu growing down out of the key (scenario
  `browser-autofill`). On an expanded card, where the menu cannot show,
  the key fills the first login. A page that moves on without loading
  (Google's identifier → password step) asks again; ⌘\ on a page with no
  saved login says so (`Notice::NoSavedLogin`).
  `Action::FillLogin(n)` (a row, or ⌘\ for the first) sends `FillLogin`; the backend
  checks the login still belongs to the page and answers `LoginSecret`,
  which the shell routes straight to the page (`app::login_fill`) as
  `Call::FillLogin`: it never reaches the session, and `LoginFill`'s
  `Debug` hides it. The page (`cef/fill.rs`) runs the read script
  (`superfik_browser::autofill`), plans, and runs the fill script only if
  the origin and path are still the ones chosen; values go in through the
  input's own setter between click, focus, key, `input` and `change`
  events. It reports `PageEvent::LoginFilled(FillOutcome)`: Filled, Absent
  (notice) or Denied (notice). Frames: see below.
  Agents sign in by name with `browser_fill_login { item }`
  (`BrowserOp::FillLogin`). The reducer (`agent_vault_op`) takes it
  before the page: the login must be among the page's candidates and in a
  vault account the session picked; it sends `FillLogin { run }`, and the
  backend (`sign_in.rs`, on a thread) asks the user through the vault's
  approvals (`Vault::approve`, "GitHub → sign in on github.com") with only
  the run's granted accounts. The outcome (or `LoginFailed`) answers the
  agent instead of raising a notice. Once a login is filled on a page
  (`BrowserCard::filled`), `browser_evaluate` and `browser_screenshot` are
  refused there until it moves on; snapshots already hide password values.
  Every page turns on the DevTools protocol (`devtools_protocol`;
  `superfik_browser::devtools`, `cef/watch.rs`). Fills go through it:
  `Page.getFrameTree`, then the top frame and every same-site (or
  equivalent) frame are read in our isolated world (`WORLD`, so page
  scripts cannot see or patch ours) and the frame holding the focus, else
  the top one, is filled (`cef/fill.rs`); cross-site iframes, which run in
  another process, are not reached. Equivalent domains
  (`autofill::equivalent`: google.com/youtube.com, the Amazon and
  Microsoft families…) count as the same site under the Domain rule.
  The backend syncs a kept `bw` session every `SYNC_EVERY` (2 min) so
  logins saved elsewhere show up.
  **Fill on load** (`Preferences::fill_on_load`, Settings › Browser, on by
  default; `state/fill_on_load.rs`): when a page's logins arrive, the
  session on screen fills over HTTPS, once per address, the page's only
  login or the one last filled on that site (`LastLogins`), and says
  nothing if the page has no form.
  **Saving sign-ins** (`capture.rs`, `state/save_login.rs`): a script in
  our world on every document reports a sent form's address, username and
  password through a binding only that world has (`Runtime.bindingCalled`)
  as `PageEvent::LoginSubmitted`. `app::login_fill::Submissions` keeps the
  password and the session gets the rest; unless the page's logins already
  have that username, the card offers it (`PopoverKind::SaveLogin` under
  the key: each vault account, then Not now). `Effect::SaveLogin` becomes
  `ClientCommand::SaveLogin` in the shell with the kept password; the
  backend creates the item in the account's folder (`bw create item`, the
  item on standard input) and answers `LoginSaved`. Scenario
  `browser-save-login`.
- **Passkeys** (`docs/specs/passkeys.md`). A script in the page's own world
  (`superfik_browser::passkey`) wraps `navigator.credentials.get`; a
  modal `publicKey` request reaches the shell through a DevTools binding
  it hides, and `cef/passkeys.rs` takes the origin from the execution
  context (never from the script), emitting
  `PageEvent::PasskeyRequested`. The reducer (`state/passkey.rs`) sends
  `FindPasskeys`; the backend reads every vault's `fido2Credentials`
  (`VaultProvider::passkeys`) and answers `PasskeyCandidates` without
  keys. They list under the card's key (`PopoverKind::Passkeys`); the one
  picked sends `SignPasskey`, and the backend checks the relying party
  against the origin (`superfik_core::passkey::rp_id_allowed`) and signs
  ES256 (`vault/logins/passkeys.rs`): the private key never leaves it.
  `PasskeySigned` goes back as `Call::AnswerPasskey`, which resolves the
  page's promise with a `PublicKeyCredential`. No vault, no passkey, a
  failure or "Use another device" runs the page's original call
  (Chromium's Touch ID, phone, security key); closing the list refuses
  (`NotAllowedError`). A conditional request (the passkey a sign-in field
  offers) waits unasked: its passkeys join the key's logins list, and the
  page's `AbortSignal` withdraws it. `create` lists the vault accounts
  ("Save passkey to …"); `CreatePasskey` makes a P-256 key in the backend
  (`vault/logins/passkey_create.rs`), refuses an id the page excludes, and
  keeps it on the account's login for the site or a new one
  (`bitwarden_passkeys::keep_passkey`, through `bw`'s stdin), answering a
  `none` attestation; a page without ES256 goes to Chromium. Native acceptance:
  `SUPERFIK_PASSKEY_SMOKE=1`. Chromium's own Touch ID passkeys rely on the
  bundled framework's Keychain group rewrite (see below).
- CEF drains the application's event queue while it works, which must not
  happen inside a winit callback (winit panics on the replayed events) nor
  while winit has no handler set (it drops them). Its work runs from an
  `NSTimer` in the run loop's common modes (`cef::events::WorkTimer`),
  which fires while winit waits with its handler set, as cefclient does;
  the shell pumps winit (`pump_app_events`) and collects page reports
  between dispatches. CEF starts (without working) before winit's loop.
- The expand button (Esc collapses it) shows the card over the whole
  window (`view::browser_overlay`, overlay pass, above a scrim);
  `HitMap::expanded_page` then takes the page's pointer input in window
  coordinates, and the canvas stays still under the wheel and pinch. The
  card grows from its place and shrinks back (`Motions::expanded_browser`);
  the arrows turn with it (`components::browser_glyphs`).
- Frames (`app::page_frames`): while a page resizes Chromium hands over
  stretched frames, which are skipped (`settled`); a frame of a new size
  replaces the old one, which fades out over it (`PAGE_CROSSFADE`). Frames
  are drawn scaled evenly to the page's width, never stretched.
- The page's cursor (`PageEvent::Cursor`, from welding's
  `poll_cursor_shape`) is kept by `Pages` and shown while the pointer is
  over the page.
- macOS runs CEF only from an `.app` with five helper bundles named after
  the executable. A bare `cargo run` binary lays out
  `target/<profile>/Superfik.app` beside itself (APFS clones of the binary
  and of the downloaded framework, never a link out of the bundle: Chromium
  checks its own signature), signs it with the Developer ID when the
  keychain has it (one launch at a time, behind `Superfik.app.lock`) and
  runs it in its place, responsible for itself
  (`bundle::relaunch`: spawned with responsibility disclaimed, so macOS
  reads Bluetooth consent from Superfik's `Info.plist`, not the
  terminal's) (`superfik_browser::bundle`). Touch ID passkeys: CEF is
  built without a team, so its passkey store asks for the keychain group
  `.org.chromium.Chromium.webauthn`, which no profile can grant; every
  bundled copy of the framework has that constant replaced by
  `F3BSQ3FZTF.superfik.webauthn.v1` (same length, `bundle::passkeys`), the
  group the entitlements list. Helpers re-enter `main`, which hands them
  to CEF first (`helper::run_if_helper`). `scripts/bundle-macos.sh` copies
  them into the release app (`xtask cef-bundle`) and signs inside out, the
  helpers with `assets/macos/helper-entitlements.plist` (JIT for V8).
  Building needs `cmake` and `ninja` (CEF's wrapper library).
  `SUPERFIK_BROWSER=<address>` opens a card on launch.

## Engines

`AgentEngine::start` receives a `PromptRequest` and emits `EngineEvent`s to an
`EventSink`; exactly one terminal event (`Completed`, `Failed`, `Cancelled`)
ends a run. Recognised problems (CLI missing, not logged in, resumed session
gone) arrive first as `EngineEvent::Diagnosed(EngineProblem)`; the reducer
turns them into the notice and, for a lost session, starts the next message
fresh.

**Superfik's own engine** (ADR 0015, `superfik-native`,
`EngineKind::Native`), registered first. No CLI runs: the agent loop,
its tools and the providers' APIs are in process, behind `ModelApi`:
`anthropic::Messages`, `openai::Responses` and `chat::Chat` (Chat
Completions, for local servers: thinking from `reasoning`, or from
`<think>` tags split even across chunks). `ModelOption::provider` says
which cloud provider or local runtime serves the model. Provider plugins keep
multiple connections per owner. The native engine offers no models of its
own: `ListModels` asks every connected AI account's catalog (its plugin's
`/models`, or ChatGPT's `/codex/models`; `plugins::model_providers::ModelCatalog`,
all accounts at once, off the command loop) and tags each model with the
account that listed it (`ModelOption::account`), so two accounts of one
provider list their models apart; completed MLX downloads (Hugging Face
ids, `<org>/<name>`, fetched from Settings › AI › Local models) follow,
untagged. Nothing connected and nothing local lists nothing:
the picker says so and a prompt raises `Notice::NoModels`. A run uses the key
of its model's account (`Plugins::run_key`), else the session's account of
that provider, and supplies it as `RunCredentials::model` (never serialized);
`native::NativeApis` picks the API. A stale or foreign account is refused
instead of falling back to another. Local models run through
`MlxEndpoints`.
`cargo run -p superfik-backend --example native_local` runs one prompt
on a local model end to end. Sessions are kept by the engine
(`FileSessions`, `<local data>/native-sessions`).

**Provider accounts and native execution.** Settings → AI lists ChatGPT
Subscription, Claude Subscription, OpenAI API and Anthropic API. Browser OAuth
and API keys use the provider plugins, and native model requests go directly to
the selected provider. The Claude Code executable adapter, its run-scoped gateway
binding and its deployment wrapper were removed. The old serialized engine name
is accepted only as a compatibility alias for Native.

**Local models** (`superfik_gateway::mlx`, `superfik-backend` `models.rs`).
On Apple silicon `LocalServices::detect` creates `MlxRuntime`; NativeApis reaches
its endpoint directly. Models
live under `<local data>/models/mlx/<org>/<name>/` (a Hugging Face
id); `mlx::downloaded` offers the complete ones (a config, no
`.incomplete` file) and `ListModels` lists them after the engines' own,
as `ModelProvider::Local` models of the native engine. One model is held at a
time: the first request (or download) installs `mlx-lm` with `uv` into
`<local data>/mlx/runtime` if it is missing, on a Python `uv` keeps in
`<local data>/mlx/python` (`only-managed`, so nothing the user installs
breaks it). The system's `uv` is used when there is one; otherwise
`mlx::uv` downloads a pinned release from Astral once, checks its
SHA-256 and keeps it in `<local data>/mlx/tools`, so nothing needs
installing by hand. A download (`MlxRuntime::download`) reports
`Progress`: `Preparing` while installing, then `Fetching` with the bytes
in the model's folder against the size Hugging Face lists
(`repository_size`), looked at every half second while `hf download`
runs; the client shows it as `DownloadState::Preparing` / `Fetching`
under Settings › AI › Local models. Then it starts `mlx_lm.server` for
the model on a free loopback port (with the sampling of its
`generation_config.json`) and waits up to `READY_WAIT` for it; another
model stops it first, a dead one is started again, and a thread lets it
go after `IDLE` (15 min). The native Chat client asks the server for the model by its folder
(what `mlx_lm.server` knows it as). The server runs `Tethered`: under `sh`,
which kills it when a pipe the app holds closes, so a crash never
leaves a model in memory. Ids that are not plain relative paths are
refused. Fixtures from a real `mlx_lm.server` (Qwen3.8 27B) are in
`crates/superfik-gateway/tests/fixtures/`; the backend `native_local` example runs a prompt directly against that runtime.

The backend answers `ListModels` with `Models` and then `Engines`
(`Vec<EngineInfo>`): every engine with `installed` (its CLI was found) and
`implemented` (an adapter exists). The model picker lists each account
under its title (`Session::account_title`: "Work · Claude Subscription", the
provider alone for an unnamed account, "Local models") with that account's
models under it (`ModelRow::Account`); picking one picks the account too, and a
kept session remembers both (`SessionRecord::model_account`, waiting in
`Conversation::wanted_model` until the list offers it). The shells start with
no model (`Session::launching`). Engines without an adapter show as one "Soon"
row after them and cannot be selected (`Session::is_model_selectable`). An implemented engine whose CLI is
missing stays selectable and raises a notice at startup.

### Native execution

NativeEngine owns the conversation loop, permissions and questions, tools,
subagents and background tasks. It persists engine session IDs without passing
`--resume` to another program. The worker enforces the configured server UID
for filesystem, shell and stdio MCP operations. Provider credentials remain in
the backend. See [native engine operation](native-engine-operation.md).

- **Built-in agents** (`tools/builtin_agents.rs`): `Explore` and `Plan`
  (read only: no Edit, Write or Agent, no instruction files),
  `general-purpose` (the default), `fork` (inherits the parent's
  conversation and model, `fork_history`; its report is only its own
  words) and `superfik`, the background-job agent whose closing
  `result:` / `needs input:` / `failed:` line `superfik_core::job` reads
  (routine firings get the same conventions, `Report::signal`). Every
  sub-agent gets `SHARED_NOTES`. A project or user agent of the same name
  replaces a built-in one.
- **Planning mode** (`text::PLAN_MODE`, in the turn reminder): understand
  with Explore agents, design with a Plan agent, review, then present
  Context, Approach, Critical files, Reuse and Verification.
- **Output styles** (`prompt/styles.rs`): Concise, Proactive, Explanatory,
  Learning, each with an optional turn reminder repeated every turn. A
  project's `outputStyle` wins; else the one picked in Settings › General
  (`Preferences::output_style`, sent as `PromptRequest::output_style`).
- **Compaction** asks for an `<analysis>` and a nine-section `<summary>`;
  only the summary is kept (`upkeep::summary_text`).
- **Side calls** (`chores.rs`, `SessionCommand::is_chore`): `Title` (from
  the first prompt, no session needed), `Suggest` (the next prompt, after
  each reply), `Recap` (a session from an earlier launch shown again) and
  `Side` (`/btw <question>`, beside a running prompt), each one model turn
  without tools or MCP servers, answered with `EngineEvent::Chore`. The
  reducer keeps them in `Conversation::chores` (`state/chores.rs`), apart
  from the measurement's single place: the title replaces the one cut from
  the prompt unless the user renamed it, the suggestion is the composer's
  grey text that Tab takes, the recap and the answer are notices.

### Adding an adapter (Codex, Kiro, Copilot…)

1. Implement `AgentEngine` (`kind`, `models`, `is_installed`, `start`) with
   cancellation and event delivery. Put external I/O behind testable seams;
   pure parsers and fixtures should verify any new transport.
2. Register it in `LocalServices::detect`
   (`EngineRegistry::new().with(Arc::new(MyEngine::new(...)))`). A registered
   kind automatically replaces its "Soon" entry from
   `PlannedEngine::detect_all`, and its models appear in the picker.
3. Capture small real fixtures and test the parser against them.
4. Sub-agents the engine starts on its own: emit `AgentSpawned` (index in
   spawn order, agent type, task, full prompt), then `AgentUpdate`s for the
   card's progress and `AgentEvent { index, event }` wrapping the agent's
   own `ToolStarted` / `ToolFinished` / `TextDelta`. The reducer folds those
   into the card's `SubAgent::transcript`, which the agent session sheet
   shows; they never reach the main reply.

No UI, protocol or reducer change is needed. The native engine will
implement the same trait by calling provider APIs directly.

## Sessions

A workspace holds any number of conversations (the UI calls them
sessions). `state::Conversation` owns everything one conversation needs —
turns, the run in flight, the engine session to resume, the composer and
the context attached to the next prompt (attached repositories, skills, references,
research, agents, model, effort). `Session` keeps the workspace
(`root`, `snapshot`, available skills and agents) and the environment
(models, engines, recents, popover, notice) plus `conversations` and
`active`, the one on the canvas.

- Backend events carry a `RunId`; the reducer routes each to the
  conversation that owns the run, so sessions stream in the background
  while another is shown. `Session::is_running` is about the active one,
  `any_running` about all of them (branch switches wait for all).
- `NewConversation` (⌘N, or the timeline's "New session" row) reuses the
  untouched conversation if there is one; a conversation gets its title
  (`superfik_core::title_from_prompt`) and start time on its first prompt.
- `Session::timeline` groups conversations by local day
  (`superfik_core::DayGroup`) using `WallClock`, which the shell sets at
  launch so the reducer never reads the clock.
- Leaving the workspace cancels every run first.
- ⌃Tab / ⌃⇧Tab (`Action::StepConversation(Toward)`) show the session
  below / above the active one in timeline order (`Session::neighbour`:
  folded days included, archived ones skipped, wrapping around at the
  ends); a lone session answers with the "disabled" sound.
- Switching sessions keeps the canvas of the one left — settled node
  offsets and the camera — in `view::placements::Placements` (shell-side
  view state, keyed by `ConversationId`) and puts it back on return.
  `app::canvas_store` writes them per workspace to
  `<app data>/canvas/<project>.json` on every switch, before another
  workspace opens and when the app exits; it is local view state, so it
  never goes through the backend.
- Sessions survive a restart. `superfik_core::SessionRecord` is what is
  kept of a conversation (title, start, turns, engine session, model id,
  effort, archived, repositories, pull request, references, agents,
  research). After every action `Session::apply` compares a cheap
  fingerprint of each started conversation (`state/history.rs`, blind to
  streaming text) with the one before and emits `Effect::KeepSession` for
  those that changed; the shell sends it as `ClientCommand::SaveSession`.
  Opening a workspace sends `LoadSessions`; the backend's `SessionStore`
  (`FileSessionStore`: one JSON file per session under
  `<app data>/sessions/<owner>/<project>/`) answers with
  `ServerEvent::Sessions`, whose records join the timeline
  (`SessionRecord::settled` turns a reply cut off by quitting into a
  cancelled one). The fresh session stays on the canvas.
- A conversation can work in more than one repository. The workspace's
  repository is the primary one (the engine's `cwd`, branch row, skills,
  session continuity); `Conversation::repositories` holds the others,
  attached from the Repository node (recents or a native dialog). The
  backend describes each with `InspectRepository` → `ServerEvent::Repository`
  (git only), the prompt lists them, and the Claude Code adapter passes
  their roots as `--add-dir`.
- The Repository pickers list the GitHub account signed in with `gh`
  (`ListGitHubRepositories` → `ServerEvent::GitHubRepositories`, asked at
  launch and whenever a picker opens; a signed-out `gh` shows a hint).
  Choosing one sends `LocateRepository { slug, known, clone_root }`: the
  backend finds a checkout among the recents, then under the clone root
  (`settings.clone_root`, default `~/Superfik`), else runs `gh repo clone`
  there, and answers `RepositoryLocated`, which opens or attaches it.
- Pull requests: the Repository node's "Pull requests" row asks
  `ListPullRequests` (`gh pr list`, open ones) each time its picker opens;
  choosing one sends `CheckoutPullRequest` (`gh pr checkout`, answered with a
  fresh snapshot) and sets `Conversation::pull_request`, which adds the Pull
  request node (removable; the branch stays).
- Opening a pull request always goes through the sheet
  (`Session::pr_composer`, `view/pr_sheet.rs`): the user fills it, or "Write
  with agent" runs a prompt with a `PullRequestDraft` handoff whose proposal
  fills it; `ConfirmPullRequest` is the only path to `CreatePullRequest`
  (`git push -u origin HEAD`, then `gh pr create`, then `gh pr view`).
- Handoffs (`superfik_core::handoff`): structured results an agent returns
  through a JSON file. The backend assigns the file per run
  (`handler::handoff_path`), `PromptRequest::compose` tells the agent to
  write it, and the `RunSink` reads, parses and deletes it just before a
  successful `Completed`, emitting the matching event
  (`PullRequestProposed`). The stream parser never sees it.
- Review (`state/review.rs`, `view/review/`): clicking the Pull request node
  opens a full-window screen over the canvas area (the sidebar stays). The
  backend answers `LoadPullRequest` with `PullRequestDetail` (`gh pr view`,
  `gh pr diff --patch` parsed by `superfik_core::diff`, review threads by
  GraphQL). Lines are selected on the diff (`DiffView`, stacked or split);
  comments are drafts until the publish sheet sends them with the verdict
  (`SubmitReview` → `gh api …/reviews --input`); published threads resolve
  through `ResolveThread`. "Ask agent" seeds the composer with the selected
  lines and returns to the canvas. Drafts survive closing the screen.
- Agent review: "Review with agent" on the node runs a prompt with a
  `Review { number }` handoff; its JSON (`parse_review`) arrives as
  `ReviewDrafted`, whose comments join the drafts as pending (badge on the
  node, notice), to be edited, dropped or published like any other.
- Text: `TextStyle::mono()` selects the monospace family. `TextSystem::new`
  loads the first system face found in `SYSTEM_MONO` (SF Mono/Menlo,
  DejaVu, Consolas). Without one it uses the bundled Fira Mono
  (`assets/fonts/FiraMono-Medium.ttf`, OFL). That is always the case on
  the web, which has no system fonts.
- CJK: Inter and the monospace faces have no Chinese, Japanese or Korean.
  `superfik_render::text::fallback` loads a face for a `Script` (`Han`,
  `Hangul`) the first time some text needs it, so text without CJK shapes
  exactly as before and loads nothing. cosmic-text then falls back to it
  glyph by glyph. The desktop (`SystemFaces`) takes the system's faces
  (PingFang or Hiragino and Apple SD Gothic Neo on macOS, Noto CJK on
  Linux, Microsoft YaHei, Yu Gothic and Malgun Gothic on Windows; else any
  installed face of those families, found through fontdb), skipping faces
  without `glyf`/`CFF` outlines (recent macOS keeps PingFang in Apple's
  `hvgl`, which swash cannot draw). The web (`NoFaces`) reports the script
  (`TextSystem::take_missing`), fetches Noto Sans CJK SC or KR
  (`superfik_web::fonts`: `fonts/` beside the bundle, else jsDelivr) and
  hands it to `TextSystem::add_face`, which drops the layouts shaped
  without it. Scenario `cjk`.

The sidebar (`view/sidebar.rs`, `components::timeline`) is painted in
window coordinates as a **second render pass** at the device scale
(`Renderer::render_passes`): the camera pans and zooms the canvas pass
only. It is as narrow as its titles need and opaque only as far down as
its rows go, so the canvas shows through everywhere else; the width it
took is what the canvas lays out beside on the next frame. The canvas
pans under it: nodes, the composer and the conversation fade the further
they go (`sidebar::beside`), so nothing collides with its rows, and the
pan stops when the content's right edge is `metrics::SIDEBAR_KEEP` beside
it (`Camera::fence`). Its rows
register as screen hits (`HitMap::add_screen`), tested before canvas
hits. Goo primitives have no clip, so the timeline culls rows outside
the window instead of clipping them. Double-click renames a session
inline; the archive glyph on a hovered row hides it.

## Reference viewer

Clicking a tile on the References node sets
`Conversation::expanded_reference`; the viewer (`view/viewer.rs`,
`components::ImageViewer`) shows that reference over the whole window. It
is painted in window coordinates as a **third render pass**, after the
sidebar, so its scrim dims everything. `Motions::sync_viewer` keeps a
`Presence` plus the tile's window rect (`HitMap::viewed_tile`, mapped
through the camera): the image grows from the tile to the largest fit
inside `metrics::VIEWER_MARGIN`, resolving from blur, and shrinks back to
wherever the tile is when it closes. The scrim, the close knob and Escape
all close it (`controller::escape` checks it before popovers); hits are
registered only while it is open or opening, so a closing viewer lets
clicks through.

## Visuals

Agents draw in their replies: SVG in a ` ```visual ` fence, shown inline
in the conversation, one SVG unit to one point (`visual::WIDTH`, 440,
the transcript column), in the theme on screen. No web view runs; the
same path serves the desktop and the web app.

- **Core** (`superfik_core::visual`, `Block::Visual`, pure). The block
  parser turns the fence into a visual (`complete` once it closes);
  `visual::frame` reads the view box, even mid-stream, and
  `visual::prompts` finds the parts with `onclick="sendPrompt('…')"`
  and what they cover (roxmltree; translations only).
- **Look** (`superfik_ui::components::visual`, `theme::visual`). `themed`
  sizes the root by its view box, replaces the design system's
  `var(--…)` and adds a stylesheet for the label (`t`, `ts`, `th`), `box`,
  `arr`, `leader` and `c-<ramp>` classes from the palette's
  `VisualTones` and the nine ramps (light: 50 fill, 600 stroke; dark: 800
  fill, 200 stroke). A visual still streaming holds its place with a
  shimmer.
- **Drawing** (`superfik_render::pictures`). `Painter::picture` hands the
  themed SVG to the renderer, which rasterizes it with resvg at the
  device scale (bundled Inter and Fira Mono, so it looks the same
  everywhere), keeps it by hash and size and releases it after
  `KEEP_FRAMES` unseen.
- **Clicks.** The transcript registers each part as
  `Target::VisualPrompt` (the main conversation only); the reducer
  (`state/visual_prompt.rs`) sends its text as a prompt, keeping the
  draft (`Session::send_text`, shared with "Try again").
- **Agent.** The native engine's prompt carries the essentials
  (`prompt/visuals/core.md`) whenever the run has `VisualGuide`, the tool
  that serves the detailed modules (`diagram`, `chart`, `art`). Static
  SVG only: no script, animation, hover or links. Scenarios `visual`,
  `visual-drawing`.

## Context window

The Context node (below the composer, at its right end) shows how full the
active conversation's engine session is and what fills it, and compacts it.

- `PromptRequest::command` (`superfik_core::SessionCommand`) asks the engine
  to work on the resumed session instead of sending a prompt:
  `MeasureContext` answers with `EngineEvent::ContextMeasured(ContextUsage)`,
  `Compact` with `EngineEvent::Compacted(Compaction)`. Claude Code runs them
  as the headless `/context` (a markdown report, no model cost) and
  `/compact` (a `compact_boundary` line); `parser/context.rs` reads both.
  Deferred tools are left out (they are not loaded); the autocompact buffer
  becomes `ContextUsage::reserved`.
- The reducer (`state/upkeep.rs`) keeps these runs in
  `Conversation::upkeep`, apart from `run`: they never touch the
  transcript. A completed reply, a finished compaction and another model of
  the same engine each start a measurement. A prompt sent while measuring
  cancels the measurement first; prompts wait while compacting. A failed
  measurement is silent; a failed compaction raises a notice.
- The node appears once a measurement exists or is under way. Its grid
  (`components::UsageGrid`) has one dot per percent of the window: shares
  in order, free dots, then rings for the reserved buffer.

## Memory

Agents remember a project between sessions. One scope: every session of a
project shares its memory, private to its owner (`Principal`). Memories
(`superfik_core::memory`) are **episodic** (what happened), **semantic**
(facts about the project or the user) or **procedural** (how to do things
here), with tags, the session that wrote them and who did (agent or user).
Ids are small per-project numbers so the agent can name them.

- **Store.** The backend owns it: `MemoryStore` (`FileMemoryStore`, one
  JSON `MemoryBook` per project under `<app data>/memory/<owner>/`, keyed by
  the repository root; `InMemoryStore` for tests). `Memories` serialises
  edits. `LoadMemory` / `EditMemory` answer with `ServerEvent::Memory`.
- **Runs.** Every prompt carries `PromptRequest::memory` (a `MemoryBrief`
  named after its session). The backend fills it: `recall` picks facts,
  procedures and the episodes the prompt activates, listed in the prompt
  of a fresh engine session only (a resumed one already has them), plus
  instructions to write `{remember, forget, revise}` to a temp file. On
  `Completed` the file is applied and `Memory { learned }` sent before the
  terminal event; other endings discard it.
- **Search.** Hybrid (`memory::search`): BM25 over words and tags (query
  words of 3+ letters match word prefixes), plus cosine similarity of
  embedding vectors when a model is loaded (only the `SEMANTIC_TOP` most
  similar above `SEMANTIC_FLOOR`), fused by reciprocal rank and spread half
  a step along `links` (shared tags). The same function picks what a prompt
  recalls and what the explorer's search lights, and serves the agent tool.
- **Embeddings.** `Embedder` in the backend; the real one runs a local
  multilingual model through fastembed/ONNX (feature `embeddings`, on by
  default), loaded on a thread the first time a vector is needed and
  downloaded into `<app data>/models` on first use.
  `SUPERFIK_MEMORY_MODEL=minilm` (default, ~260 MB, ~4 ms per query),
  `mpnet` (~1.1 GB, ~80 ms, better matches) or `off`. Each book keeps its
  vectors and the model that made them (never sent to clients); missing
  ones are filled in when a book is read or edited, and a model change
  re-embeds. Without a model, search is words only.
- **Live search.** Each keystroke sends `SearchMemory`; what is lit stays
  lit until the backend's `MemorySearch` answer arrives (answers come in
  the order sent, on the memory worker, which keeps only the latest
  pending search per project), so typing never blinks results off and on.
  Scores and links live in `MemoryState`, computed when memories or
  answers change, never per frame.
- **Agent tool.** The backend serves `memory_search` over MCP (streamable
  HTTP, JSON responses) on a loopback port (`memory::mcp`). Each run gets a
  bearer token bound to its owner and project, revoked when the run ends.
  With the tool, a fresh session recalls only a short index
  (`RecallBudget::WITH_TOOL`) and is told to search the rest on demand;
  sub-agents inherit the tool.
- **Optimising.** The explorer's Optimize button sends `OptimizeMemory`
  with the active model: one run whose prompt (`memory::optimize_prompt`)
  lists every memory and asks for merges, removals, kind fixes
  (`MemoryEdit::Reclassify`) and tighter wording, written to the usual
  edits file (`MemoryBrief::optimizing`: no recall, no search tool). The
  backend keeps the memory as it was before; `UndoMemory` restores it,
  until any other edit forgets that point. The run never touches a
  conversation (`MemoryState::optimizing` claims its events).
- **Claude Code.** Runs with a memory brief pass
  `--settings '{"autoMemoryEnabled":false}'`, replacing Claude Code's own
  auto memory (CLAUDE.md files still load: they are instructions), and,
  with the tool, `--mcp-config` (server `superfik-memory`) plus
  `--allowedTools mcp__superfik-memory__memory_search`.
- **Canvas.** The Memory node (left column, once a workspace is open)
  shows the graph alone. A click expands the explorer (`view/memory.rs`,
  overlay pass, grows from the node): on the left the large graph
  (navigable: two fingers pan, pinch or ⌘/⌃-scroll zoom at the pointer;
  `GraphView`, kept by the shell and reset on close) with the kinds' legend
  laid over its foot; on the right the search, the list it ranks (a selected
  memory is listed alone and greys the rest of the graph; edit and forget
  knobs, the edit changing text and kind in place as `Revise` and
  `Reclassify`), and a field to remember something by hand. Keys go
  to the focused memory field (`MemoryState::focus`); Enter in the search
  selects its best match; Escape leaves the draft, else closes the
  explorer and drops the search.

## Notes

Notes are what the user writes down for a project: sticky notes with a
title (the first line), text and checklist items (`- [ ] item` /
`- [x] item`), on coloured paper.

- **Owned by the project, linked by sessions.** A note
  (`superfik_core::note`) belongs to its project, private to its owner,
  like memory. A session does not own notes: `Conversation::notes`
  (kept in `SessionRecord::notes`) *links* them, so one note can serve
  several sessions or none. A linked note is on the session's canvas and
  in every prompt it sends (`PromptRequest::notes`, as it reads now, with
  its id); a loose note is project backlog until a session links it.
- **Store.** The backend owns them: `NoteStore` (`FileNoteStore`, one
  JSON `NoteBook` per project under `<app data>/notes/<owner>/`) behind
  `Notes`. `LoadNotes` / `EditNotes` answer with `ServerEvent::Notes`
  (the whole book, plus `by` run, `created` and `refused`). Edits
  (`NoteEdit`: Create, Revise, Check, Recolor, Delete) are applied by
  `NoteBook::apply`; a `Revise` carries the revision it was written
  against, so a draft over a note an agent changed is refused, not lost.
- **Reducer** (`state/notes.rs`, `state/note_draft.rs`). Notes load with
  the workspace. A note written in a session is created linked to it (the
  answer's `created` ids go to the session that asked, in order); a note
  an agent creates links to the session owning its run. Unlinking never
  deletes; emptying a note does.
- **Canvas.** The Notes node (left column, `view/nodes/notes.rs`,
  `components::StickyNote`) shows the linked notes; a box ticks its item,
  a click writes in the note in place (keys go to the draft, Enter adds a
  line and carries a checklist on, Escape or a click elsewhere saves), the
  knob takes it off the session; swatches at the foot of the note being
  written choose its paper (saved with the text as `Recolor`). `/notes`
  also lists the project's loose notes (a click links one). Scenarios:
  `notes`, `notes-edit`, `notes-pick`.
- **Composer.** The `/` picker offers the notes the session does not link
  yet (`Pick::Note`, in the Notes node, by `Note::slug`); a note named in
  the composer (`/release-checklist`) is highlighted and links to the
  session when the prompt is sent.
- **Agent tools.** Every prompt run gets the `superfik-notes` MCP server
  (`notes::mcp::NotesTools`, the loopback shape of the memory tool, a
  token bound to owner, project and run, revoked on the terminal event;
  `PluginBrief::notes`): `notes_list`, `notes_read {id}`,
  `notes_write {id?, body, paper?}` (no id creates) and
  `notes_check {id, item, done}` (items from 1). Each change is applied
  as the agent (`Author::Agent`) and published to the owner as
  `ServerEvent::Notes { by: Some(run) }`, so the canvas updates and a
  note the agent creates links to its session. Claude Code gets the
  server in `--mcp-config` and the tools in `--allowedTools`.

## Routines

Routines are agent runs started without a human prompt (ADR 0012): the
first step toward agents that operate a product after it ships.

- **Domain** (`superfik_core::routine`, pure, time passed in). A
  `Routine` has a name, a brief, a `Schedule` (`Every { minutes }`,
  `Daily`, `Weekly`, in the member's UTC offset), an `Autonomy` and a
  model. Its `RoutineBook` (per owner and project, like notes) applies
  `RoutineEdit`s (`Create`, `Revise`, `Enable`, `RunNow`, `Delete`,
  `Read`), says what is `due` (a routine that missed several firings fires
  once; a running firing holds back the next), and keeps a `Report` per
  firing, newest first (`MAX_REPORTS`). `settle` cancels firings a
  restart lost.
- **Autonomy → permission mode**: `Draft` → Plan (read only, proposes),
  `Bounded` → AcceptEdits, `Auto` → Bypass. A firing has no member to
  refuse it, so an organization's server holds a routine to its policy
  when it is written (`RoutineEdit::violation`: model and autonomy, in
  `member_commands`). No app counts a firing's cost either, so the
  backend asks `LocalServices::budget` (`Budget`; `Unbounded` on this
  computer's own server, `GovernedBudget` on an organization's): before
  a firing starts (a refusal ends its report as failed, before any
  worktree or run) and when it ends (its cost joins the owner's month,
  who hears `Spent`). `Routine::prompt` tells the agent no one is watching
  and to finish with a report.
- **Working apart.** A routine that may edit (`works_apart`) never
  touches the member's checkout: each firing gets a new branch
  (`Routine::branch`: `routine/<name>-<date>-<time>`, UTC) in a git
  worktree under `<app data>/worktrees/<project>/` (`superfik_workspace::
  Worktrees`, `git worktree add -b`). The request still names the project,
  so memory, notes and tools are the project's; only the engine runs in
  the worktree (`Trace::workdir`). The report keeps the branch, and
  "Continue in a session" names it. A worktree that cannot be made fails
  the firing before any run. Worktrees are left for the member to review
  and remove.
- **Accounts.** A routine carries the plugin accounts it may use
  (`Routine::connections`, sent as `PromptRequest::connections`), so a
  run reaches Sentry, Linear, GitHub or Stripe like a session does.
- **Webhooks.** `RoutineEdit::Webhook` gives a routine a `WebhookId`
  (`Routine::webhook`; turned off and on, a new one). The server answers
  `POST /hooks/<id>` (`superfik_server::hooks`): `CommandHandler::
  receive_webhook` finds the routine (`Routines::hooked`), and
  `routines::Webhooks` checks the bearer against the token kept in the
  `SecretStore` under that id (`WebhookToken::matches`, constant time), the
  size (`MAX_WEBHOOK_BYTES`) and the routine's calls a minute
  (`WebhookLimit`), then fires it with `Cause::Webhook(body)`: the body
  reaches the prompt fenced (`webhook::fence`), like channel messages. An
  unknown address and a wrong token are the same 404; 413 and 429 for the
  rest. The token never enters the book: the owner asks for it
  (`RevealWebhook` → `RoutineWebhook`), and the client copies a ready
  `curl` call straight to the clipboard (the form's Webhook card; the
  session keeps no token). Turning a webhook off forgets its token.
  Scenario `routines-webhook`.
- **Templates** (`routine::Template`): Production upkeep (errors become
  issues and small fixes on the branch; daily, Bounded), Release notes
  (merged pull requests become notes and a post; weekly, Draft) and
  Revenue digest (Stripe; weekly, Draft) and Customer support (answers
  WhatsApp as messages arrive; daily summary; Draft). Each fills a new
  routine's form with its brief, schedule, autonomy and the connected
  accounts of its plugins.
- **Answering messages.** A routine with `answers` also fires for each
  message one of its channel accounts receives that the agent should
  answer (`RoutineBook::listening`, `start_answer`): its schedule stays,
  the report keeps the conversation (`Report::exchange`), and a routine
  already answering a conversation is not started again for it.

## Channels

Agents talk to people outside the organization (ADR 0012). A channel is a
plugin capability: the manifest says `"channel": "whatsapp_web"` and
`"auth": { "kind": "qr" }`, and each account is a number paired by QR.

- **Rules** (`superfik_core::channel`, pure): a protocol-free `Message` (`Source`: the contact, the agent's
  own echo, or a member on the phone); `pace` (typing for 1 s + 40 ms a
  character up to 8 s, 2–6 s between sends, retries from 30 s doubling to
  10 min); `limits` (150 an hour, 800 a day, 50 new conversations a day,
  sends wait instead of failing); `Exchange::observe` (a member answering
  from the phone pauses the agent there for two hours; in a group only a
  mention or a reply to the number counts); `is_news` (history delivered
  after pairing wakes nobody); `ChannelBook` (each account's recent
  conversations and the drafts waiting for a member).
- **IO** (`superfik-channels`): `Opener`/`Channel`, WhatsApp through
  `whatsapp-rust` on its own Tokio runtime (session in SQLite under
  `<app data>/channel-sessions/<connection>/`).
- **Backend** (`channels/`): `Channels::sync` links an owner's channel
  accounts (after Connect, Disconnect and Uninstall, and at a real
  launch for the local owner) and unlinks removed ones. Links report
  `Inbound` through a queue to the `superfik-backend-channels` worker;
  `observe` updates the link (`LinkStatus`: a QR while pairing, the
  number once linked) and keeps messages (`FileChannelStore`), and a
  message the agent should answer starts the routines listening to the
  account (`fire_for_message`). Each link sends from its own thread
  (`sender`), paced and under its ceilings.
- **Agent tools** (`channels::mcp`, server `superfik-channels`, the
  notes tool's shape): `channel_conversations`, `channel_read`,
  `channel_send`, granted to runs whose session or routine picked a
  linked channel account. A reply is a **draft** a member approves
  unless the run may act alone (Bypass, "Act alone"); drafts reach the
  clients as `ServerEvent::Channel`.
- **App**: Settings › Integrations shows each WhatsApp account's link
  under it, with the QR code to scan (`components::QrCode`, dark on light
  in either theme) while pairing. The Routines screen lists drafts
  waiting for approval (Send, Discard → `ApproveDraft`, `DiscardDraft`);
  a click on a draft opens it to rewrite it (`ChannelsState::editing`:
  keys go to it, Enter sends it as rewritten, Escape closes it).
  Scenarios: `settings-whatsapp`, `routines`, `routines-draft`.
- A number's sends are kept in its history as they go out (the sender
  reports them, whether or not WhatsApp echoes them), and its sender
  starts from the last day's (`ChannelBook::ledger`), so a restart never
  resets its ceilings. Group messages that mention the number or quote
  one of its messages reach the agent (`addressed_to`).
- **E-mail** (`superfik_channels::email`, plugin `catalog/email`, an
  `api_key` account: address, app password, IMAP and SMTP servers). The
  inbox is polled over IMAP every minute; at linking it is read up to its
  newest message (history, not news), then each new one is a contact's
  message in the conversation named by the sender's address, its text
  without the quoted history (`email::reply_only`). A reply goes over
  SMTP (STARTTLS, 587) in the same thread (`Re:` subject, `In-Reply-To`,
  `References`). The account's credentials reach the opener in
  `LinkSpec::credentials` (never printed) and stay in the backend.
- **Files** (`channel::media`, `channels/media.rs`). A channel reports a
  contact's file as `ChannelEvent::File` (its bytes, `Bytes`, whose
  `Debug` gives only the length) just before the message carrying it; the
  backend keeps it in `<root>/<connection>/media/` under
  `media::kept_name` (the message id and the sender's name for it,
  cleaned so neither can climb out) and the message's `Media::file` names
  it, so `channel_read` shows the agent where it is. Files over
  `MAX_MEDIA_BYTES` (16 MB) are named, not kept. `channel_send` takes a
  `file`: one in the run's project or one the account received
  (`Channels::attachment`, checked after resolving links), within the
  cap; it rides on the draft (`Draft::attachment`, shown with its name
  and glyph) or the paced send (`Outgoing::attachment`, read once before
  typing; a vanished file is skipped), the text as its caption, through
  `Channel::send_file`. WhatsApp fetches and decrypts a contact's file
  from the CDN and uploads one to send (`whatsapp/media.rs`); e-mail
  takes the first attachment and sends one as `multipart/mixed`
  (`email/compose.rs`).
- **Official APIs** (WhatsApp Cloud, Instagram, X, LinkedIn; feature
  `official`). Each is an `Opener`/`Channel` over the `Http` trait
  (`superfik_channels::http`: `UreqHttp`, and `ScriptedHttp` that answers
  from a script and records the calls, so tests never reach an account).
  What each kind allows is pure, in `ChannelKind` (`channel/kind.rs`): its
  send ceilings (`limits`, under what the API enforces, so a send waits
  instead of being refused), whether it takes webhooks, and Meta's
  24-hour reply window (`may_answer`), which `Channels::send` checks
  before queueing: outside it the agent is told why (WhatsApp needs an
  approved template there). Providers call `GET`/`POST
  /hooks/channels/<connection>` on the server (`superfik_server::hooks`,
  next to the routines' webhooks, capped at `MAX_CHANNEL_HOOK_BYTES`);
  `Channels::hook` hands the `HookRequest` to the account's link, whose
  `Channel::hook` answers the handshake or checks the provider's
  signature (`superfik_channels::signature`: Meta's
  `X-Hub-Signature-256` and verify token, X's CRC and
  `x-twitter-webhooks-signature`, LinkedIn's challenge and
  `X-LI-Signature`, all in constant time) and reports the events. An
  unknown account and a bad signature are the same 404. A linked
  account's status carries its webhook path
  (`LinkStatus::Linked::hook`), shown under it in Settings with a Copy
  chip (scenario `settings-whatsapp-cloud`). What Meta's two share is in
  `superfik_channels::meta` (the Graph version, the webhook's check, a
  file's download).
- **WhatsApp Cloud API** (`whatsapp_cloud`, plugin `catalog/whatsapp-business`,
  an `api_key` account: phone number id, a system user's token, the app
  secret and a verify token). Linking reads the number from the Graph API
  (a bad token fails the link with Meta's reason). Messages arrive only
  through the webhook (fields `messages`, and `smb_message_echoes` for a
  number also on the Business app, which are the member's and pause the
  agent); `parse` takes only the changes for the account's
  `phone_number_id`, since one Meta app delivers all its numbers to one
  URL. A file is fetched by its media id (`/<id>` gives a URL that also
  needs the token) and reported before its message. Sends go to
  `/<phone_number_id>/messages`; a file is uploaded to `/media` first and
  sent by id with the text as its caption (after it, for audio).
  "typing…" marks the contact's last message read with a typing
  indicator. Fixtures in `tests/fixtures/whatsapp_cloud/`.
- **Instagram** (`instagram`, plugin `catalog/instagram`, an `api_key`
  account: the Facebook Page linked to a professional Instagram account,
  a Page token, the app secret and a verify token). Linking reads the
  Instagram account from the Page (`@username`). The webhook brings
  direct messages (a contact's conversation is their Instagram-scoped id;
  `is_echo` is the agent's when it sent that `mid`, else a member's from
  the Instagram app, which pauses the agent) and comments on the
  account's posts, each its own conversation (`comment:<id>`, replies
  joining their parent's). A contact's name is asked once. Attachments
  are fetched from their CDN URL. A DM is answered through
  `/<page_id>/messages` (typing with `sender_action`), a comment by a
  reply under it. Instagram only sends files from a public URL, so the
  adapter sends text. Scenario `settings-instagram`.
- **X** (`x`, plugin `catalog/x`, an `api_key` account: the app's API key
  and secret and the account's access token and secret). Calls are
  signed with OAuth 1.0a (`x/oauth.rs`, checked against X's documented
  example), whose tokens do not expire. Linking reads `/2/users/me`. X is
  polled every `x::POLL` (two minutes, under the Basic tier's read
  limits): mentions since the newest seen and the latest DM events, the
  first read as history. Conversations are `dm:<user id>` and
  `post:<conversation id>` (a public thread, meant for the account; a
  reply goes under the contact's latest post in it). DM echoes are the
  agent's when it sent them, else a member's. An app on the Account
  Activity API may point its webhook at the account: the CRC is answered
  and signed events taken at once (the same ids, so nothing doubles).
  Files are not sent. Scenario `settings-x`.
- **LinkedIn** (`linkedin`, plugin `catalog/linkedin`, an `api_key`
  account: the organization id, a page admin's token with the Community
  Management scopes, and the app's client secret). Calls carry
  `LinkedIn-Version` and the Rest.li 2.0 header. Linking reads the
  organization's name. The page's ten latest posts and their comments
  are read every `linkedin::POLL` (five minutes), the first time as
  history; each top-level comment is a conversation
  (`comment:<comment urn>`, replies joining it), answered by a reply on
  its post as the page. The conversation `feed` publishes a post on the
  page (the agent's instructions say so). A signed organization
  notification (`X-LI-Signature`) only says something happened, so it
  reads the page at once; the challenge is answered with the client
  secret. Members' private messages are not open to apps. Scenario
  `settings-linkedin`.
- Not yet: a member's own replies from the mail client pausing the agent
  (only the phone does, on WhatsApp). What the official channels still
  need from their providers is in ADR 0012.
- **Backend** (`superfik-backend/src/routines/`). `Routines` caches the
  books over a `RoutineStore` (`FileRoutineStore`: one JSON per owner
  and project under `<app data>/routines/`, holding the owner and path
  so every book is found at start; `InMemoryRoutineStore` for tests).
  `LoadRoutines` / `EditRoutines` answer with `ServerEvent::Routines`.
- **Firing.** `Workers` runs a routine clock (`ROUTINE_TICK`) only when
  `LocalServices::routine_clock` is set (`detect()` sets it; tests drive
  `CommandHandler::fire_due_routines` themselves). Each due routine
  becomes a `PromptRequest` in its project (`routines::request`: its
  model or the first offered, its autonomy, the project's memory) run as
  its owner through the normal submit. The run's `RunSink` carries a
  `Trace` that keeps the tail of the reply and records the ending,
  including a run that could not start (policy, missing engine). The
  owner's clients get the book as each firing starts and ends. In local
  mode routines run while the app is open; a server runs them around the
  clock.
- **App** (`state/routines/`, `view/routines/`). The loop at the
  sidebar's foot (a dot while reports are unread) opens a full-window
  screen: the routines as a card (Run now, Pause/Resume, Edit), the form
  (name, brief, cadence, autonomy; Enter moves from the name to the
  brief, then saves), and the reports; opening one marks it read, and
  "Continue in a session" starts a session with the report in its
  composer. Escape steps back through the form, the report, the screen.
  Scenarios: `routines`, `routines-new`.

## Plugins

A plugin (`superfik_plugins::PluginManifest`, `superfik-plugin.json` at the
root of its folder) brings skills (`skills/<name>/SKILL.md`), agents
(`agents/<name>.md`) and MCP servers (`stdio` or `http`, with
`{{secret.<key>}}`, `{{account}}` and `{{server}}` templates). Auth is
`none`, `api_key { fields }`, `oauth` (MCP authorization: protected-resource
metadata, dynamic client registration, PKCE, loopback redirect) or
`cli { program, args }` (e.g. `gh auth token`). The curated catalog lives in
`crates/superfik-plugins/catalog/<id>/`, embedded with `include_str!`;
"Add from folder…" installs any folder with a manifest.

- **Connections.** A `superfik_core::Connection` is one signed-in account of
  a plugin; `accounts: "many"` lets a plugin hold several (two Linear
  workspaces). A plugin with tools and no sign-in gets one implicit
  connection. Sessions pick connections with the `/` picker, like skills
  (`Session::picks`); they stay on `Conversation::connections`, are kept in
  `SessionRecord`, shown in the Connections node and sent as
  `PromptRequest::connections`.
- **Secrets** never leave the backend: `SecretStore` (`KeychainSecretStore`,
  `InMemorySecretStore`), keyed by owner and connection. `PluginStore`
  (`<app data>/plugins/<owner>/plugins.json`) keeps what is installed and
  connected; installed plugins are laid out under `packages/<id>/` as Claude
  Code plugins (`.claude-plugin/plugin.json`).
- **Runs.** `Plugins::brief` fills `PromptRequest::plugins`: every installed
  plugin folder (`--plugin-dir`, skills become `<plugin>:<skill>`), and for
  the session's accounts an MCP config written `0600` to the temp dir
  (`--mcp-config`, beside the memory tool's), removed on the terminal event.
  Each account gets its own server name (`linear-acme`), so tools stay
  distinct (`mcp__linear-acme__*`); the prompt lists which tools reach which
  account. OAuth tokens are refreshed before the run.
- **Protocol.** `ListPlugins`, `InstallPlugin`, `UninstallPlugin`,
  `Connect { plugin, label, values }`, `Disconnect`; answered with
  `ServerEvent::Plugins`, `AuthorizeAt { url }` (the app opens the browser)
  or `PluginFailed`. Sign-ins run on their own thread.
- **UI.** Plugins live in Settings: the **Integrations** pane lists the
  plugins that are not vaults, **Vaults** the ones whose summary has
  `PluginSummary::vault` (Bitwarden). The plug at the sidebar's foot opens
  Settings on Integrations (`Action::OpenPlugins`). Each pane
  (`view/settings_screen/integrations.rs`, state in `state/plugins.rs`)
  scrolls (`Action::ScrollSettings`) and shows shelves (installed first,
  then by category) of cards: a header with the `BrandTile` (the service's
  official mark, `superfik_ui::brands`, Simple Icons, CC0, white on its
  brand colour, or a monogram), name and one line, then "Install" or a
  chevron. An installed card expands inline to its accounts, the sheet that
  names an account and takes its fields (secrets masked) and the remove
  button. Heights come from the same items that are painted. Showing a
  plugin pane asks `ListPlugins`; closing Settings folds every card.
  Escape (`Action::PluginsBack`) closes the sheet, then the card, then
  Settings. Tab / ⇧Tab (`Action::StepConnectFocus`) move the sheet's focus
  through its fields, then Connect and Cancel (a ring,
  `Button::focus_ring`), wrapping; Enter presses the focused button. Scenarios: `settings-integrations`, `-open`, `-connect`,
  `settings-vaults`.
- **Composer highlights.** Skill and account tokens (`/motion`,
  `/linear-acme`) are found by `connections::tokens` and painted as tinted
  pills, the `/` giving way to the skill's glyph or the brand tile
  (`composer::Highlight`; the text is laid out with the slash swapped for a
  same-length letter so carets keep their byte offsets). An account token
  joins the session when the prompt is sent. Plugin-provided canvas nodes
  are not supported yet.

## Composer commands

Typing `/` opens one picker over three nodes: Skills, Plugins (accounts and
installed plugins) and Commands, each filtered by the word typed, a row
named exactly as typed first. ↑/↓ move one highlight through the rows in
that order; Enter picks it. A command typed alone and sent (or picked) runs
instead of going to the model (`state/commands.rs`; the names and how text
names one are `superfik_core::Command`): `/context`, `/memory`, `/skills`,
`/plugins` and `/commands` show or hide their node (all start hidden,
`Session::nodes`), `/repository`, `/model` and `/mode` toggle their popover,
`/effort [level]` sets or steps the effort, `/browser` opens or closes the
card, `/upload` asks for files and `/compact` compacts the context. The
Commands node pages like Skills and Plugins; clicking a row sends
`Action::RunCommand`. There is no `#` trigger: accounts are named with `/`.

## Vaults

Agents use passwords and tokens without seeing them. A vault plugin
(`"vault": "<kind>"` in its manifest, no MCP servers of its own) keeps
the secret that unlocks the vault on its connection; each account opens
one scope of the vault, named by the account's label (`Superfik` when
unnamed). The Bitwarden plugin (`catalog/bitwarden`) opens a folder with
the master password through the `bw` CLI, which must already be signed in
(`bw login`).

- **Tools.** The backend serves `list_secrets` (item names and their
  fields, never values) and `run_with_secrets { command, secrets: [{item,
  field, env}] }` over MCP (`vault::Vault`, server `superfik-vault`, the
  same loopback shape as the memory tool: `loopback.rs`). A run whose
  session picked a vault account gets a bearer token bound to its owner,
  run and `cwd` (`PluginBrief::vault`), revoked on the terminal event;
  Claude Code gets the server in `--mcp-config` and the two tools in
  `--allowedTools`, because the vault asks the user itself.
- **Approval.** Every `run_with_secrets` asks, in every permission mode:
  the vault emits `EngineEvent::Asked` (a `Permission` ask whose id starts
  with `vault-`, subject = each secret and the command) on the run, so the
  app shows it on the ask card like the engine's own. `AnswerAsk` is
  offered to the vault first (only the owner's answer counts); a timeout
  (`APPROVAL_LIMIT`) withdraws the ask, an ended run denies it.
- **Running.** The command runs in the user's login shell
  (`CommandRunner`, `ShellRunner`) with the secrets as environment
  variables (`superfik_core::vault::env_problem` refuses `PATH`, `LD_*`,
  `DYLD_*`…). What it prints comes back with every value replaced by
  `[secret $ENV]` (`vault::redact`) and clipped. Redaction is a best
  effort; the approval of the exact command is the guard.
- **Adding a vault** (1Password, a keychain…): a `VaultKind` variant with
  its `name` and `unlock_secret`; a `VaultProvider` in
  `superfik-backend/src/vault/` that lists one scope's `Item`s (IO behind
  a trait, like `BitwardenCli`), registered in `VaultProviders::system`;
  and a catalog manifest with `"vault"` and an `api_key` field named after
  the unlock secret. Tools, approval, running and redaction need no change.

## Web app

`superfik-web` is the client in a browser tab (ADR 0010), built for
`wasm32-unknown-unknown` and bound with `wasm-bindgen --target web`.
`WebClient` is pure and tested natively: it holds the session as
`Platform::WEB`, the camera, the last frame's hits and the pointer,
turns input into actions through `superfik_client::input`, and returns
`Io` (`effects.rs`): commands to send, the clipboard, links to open.
`page` (wasm only) runs winit over `<canvas id="superfik">`, builds the
GPU asynchronously (`GpuContext::new_async`), paints with
`view::screen::paint` and talks to the server through `WebBackend` on
`/ws` of the same origin, so the session cookie goes with it. At start it
sends `Hello` and `LoadSettings`. Settings take the browser's languages
until one is chosen. The server serves the bundle itself
(`web_app::with_web_app`, `SUPERFIK_WEB`), `no-cache` so a page, its
script and its wasm always come from one build. `?demo` shows the
reference scenario with no server.

A refused socket tells a page nothing, so before connecting the page asks
`GET /auth/session` whether its cookie still signs it in. A visitor who
is not signed in goes to the server's `/sign-in` page (username and
password, or the first access with its code; see Servers and users),
which comes back to `/`. winit starts with the page; the
answer arrives as `Later::SignedIn`. When the GPU arrives it takes the
window's current size, because configuring a WebGPU surface sets the
canvas's own size.

Keys go to a hidden `<textarea>` that keeps the focus (`textarea.rs`).
A canvas is not editable, so the browser would never offer it an input
method. Plain keys become `KeyCommand`s through `dom_keys` (the DOM's
key names as winit's, tested natively) and `map_key`. What an input
method composes arrives whole on `compositionend`. Text typed without a
key (a phone's keyboard, dictation) arrives as an `insertText` input.
The shortcuts the browser keeps are not cancelled. Uploads use the
browser's file picker (`files.rs`). The picked bytes wait in `Picked`,
known as `picked/<n>/<name>`, and are sent with
`superfik_client::upload`, like the desktop's.

## Updates

Superfik is never published in an app store; it updates itself
(`superfik-update`). Each GitHub release carries a manifest per platform:
`GET {SUPERFIK_RELEASES or github.com/brunozilio/superfik/releases}/latest/download/superfik-<p>.json`
(`Releases`, `HttpReleases`; `macos-aarch64`, `macos-x86_64`,
`linux-x86_64`, `windows-x86_64`) answers a `Manifest` (version, an
optional minimum, notes, and the `Asset`: URL, size, SHA-256 and an
Ed25519 signature over the 32 raw digest bytes), or 404 when there is
none. `offer` turns a newer one into an `Offer`, `required` below the
minimum.

`Updater::prepare` downloads the archive into a cache (`Fetch`), checks
its size and SHA-256 (else `Corrupt`) and the signature with the
built-in `UPDATE_KEY` (else `Forged`), then hands it to the `Installer`,
reporting `Stage`s as it goes. `installer()` is the running install's:
a `.app` on macOS (unzipped with `ditto`; `codesign --verify --deep
--strict`, the publisher's team `F3BSQ3FZTF` and `CFBundleShortVersionString`
must match, else `Forged`) or an unpacked Linux tarball
(`superfik-X.Y.Z/usr/bin/superfik`), whenever the folder holding it is
writable; a `cargo run` binary, a `.deb` in `/usr/bin` and Windows get
`None`. Staging unpacks beside the install (`.superfik-update/`).
`restart` writes `swap.sh` to the temp folder and starts it detached
(`Commands`, `System`): it waits for the app to quit, moves the install
aside, the staged one into its place (the old one back if that fails),
removes the old one and relaunches the app, which quits right after
starting it. The tools (`ditto`, `tar`, `codesign`) sit behind
`Commands`, so every check is tested with stand-ins and the script
against temporary folders.

Releases are signed in CI: `scripts/bundle-macos.sh` also zips the
notarized app (`Superfik-X.Y.Z-macos-<arch>.zip`), and
`scripts/announce-update.sh` signs each archive with the
`SUPERFIK_UPDATE_KEY` secret (`cargo run -p xtask -- sign-update`) and
attaches the platform's manifest to the release beside the archive
(`gh release upload`); the manifest points at the archive's download.
`cargo run -p xtask -- update-keygen <file>` made the key pair; its
secret seed is kept off the repository.

In the app, `app::update::UpdateRunner` (absent where `installer()` is
`None`, or with `SUPERFIK_UPDATES=off`) asks at launch and every
`CHECK_EVERY` (6 h) and reports `UpdateAction::Offered`. The reducer
(`state/update.rs`, pure) decides what shows: an optional update
downloads at once in the background (`Effect::Update(UpdateCall::
Prepare)`) while the agents keep working, and an arrow at the sidebar's
foot (with the accent's dot once staged) opens the screen; a required
one covers the window, above even the lock, until its button starts
it, and cannot be put aside. Stages arrive as `UpdateAction::Stage`
(the download every half percent, `app::update::report`), then `Ready`
or `Failed`. The screen (`view/update.rs`, `components::UpdateScreen`,
`ProgressBar`) shows "Update required" with the emote alert, "Updating
Superfik" with a sweep of light across the title (`sweep`), the bar
(known while downloading, a passing segment otherwise) and the stage,
then "Update ready" with Restart: `UpdateCall::Restart` starts the swap
and the shell quits on the next wake (`update_quitting`). Scenarios
`update-required`, `updating`, `update-ready`.

## Website

The marketing site (superfik.com) lives in its own repository,
`brunozilio/superfik-site`, and is deployed from there (`npm run deploy`,
Cloudflare Worker). Its screenshots come from this app's `--snapshot`
scenarios (`site-*`).

## Servers and users

Superfik is open source (Apache-2.0, ADR 0017): no account, license, plan or
payment, and the app opens without signing in to anything. Alone it talks
to the server embedded in it as the local owner.

**App lock.** `Preferences::lock` (Settings › General, off by default,
only where `Platform::touch_id`) locks the app as it opens: the shell
dispatches `LockAction::Locked`, the lock screen (`view/lock.rs`,
`components::SignIn`, painted last in the overlay pass) covers the window
and keys reach nothing, and `Effect::Unlock` asks the system on a thread
(`app::unlock::Unlocker` over `superfik_unlock::Unlock`: `TouchId`,
LocalAuthentication, falling back to the login password). `Unlocked`
opens it; `Cancelled` keeps it for the button or Enter; `Unavailable` (no
way to ask) sets the lock aside. Scenario `locked`.

**A team's server** (`superfik-server`, installed with
`scripts/install-server.sh` or Docker; `docs/self-hosting.md`) keeps its
own users (`superfik-identity`): `Directory` over an `AccountStore`
(`FileAccounts`, `<data>/accounts.json`, `0600`, read again when the
command line changes it). An owner or admin adds a user by name
(`AddUser`, or `superfik-server user add`), and the server answers a
first-access code (`FirstAccessCode`, to them only; `XXXX-XXXX-XXXX`, 7
days, kept as its SHA-256). `POST /auth/first-access {name, code,
password}` spends it and sets the password (argon2id, 10 characters or
more); `POST /auth/sign-in {name, password}` is every later sign-in
(`superfik_server::sign_in`). Both answer `{token}` (90 days, kept as its
hash) and set the session cookie; five wrong tries in a row lock a name
for 15 minutes. `NewFirstAccessCode` (a forgotten password) ends the
password and every sign-in; `RemoveUser` ends them for good;
`SetUserRole` follows ADR 0003's roles (admins manage all but owners,
only owners make owners, the last owner stays). The server's settings
(`superfik_server::settings`, `<data>/server.json`: its organization id,
its domain and Resend's API key) are owners' and admins'
(`LoadServerSettings`, `SaveServerSettings`; the key never leaves the
server). The command line (`superfik_server::cli`) runs `init` (the first
owner), `user`, `config` and `install` (a systemd service, and Caddy for a
domain's HTTPS) over the same files. Tests add users the same way
(`superfik_server::testing::admit`, feature `testing`).

**Settings › Server** (`state/server_link.rs`,
`view/settings_screen/server.rs`) is the sign-in screen brought into the
app. Alone it offers the address, username and password, or (First
access) the code and a new password; `Join` sends `Effect::JoinServer`.
The shell (`app::server_join::Joiner`) posts to the server
(`server_urls`: a bare domain is HTTPS, `localhost` HTTP), keeps the
address, name and token in the keychain (`Superfik` / `server`), opens the
socket and swaps the app over to it, answering `ServerAction::Joined`; at
launch a kept sign-in connects again by itself. Disconnect
(`Effect::LeaveServer`) forgets it, ends the sign-in on the server and
goes back to this computer's server. Connected as an owner or admin, the
pane also edits the domain and Resend key, lists the users (New code,
Make admin/member, Remove), adds one (the role, then the code, shown
until dismissed, with Copy), and keeps the governance below. Keys go to
the focused field; Tab moves through its card, Enter submits it, Escape
leaves it. Scenarios `settings-server-connect`,
`settings-server-first-access`, `settings-server-users`,
`settings-server`, `settings-governance`.

In a browser, members sign in at the server's `GET /sign-in` (a page with
the same two ways in, posting to the routes above), which sets the
session cookie and comes back to `/`. Pages may sign in and connect only
from the server's own host, its domain, or `SUPERFIK_WEB_ORIGINS`.

## Remote server and multiple users

Every command travels in `Envelope { principal, payload }` and passes an
`Authorizer` before it runs. Today `LocalBackend` only admits
`Principal::LocalOwner`. A server will reuse `CommandHandler` behind a network
transport, a `RemoteBackend` will implement `Backend` in the desktop app, and
a real `Authorizer` will check `Principal::User` sessions — no UI or engine
code changes.

Where this is going (decisions in `docs/adr/`, vocabulary in
`GLOSSARY.md`, first step in `docs/specs/enterprise-foundations.md`):

- One server, three ways to run it: embedded in the desktop for local use
  (an organization of one), self-hosted by a company, and later our SaaS
  (ADR 0002, 0005).
- Clients never run (ADR 0010, replacing ADR 0001's runners): a client
  talks to one server, embedded or remote, which runs everything — runs,
  git, memory, notes, plugins, vaults, browser pages, settings. The app
  holds either its embedded server's `Connection` (as the local owner) or
  a `RemoteBackend` (as a member), never both (`app::connect::greeted`).
  The `Welcome`'s principal tells the reducer which (`Session::remote`):
  on an organization's server a workspace is one of its checkouts, picked
  from the repositories (`LocateRepository`, which the server answers with
  its own checkout, `checkouts.prepare`); this computer's folders and
  recents are not offered, and changing servers leaves the workspace. The
  organization's server checks every path a member's command names
  (`ClientCommand::paths`) against their checkouts (`Checkouts::home`) and
  every prompt against the policy and budget (`member_commands.rs`); each
  member's memory, notes, sessions and plugins live under its data folder
  (`LocalServices::kept_in`). A member's files reach runs as `Upload`
  (kept under their checkouts, `Uploaded`; the tile still shows the local
  file, `Conversation::previews`). GitHub acts as whoever asked
  (`LocalServices::acting_as`): the local owner through `gh`'s sign-in, a
  member only as the GitHub user they signed in as through the
  organization's GitHub App (`SignInToGitHub`, device flow,
  `github_login.rs`, tokens sealed and renewed), never as the server's own
  `gh`. The same token reaches pushes (`github::PushingAs`, refused when
  not signed in), clones and every run's process
  (`PromptRequest::credentials`, never serialized; `RunCredentials::env`:
  `GH_TOKEN` and a git header passed in the environment), so `git` and
  `gh` inside a run act as the member too (ADR 0011). Clients sign in
  with a session cookie holding their token (`session.rs`: `POST/DELETE
  /auth/session`, `HttpOnly; Secure; SameSite=Strict`; `/ws` takes only
  it, checked before the upgrade, and only from no browser, the server's
  own host or `SUPERFIK_WEB_ORIGINS`); the desktop sends the same cookie.
  `RemoteBackend` reconnects on its own with fresh `Credentials`,
  greets again and resends what waited (`ServerEvent::Link`); the `Hub`
  hands a dropped connection's runs to that principal's next one. Browser
  pages and settings still live in the client for now; a web client
  (`app.superfik.com`) follows.
- Members are the server's own users (ADR 0017): a first-access code from
  an owner or admin, then a password (see Servers and users); project
  roles, SSO and SCIM are deferred behind the `Authenticator` seam.
- Memory has scopes and sessions have visibility (ADR 0004).
- Nothing is licensed or billed: Superfik is open source (ADR 0017).

In place today: `Principal::Member { user, org }` (`OrgId::LOCAL` for the
local owner); `superfik_core::access` (organization and project roles,
`allows`) and `sharing` (`Visibility`, `MemoryScope`); `ProjectRef`, one
identity for every spelling of a git remote; `ClientCommand::ability()`;
the `Hello`/`Welcome` handshake on `PROTOCOL_VERSION`; every event leaves
the `Outbox` with a `Recipient` (a run's events go to the run, answers to
their sender; the local outbox drops it); `RoleAuthorizer` over a `Roles`
lookup; and `superfik-identity` (the server's users).

The app already runs on the server (ADR 0005): `superfik_server::Server`
runs the backend's `Workers` over an addressed `Outbox`, and the app holds
a `Connection` (a `Backend`) opened for `Principal::LocalOwner`, greeting it
with `Hello`. A connection acts only as the principal it was opened for,
whatever its envelopes say. The `Hub` decides who an event reaches: an
answer every connection of its principal, a run the connection that
started it (forgotten on its terminal event), everyone every connection.
`LocalBackend` remains for the backend's own tests.

Delegated approvals (`superfik_core::delegation`): in an organization the
ask card offers "Ask an admin" on a permission ask (`Reply::Delegate` →
`DelegateAsk`, home: the organization). The ask stays on screen, still
answerable. The organization's server (`delegations.rs`, in memory) lists
it to owners and admins (`Delegated`), who allow or deny it in Settings ›
Organization (`AnswerDelegated`). The answer reaches the requester as
`DelegatedAnswered`, and their app resumes the run on its own desktop
with `AnswerAsk`. An ask answered locally, withdrawn, or whose run ended
is taken back with `AnswerDelegated`.

Shared memory (`superfik_core::memory::shared`, ADR 0004): in an
organization, the person knob on a memory in the explorer shares a copy
with the project (`ShareMemory`). Admins may also write the
organization's scope; members may not (`MemoryScope::writable`). The
organization's server keeps each scope apart (`shared_memory.rs`,
`<data>/memory/<project>.json` and `organization.json`) and sends the
project's list to everyone on every change. The app keeps the list for
its project (`LoadSharedMemory` once git names it) and sends it with every
prompt (`MemoryBrief::shared`), so a fresh engine session recalls it next
to the member's own memory.

The library (`superfik_core::library`): owners and admins type
`/publish <name>`. The device reads that skill or agent from the project's
`.claude` or `~/.claude` (`ReadLibraryItem` → `LibraryItemRead`) and the
app publishes it (`PublishToLibrary`). The organization's server
(`library.rs`, `<data>/library.json`) sends the library to everyone on
every change, and to each member when they join (`ListLibrary`). Each
desktop lays it out as the `org` plugin (`InstallLibrary`,
`superfik_plugins::library`), so runs get its skills as `org:<name>` and
its agents. Settings › Server lists the library; admins can remove
items there.

Presence: after every action the reducer compares the session on screen
(`Session::on_screen`: a started or shared one) with the one before, and
on a change sends `Viewing`. The organization's server keeps one entry per
connection (`presence.rs`) and sends `Presence` to everyone whenever it
changes, including when a connection drops. The timeline adds "Ana here"
after the titles of sessions others have open.

Policy and budgets (`superfik_core::policy`): owners and admins set the
policy in Settings › Server (`Setting::Policy` → `SetPolicy`): the
loosest permission mode, the models members may pick, and a monthly
budget per member. The organization's server (`governance.rs`,
`<data>/policy.json`, `<data>/usage/<month>.json`) sends it to everyone.
Each app caps its permission modes, greys out models outside the list
(`is_model_selectable`) and refuses to send a prompt the policy forbids
(`Notice::Policy`). Every completed run's cost goes up as `ReportUsage`,
answered with the member's total (`Spent`). The server checks every
`SubmitPrompt` against both before it runs, so the policy binds (ADR
0010); the app's checks only keep choices within it. Admins see each member's
spending (`ListUsage`). Snapshot: `--scenario settings-governance`.

## Frame pacing

`App::schedule` renders every display refresh while the window is focused
or anything animates (a run, node or popover motion, word reveals): the
procedural patterns — the thinking glyph, the Ultracode strip — never rest,
and only presenting with vsync paces frames evenly (a timer judders between
one and two refreshes). One extra frame is painted once an animation
settles, so the resting state is what stays on screen. Where presenting
never waits for the display (Xvfb, some Linux drivers, a software GPU),
`shell::pacer::Pacer` notices a run of frames under half a refresh and
from then on waits for the next refresh on a timer (the monitor's rate,
else 60 Hz); real vsync never trips it. In the background
the loop drops to `motion::IDLE_FRAME`. `RUST_LOG=superfik=trace` logs
each frame's interval, paint and present times.

## Rendering

All surfaces are signed-distance fields. Primitives of the same layer are
fused with a polynomial smooth-min, giving the concave fillets where
connectors meet nodes and the drop → pill → panel growth of popovers. Each
primitive draws one quad; a fragment evaluates only neighbours whose reach
covers it, in canonical order, and is painted by the nearest one, so every
pixel is written once without seams. Text is shaped by cosmic-text and drawn
from a glyph atlas with an optional per-glyph gaussian blur, which powers
word-by-word reveals.
