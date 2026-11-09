//! Input forwarded to a page, in page pixels (physical, top-left origin).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    /// ⌘ on macOS.
    pub command: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerButton {
    Left,
    Middle,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyPhase {
    Down,
    Up,
}

/// One key as Chromium wants it: a Windows virtual-key code (CEF uses
/// them on every platform) and the text it typed, if any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyInput {
    pub phase: KeyPhase,
    pub code: i32,
    pub text: Option<char>,
    pub modifiers: Modifiers,
}

/// The page's edit commands (⌘C, ⌘X, ⌘V, ⌘A, ⌘Z, ⌘⇧Z): a windowless
/// page never sees the menu that would send them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditCommand {
    /// The selection comes back as `PageEvent::Copied`.
    Copy,
    /// Like `Copy`, then the selection is deleted.
    Cut,
    Paste(String),
    SelectAll,
    Undo,
    Redo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PageInput {
    Move {
        x: i32,
        y: i32,
        modifiers: Modifiers,
    },
    Press {
        x: i32,
        y: i32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    Release {
        x: i32,
        y: i32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// Wheel travel in page pixels, positive down and right.
    Wheel {
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
        modifiers: Modifiers,
    },
    /// The pointer left the page.
    Leave,
    Key(KeyInput),
    /// Committed text (IME, emoji picker).
    Text(String),
    Edit(EditCommand),
}
