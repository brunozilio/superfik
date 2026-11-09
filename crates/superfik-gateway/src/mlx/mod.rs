//! Open models on Apple silicon through MLX (ADR 0014): `mlx-lm` in an
//! environment of the app's own, one `mlx_lm.server` per model in use.

use std::io;
use std::path::Path;
use std::time::Duration;

mod models;
mod runtime;
mod system;
mod tethered;
mod uv;

pub use models::{downloaded, repository_size};
pub use runtime::{IDLE, MlxRuntime, READY_WAIT};
pub use system::{SystemClock, SystemLauncher};

/// Installs the runtime and starts model servers.
pub trait Launcher: Send + Sync {
    fn is_installed(&self) -> bool;
    /// Installs `mlx-lm`; the reason when it cannot.
    fn install(&self) -> Result<(), String>;
    /// Downloads the Hugging Face model `id` into `dest`; the reason when
    /// it cannot. Runs until the download ends, calling `tick` every so
    /// often while it does.
    fn download(&self, id: &str, dest: &Path, tick: &mut dyn FnMut()) -> Result<(), String>;
    /// How many bytes the model `id` has on Hugging Face, when it can be read.
    fn size(&self, id: &str) -> Option<u64>;
    /// Starts a server for the model in `model_dir`.
    fn launch(&self, model_dir: &Path) -> io::Result<Box<dyn Served>>;
}

/// How a model's download goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// Installing the runtime, the first time.
    Preparing,
    /// `done` bytes are in the model's folder, of `total` when known.
    Fetching { done: u64, total: Option<u64> },
}

/// One model's server.
pub trait Served: Send {
    fn base_url(&self) -> String;
    /// Whether it answers requests yet.
    fn is_ready(&mut self) -> bool;
    fn is_running(&mut self) -> bool;
    fn stop(&mut self);
}

/// Time since some fixed start, and waiting.
pub trait Clock: Send + Sync {
    fn now(&self) -> Duration;
    fn sleep(&self, by: Duration);
}
