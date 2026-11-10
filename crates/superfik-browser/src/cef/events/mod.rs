//! When CEF does its work.
//!
//! - macOS ([`mac`]): CEF's loop work dispatches the application's queued
//!   events itself, so it runs from a run-loop timer that fires while winit
//!   waits with its handler set.
//! - Linux and Windows ([`pump`]): CEF pumps its own loop (GLib on Linux,
//!   its message window on Windows) and never takes winit's events, so the
//!   shell's pump does the work directly, between winit's dispatches.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod pump;

#[cfg(target_os = "macos")]
pub(super) use mac::WorkTimer;
#[cfg(target_os = "macos")]
pub use mac::spin;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) use pump::WorkTimer;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use pump::spin;
