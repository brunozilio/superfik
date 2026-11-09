# Windows is a first-class desktop platform, x64 first

Superfik ships on Windows with the same app, the same embedded server and
the same browser cards as on macOS: no web view, no reduced edition. What
the client on screen can do is still said by `Platform`
(`Platform::WINDOWS`), never by `cfg` below the shell.

- **x64 first** (`x86_64-pc-windows-msvc`); ARM64 later, once the engine is
  built for it.
- **Browser cards are required for launch.** A Superfik without its browser
  loses the agent-driven pages, vault logins and passkeys that set it
  apart, so the first Windows release waits for CEF on Windows rather than
  hiding the card.
- **Our own CEF, built on Windows.** The engine carries Superfik's
  patches (hardware preferences, fonts, WebRTC), so the stock CEF that
  `cef-dll-sys` would download is refused. It is built on a Windows
  machine we control (today the test machine behind the nanokvm) and
  published pinned by SHA-256, as the macOS one is.
- **Unsigned MSI (WiX) for the first release.** Per-machine install in
  `%ProgramFiles%\Superfik`. SmartScreen warns until we sign; the signing
  step is prepared behind a repository variable so it can be switched on
  without touching the workflow.
- **Where data lives.** Small, user-owned state (settings fallbacks,
  books, sessions) in Roaming `%APPDATA%\Superfik`; large or
  machine-bound data (embedding models, worktrees, browser profiles and
  caches, logs) in `%LOCALAPPDATA%\Superfik`, which never roams and keeps
  paths short.
- **Shortcuts use Ctrl.** The primary modifier is ⌘ on macOS and Ctrl on
  Windows; the Windows key is never the app's.
- **Commands run with secrets prefer Git Bash, then PowerShell.** Agents
  write POSIX shell; Git for Windows' `bash` runs it. Without it,
  PowerShell runs the command and the approval shows which shell will.
- **The system unlock is Windows Hello** where macOS uses Touch ID.

## Considered options

- *Ship without the browser first*: faster, but the first impression on
  Windows would be a lesser product; rejected.
- *Stock CEF until our build exists*: native hardware profiles would fail
  at runtime with a stock engine; rejected.
- *NSIS or MSIX*: MSI was chosen for companies deploying through GPO or
  Intune; MSIX and winget can follow.

## Consequences

- CI runs the workspace's tests on `windows-latest`, and `/verify` checks
  the Windows target from the Mac with `cargo xwin` when it is installed.
- Unix file modes (`0600`) need a Windows equivalent: files holding
  secrets get an ACL for the current user only.
- The plan, the audit and the checklist live in `docs/specs/windows.md`.
