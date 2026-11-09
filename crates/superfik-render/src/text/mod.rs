//! Text shaping and layout on top of cosmic-text, with bundled Inter and
//! fallback faces for CJK (`fallback`).

mod fallback;
mod layout;
mod spans;
pub(crate) mod system;

pub use fallback::{FallbackFaces, NoFaces, Script, SystemFaces};
pub use layout::{Flow, StyleRun, TextLayout, TextLine, TextStyle};
pub use system::{FontFamily, FontWeight, TextSystem};
