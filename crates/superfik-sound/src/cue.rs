//! What the interface wants to say with a sound.

/// A semantic UI sound. Every [`crate::Pack`] provides a clip for each cue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cue {
    /// A primary action was taken (prompt sent).
    Button,
    /// A choice was made from a list (model, skill, branch).
    Select,
    /// A light touch: something was added or nudged.
    Tap,
    /// A character typed into the composer.
    Type,
    /// Something was removed or dismissed.
    Swipe,
    ToggleOn,
    ToggleOff,
    /// Something opened or expanded.
    TransitionUp,
    /// Something closed or collapsed.
    TransitionDown,
    /// Work finished and wants attention.
    Notification,
    /// Something went wrong or needs a decision.
    Caution,
    /// The action is not available right now.
    Disabled,
    /// A bigger success: a run with a whole team done.
    Celebration,
}

impl Cue {
    pub const ALL: [Cue; 13] = [
        Cue::Button,
        Cue::Select,
        Cue::Tap,
        Cue::Type,
        Cue::Swipe,
        Cue::ToggleOn,
        Cue::ToggleOff,
        Cue::TransitionUp,
        Cue::TransitionDown,
        Cue::Notification,
        Cue::Caution,
        Cue::Disabled,
        Cue::Celebration,
    ];

    /// Stable name, matching the file names of a pack.
    pub fn name(self) -> &'static str {
        match self {
            Cue::Button => "button",
            Cue::Select => "select",
            Cue::Tap => "tap",
            Cue::Type => "type",
            Cue::Swipe => "swipe",
            Cue::ToggleOn => "toggle_on",
            Cue::ToggleOff => "toggle_off",
            Cue::TransitionUp => "transition_up",
            Cue::TransitionDown => "transition_down",
            Cue::Notification => "notification",
            Cue::Caution => "caution",
            Cue::Disabled => "disabled",
            Cue::Celebration => "celebration",
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}
