//! Editing keys forwarded to the composer.

/// Editing keys forwarded to the composer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditKey {
    Insert(String),
    Backspace,
    BackspaceWord,
    Delete,
    Left {
        select: bool,
    },
    Right {
        select: bool,
    },
    Home {
        select: bool,
    },
    End {
        select: bool,
    },
    /// ↑ / ↓: a line up or down. Where lines wrap is the shell's to know, so
    /// it answers with `MoveTo`; a single-line field goes to its edge.
    Up {
        select: bool,
    },
    Down {
        select: bool,
    },
    /// The caret goes to a byte offset (a click or a drag).
    MoveTo {
        offset: usize,
        select: bool,
    },
    /// Selects the word at a byte offset (a double-click).
    SelectWord(usize),
    SelectAll,
    /// ⌘Z / ⌃Z: the field's last change is taken back.
    Undo,
    /// ⌘⇧Z / ⌃⇧Z: a change taken back is made again.
    Redo,
}
