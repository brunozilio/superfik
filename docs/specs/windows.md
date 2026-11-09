# Superfik on Windows

Decision: ADR 0013. This file is the plan, the audit it came from and the
checklist; tick items as they land.

Status (2026-11-02): the whole workspace compiles, links and passes
`clippy -D warnings` for `x86_64-pc-windows-msvc` (cross-built on the Mac
with `cargo xwin`), but at runtime the app is not usable on Windows.
Test machine: Windows 11 (pt-BR) behind the nanokvm.

Line numbers below are as of `f8bc8d9`; follow the symbol if they drift.

## Audit

### Blockers

1. **URLs with `&` are cut** (plugin OAuth, GitHub):
   `app/effects.rs` `open_url` runs `cmd /C start "" <url>`, and cmd reads
   `&` as a command separator (and may expand `%…%`).
2. **Claude Code is not found**: `superfik-engine/src/locate.rs` looks for
   a file named exactly `claude` (no `.exe`/`.cmd`/`PATHEXT`), probes
   `$HOME/.local/bin` (no `HOME` on Windows) and Unix folders. With npm it
   finds the extensionless POSIX shim, which cannot be spawned (error 193).
   `is_installed` needs `is_file` on the bare fallback name, so the
   "not installed" notice shows even when PATH has `claude.exe`.
3. **`gh`, `bw`, `npx`**: `superfik-workspace/src/executable.rs` has the
   same search, so `GhCli::detect` fails and GitHub is off (`NoGitHub`).
   `plugins/setup.rs` `path_with` joins with `:` and rewrites MCP commands
   to the extensionless `npx` shim.
4. **No home folder**: `HOME` is read directly (`app/shell/mod.rs`,
   `user_settings.rs`, `claude_home.rs`, `executable.rs`, `locate.rs`,
   `logins.rs`, `browser_icons.rs`). Clone root becomes relative,
   the exe's folder opens as a workspace, `~/.claude` is never read.
5. **Browser cards**: CEF is macOS-only; on Windows `system()` is
   `Unavailable` and a card opens blank.

### Major

- Shortcuts are bound to Super (`input/keys.rs` `map_key`,
  `page_keys.rs`); hints show `⌘`.
- A console window opens with the app (no `windows_subsystem`), and no
  spawn sets `CREATE_NO_WINDOW`.
- Title bar: native bar plus our 28 px strip and traffic-light inset;
  double-click runs `defaults`.
- No system unlock for a kept sign-in; the button says Touch ID.
- `run_with_secrets` runs `cmd /C` with `.args()` quoting; agents write
  POSIX; a timeout kills only `cmd`.
- Credential Manager caps a credential at ~2.5 KB (plugin secrets,
  offline license, memberships).
- Login import reads only macOS browsers; the pane says "no browser".
- `git rev-parse --show-toplevel` returns `C:/…`; pickers return `C:\…`.
  `ProjectRef` reads `C:\repos\x.git` as host `c`.

### Minor

- No icon, version resource or manifest; no taskbar overlay.
- Haptics off but `Platform` still says on.
- `0600` files are `cfg(unix)` only (login seed, MCP config, sealed
  secrets, identity, audit, profiles).
- Models, worktrees and the CEF cache in Roaming `%APPDATA%`.
- Mac wording: Keychain, `brew install`.
- Fonts use `C:\Windows\Fonts` literally (works on standard installs).

### Packaging

Nothing for Windows: no installer, `.ico`, signing, CI or release job.

## Plan

```
Phase 0 ─► Phase 1 ─► Phase 2 ─┐
   └──► 3.1 engine build (hours, in parallel) ─► Phase 3 ─► Phase 4 ─► Phase 5 ─► Phase 6
```

Each phase is one or a few PRs from its own branch. Nothing ships before
Phase 6: the browser is required (ADR 0013). Every behaviour change goes
test-first; logic stays pure with IO behind traits; capabilities go
through `Platform`.

### Phase 0: documents and pipeline

- [x] This spec and ADR 0013.
- [x] `docs/architecture.md`: Windows in Platform, a Windows section.
- [x] CI job `windows` on `windows-latest`: fmt, clippy, test, xtask lint.
- [x] `/verify` runs `cargo xwin clippy --target x86_64-pc-windows-msvc`
      when `cargo-xwin` is installed.
- [ ] Windows machine reachable over SSH (OpenSSH Server, the Mac's key);
      Rust (MSVC), Git for Windows, VS 2022 Build Tools, Node, `gh`, `bw`,
      Claude Code (native and npm) installed.

### Phase 1: the app opens, signs in and runs Claude Code

- [x] **Open URLs** through `ShellExecuteW` (`open` / `xdg-open` elsewhere,
      chosen by the pure `url::command_for`; only http(s) is opened). Test:
      `&`, `%`, `^` reach the browser intact.
- [x] **Home**: `std::env::home_dir()` everywhere `HOME` is read;
      `clone_root` never relative; `startup_workspace` never the exe's
      folder.
- [x] **App dirs**: one pure `app_dirs(os, env)` → Roaming for small state,
      Local for models, worktrees, browser profiles, logs.
- [x] **One executable search** (pure, `is_file` injected) shared by the
      engine and the workspace: names × `PATHEXT` (prefer `.exe`, then
      `.cmd`/`.bat`, never the extensionless shim), extra folders
      `%USERPROFILE%\.local\bin`, `%APPDATA%\npm`, `%ProgramFiles%\GitHub
      CLI`, `%ProgramFiles%\nodejs`; `env::join_paths` for `PATH`.
      `is_installed` accepts a name found on `PATH`.
- [x] `plugins/setup.rs`: `;` separator, no Unix fallback, `npx.cmd`.
- [x] `CREATE_NO_WINDOW` on every spawn through one helper.
- [x] Install hints per platform: none left is Mac-only (the Claude Code
      hint, `npm install -g`, and `gh auth login` work on Windows).
- [x] **Shortcuts**: `Platform` names the primary modifier (⌘ / Ctrl);
      Ctrl+Backspace and Ctrl+←/→ by word on Windows; hint glyphs from
      `Strings`. `map_key` tested for both.
- [x] **`Platform::WINDOWS`**: haptics off, import off (until Phase 4),
      page input off (until Phase 3: no blank card), system unlock per
      Phase 2.
- [x] **Repository paths**: normalise `C:/…`; `ProjectRef` treats drive and
      UNC paths as local; `core.longpaths` on clones and worktrees.
- [x] **Credential Manager**: values over the cap stored in chunks behind
      `SecretStore`; tested with a size-limited in-memory store.
- [x] **Private files**: `superfik-private-file` (`open`, `write`,
      `replace`: mode `0600` on Unix, also on a file that existed; a
      protected DACL for the current user on Windows) at every `cfg(unix)` site.
- [x] **Vault runner**: Git Bash, else PowerShell (`-EncodedCommand`), tree killed
      through `superfik_process::Tree` (a Job Object on Windows, a process
      group on Unix, where a time limit used to wait for what the shell had
      started); the choice is pure and tested.
- [ ] Checked on the Windows machine: sign in, open a repository, run a
      prompt, `gh`, Bitwarden, an MCP server through `npx`.

### Phase 2: a Windows-looking app

- [ ] Native title bar following the theme (`DWMWA_USE_IMMERSIVE_DARK_MODE`);
      no 28 px strip or traffic-light inset off macOS (through `Platform`).
- [ ] `windows_subsystem = "windows"`; logs to `%LOCALAPPDATA%\Superfik\logs`.
- [ ] `assets/windows/superfik.ico` from `assets/icon.png` (xtask);
      `embed-resource` for icon, `VERSIONINFO` and manifest (PerMonitorV2,
      `longPathAware`, UTF-8 code page, Common Controls v6, supportedOS);
      window icon.
- [ ] Windows Hello `Unlock` (`UserConsentVerifier`); label per platform.
- [ ] Taskbar overlay for sessions waiting (optional, `superfik-dock`).
- [ ] Wording: Credential Manager instead of Keychain; fonts via `%WINDIR%`.

### Phase 3: browser cards (CEF) on Windows

`vendor/welding` already has a Windows producer (`windows_cef/`, DX12
import in `native_frame/dx12.rs`, input, cursor, IME, CDP, cookies,
profiles, downloads); CEF runs on its own UI thread there, so no pump.
Superfik's patches to welding (`SUPERFIK.md`) exist only in `macos_cef`,
and `superfik-browser::cef` is written against `MacosCef*` types.

**3.1 Engine (on the Windows machine)**
- [ ] VS 2022 + SDK, depot_tools, ~150 GB, Defender exclusion.
- [ ] Engine builds in `superfik-browser`; app-side `cef_artifact.py` and `fetch_engine.py` per target:
      `--x64-build`, PGO `win64`, `windows64_minimal`, probe `libcef.dll`,
      archive without symlinks; locks carry a target and an asset per
      platform; `test_cef_*.py` cover both.
- [ ] Patch 0005 (local fonts) hooks `font_cache_skia_win.cc`; the others
      validated on Windows.
- [ ] Pinned artifact published; the build fails when `CEF_PATH` lacks our
      `archive.json` (no silent stock download).

**3.2 welding**
- [ ] Move `NativeProxy`/`NativeScreen` out of `macos_cef` (`auth.rs` does
      not compile on Windows with `cef-runtime`).
- [ ] Port to `windows_cef`: native hardware preferences (posted to the CEF
      UI thread), `NativeScreen`, proxy/WebRTC and `answer_proxy`, managed
      popups (`take_popup`, keeps `window.opener`), prepared profiles.
      Same API on both, so `superfik-browser` uses one producer type.
- [ ] `windows` feature `Win32_System_LibraryLoader` explicit.
- [ ] DX12 frame path: reuse texture and handle per size, fence instead of
      a 2 s spin, keyed-mutex acquire; measured with
      `RUST_LOG=superfik=trace`.
- [ ] `SUPERFIK.md` updated.

**3.3 GPU**
- [ ] `Backends::DX12` on Windows (render context, pages readback,
      examples) through a pure `backends_for(os)`.

**3.4 superfik-browser**
- [ ] Widen the neutral modules (`cef/{fill,watch,passkeys,files,
      automation,agent*,waiting,calls}`, `devtools`, `capture`,
      `autofill`, `agent`, `passkey/`, `profiles`).
- [ ] `WorkTimer` no-op and `spin` a sleep on Windows; CEF path is the
      exe's folder; no `use-mock-keychain`.
- [ ] Drop waits for every page's `is_closed()` before shutdown.
- [ ] `helper.rs`: `execute_process_from` for `--type=` subprocesses.
- [ ] `cef/win_keys.rs`: scan codes with the extended bit, real
      `WM_CHAR`s, `is_system_key` for Alt, Ctrl control characters
      filtered; pure tables, tested.
- [ ] `singleton.rs` through a named mutex per profile root.
- [ ] `dunce` so CEF never sees `\\?\` paths.
- [ ] Sandbox feature and the `/MT` wrapper verified on MSVC, or the
      feature off on Windows.
- [ ] `libcef.dll` beside test binaries in CI (or delay-loaded).

**3.5 App and server**
- [ ] Page copy/paste with Ctrl (`page_keys.rs`).
- [ ] Page loop without `spin`, off the main thread; `wanted()` on Windows.
- [ ] CEF profiles and cache in `%LOCALAPPDATA%\Superfik\browser`.
- [ ] `Platform::WINDOWS.page_input` on.
- [ ] Native smoke (`native_smoke` example, a PowerShell
      `check-browser-native`) on the Windows machine.

### Phase 4: importing logins on Windows

- [ ] Sources under `%LOCALAPPDATA%` (Chrome, Edge, Brave, Vivaldi, Arc,
      Chromium), profiles from `Local State`.
- [ ] `os_crypt.encrypted_key` through DPAPI, AES-256-GCM for `v10`.
- [ ] App-bound `v20` cookies are not importable: the pane says so per
      browser instead of "no browser".
- [ ] Browser icons from the exe, or none.
- [ ] `Platform::WINDOWS.import_logins` on.

### Phase 5: packaging and release (unsigned MSI)

- [ ] `xtask bundle-windows`: `superfik.exe` plus the CEF runtime (DLLs,
      `.pak`, `locales/`, `icudtl.dat`, `v8_context_snapshot.bin`).
- [ ] `assets/windows/superfik.wxs` (WiX v5): per-machine, Start menu
      shortcut, fixed `UpgradeCode`, user data kept on uninstall.
- [ ] `release.yml` job `publish-windows` on `windows-latest`: license key,
      pinned CEF, release build, bundle, `wix build`,
      `Superfik-<version>-x64.msi` plus SHA-256 on the release.
- [ ] Signing step behind `vars.WINDOWS_SIGNING` (off).
- [ ] `release` skill updated; release notes explain the SmartScreen
      warning; download button on the site (`superfik-site`).

### Phase 6: QA and launch (Windows machine)

- [ ] Install the MSI (SmartScreen), start from the Start menu, no console.
- [ ] Get Started, pt-BR detected, system theme.
- [ ] Plugin OAuth sign-in in the default browser and back; relaunch → Hello.
- [ ] Open a repository (dialog, `gh` clone); paths with spaces, accents,
      long paths.
- [ ] Claude Code (native and npm): prompt, ask, sub-agents, `/context`,
      `/compact`.
- [ ] Plugins: Linear OAuth, a stdio MCP through `npx`; Bitwarden
      `run_with_secrets`.
- [ ] Browser: Ctrl+T, typing, IME, clipboard, cursor, 150 % DPI, an agent
      browsing, vault login fill, passkey.
- [ ] Import from Edge/Chrome; Ctrl shortcuts; Ctrl+wheel zoom.
- [ ] Routines, notes, memory (model downloaded to `%LOCALAPPDATA%`).
- [ ] Upgrade and uninstall keep user data.

Launch when every box above is ticked, CI on Windows is green and the
release carries the MSI. Then: signing, ARM64, MSIX/winget.

## Risks

- Building our CEF on a personal machine (time, disk, Defender); the
  scripts must also run on a cloud VM.
- welding's Windows producer has never run Superfik's CDP flows.
- DX12 frame path cost (copy and wait per frame).
- Unsigned: SmartScreen and antivirus may block or delay the MSI.
- Chrome/Edge `v20` cookies cannot be imported.
- Chromium's own passkeys (Windows Hello) in windowless mode, unverified;
  vault passkeys do not depend on it.

## Verifying

- Mac: tests, clippy, `cargo xwin clippy --target x86_64-pc-windows-msvc
  --workspace --all-targets -- -D warnings`, `xtask lint`, snapshot.
- CI: the `windows` job.
- The Windows machine: each phase's build copied over and its part of
  Phase 6 run, screenshots through the nanokvm.
