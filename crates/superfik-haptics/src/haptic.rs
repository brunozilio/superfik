//! What a pulse means, and how it feels.

/// AppKit's public tactile patterns (`NSHapticFeedbackPattern`): faint,
/// used only when the firmer actuator is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pattern {
    Generic,
    Alignment,
    LevelChange,
}

/// How hard a pulse strikes on the trackpad's own actuator: one of its
/// waveforms (MultitouchSupport accepts 1–6, 15 and 16), struck `repeats`
/// times in a quick burst. One strike is the hardware's ceiling; a burst is
/// what makes a pulse unmistakable mid-drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Strike {
    pub actuation: i32,
    pub repeats: u32,
}

impl Strike {
    pub const LIGHT: Strike = Strike { actuation: 6, repeats: 1 };
    pub const MEDIUM: Strike = Strike { actuation: 6, repeats: 2 };
    pub const FIRM: Strike = Strike { actuation: 6, repeats: 3 };
}

/// What happened under the hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Haptic {
    /// A press became a drag: the node came loose.
    Lift,
    /// A dragged node met an obstacle and stopped against its edge.
    Contact,
    /// A dragged node's edge or centre lined up with another node's.
    Align,
    /// A slider moved to the next discrete level.
    Level,
    /// A gesture passed the point where letting go commits it (or came back).
    Threshold,
}

impl Haptic {
    pub const ALL: [Haptic; 5] = [Haptic::Lift, Haptic::Contact, Haptic::Align, Haptic::Level, Haptic::Threshold];

    pub fn pattern(self) -> Pattern {
        match self {
            Haptic::Lift | Haptic::Contact => Pattern::Generic,
            Haptic::Align => Pattern::Alignment,
            Haptic::Level | Haptic::Threshold => Pattern::LevelChange,
        }
    }

    /// Bumping into something is the firmest; passing lines and levels,
    /// which happen often, the lightest.
    pub fn strike(self) -> Strike {
        match self {
            Haptic::Contact => Strike::FIRM,
            Haptic::Lift | Haptic::Threshold => Strike::MEDIUM,
            Haptic::Align | Haptic::Level => Strike::LIGHT,
        }
    }
}
