//! Superfik desktop entry point.

mod app;
// The reducer and the view, shared with the web app.
use superfik_client::{state, view};

fn main() {
    // Browser pages' subprocesses (renderer, GPU…) run this same binary.
    if let Some(code) = superfik_browser::helper::run_if_helper() {
        std::process::exit(code);
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "superfik=info,warn".into()),
        )
        .init();
    bundle();
    if let Err(error) = app::run() {
        tracing::error!(%error, "superfik exited with an error");
        std::process::exit(1);
    }
}

/// On macOS, browser pages need the app to run from an `.app`: a bare
/// `cargo run` binary lays one out beside itself and continues from there.
/// Snapshots never open pages, so they stay where they are.
fn bundle() {
    #[cfg(target_os = "macos")]
    if !std::env::args().any(|a| a == "--snapshot")
        && let Err(error) = superfik_browser::bundle::relaunch_in_bundle()
    {
        tracing::warn!(%error, "running outside an app bundle: browser cards are off");
    }
}
