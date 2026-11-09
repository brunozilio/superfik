//! What the client running this session can do (ADR 0010). The desktop
//! can do everything; a browser tab has no speakers we may start on our
//! own, no trackpad actuator, no Keychain, no other browser's cookies and
//! no native dialogs, and the browser keeps its own shortcuts. The reducer
//! never asks for what the platform lacks, and the views hide it, so
//! nothing below the shell needs a `cfg`.

/// The modifier that makes a key a shortcut: ⌘ on macOS, Ctrl on Windows
/// and Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primary {
    Command,
    Control,
}

impl Primary {
    /// How the key is written before a shortcut's letter (`⌘N`, `Ctrl+N`).
    /// Key names are not translated.
    pub fn label(self) -> &'static str {
        match self {
            Self::Command => "⌘",
            Self::Control => "Ctrl+",
        }
    }
}

/// The capabilities of the client on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platform {
    /// The shortcut modifier (`input::keys::for_primary`).
    pub primary: Primary,
    /// UI sound cues (`Effect::Sound`).
    pub sound: bool,
    /// Trackpad pulses.
    pub haptics: bool,
    /// The Get Started screen on first launch.
    pub get_started: bool,
    /// Touch ID before a kept sign-in is used.
    pub touch_id: bool,
    /// Bringing logins over from another browser on this computer.
    pub import_logins: bool,
    /// Native open dialogs (a folder for a workspace). Files to upload are
    /// asked for everywhere: the web through the browser's file picker.
    pub native_dialogs: bool,
    /// Pointer and keys reach a browser card's page (the web's run on the
    /// server).
    pub page_input: bool,
    /// Browser cards can show a web page: CEF on macOS, the server's pages
    /// on the web. Without them no card opens and agents' browser calls
    /// are answered at once.
    pub pages: bool,
    /// The app may take every shortcut; off where the browser keeps its own.
    pub browser_shortcuts: bool,
    /// The voice agent: a microphone and speech models on this computer.
    pub voice: bool,
}

impl Platform {
    /// The macOS desktop.
    pub const DESKTOP: Self = Self {
        primary: Primary::Command,
        voice: true,
        sound: true,
        haptics: true,
        get_started: true,
        touch_id: true,
        import_logins: true,
        native_dialogs: true,
        page_input: true,
        pages: true,
        browser_shortcuts: true,
    };

    /// The Windows desktop (ADR 0013): Ctrl makes shortcuts, no trackpad
    /// actuator, and other browsers' logins and web pages (CEF) are not
    /// there yet.
    pub const WINDOWS: Self = Self {
        primary: Primary::Control,
        haptics: false,
        touch_id: false,
        import_logins: false,
        page_input: false,
        pages: false,
        ..Self::DESKTOP
    };

    /// The Linux desktop: Ctrl makes shortcuts, as on Windows; no trackpad
    /// actuator and no system unlock before a kept sign-in. Web pages run
    /// in CEF and logins come over from other browsers, as on macOS.
    pub const LINUX: Self = Self { page_input: true, pages: true, import_logins: true, ..Self::WINDOWS };

    pub const WEB: Self = Self {
        primary: Primary::Command,
        sound: false,
        haptics: false,
        get_started: false,
        touch_id: false,
        import_logins: false,
        native_dialogs: false,
        // Pages run on the server; the tab sends them its input.
        page_input: true,
        pages: true,
        browser_shortcuts: false,
        // The models run on the device, which a tab is not.
        voice: false,
    };
}

impl Default for Platform {
    fn default() -> Self {
        Self::DESKTOP
    }
}

#[cfg(test)]
mod tests {
    use superfik_browser::import::BrowserKind;

    use super::*;
    use crate::state::{Action, Effect, PopoverKind, Session};

    fn on(platform: Platform) -> Session {
        Session { platform, ..Session::default() }
    }

    #[test]
    fn the_desktop_can_do_everything() {
        assert_eq!(Session::default().platform, Platform::DESKTOP);
    }

    #[test]
    fn the_web_makes_no_sound() {
        let mut desktop = on(Platform::DESKTOP);
        let mut web = on(Platform::WEB);
        let open = || Action::OpenPopover(PopoverKind::Model);
        assert!(desktop.apply(open(), 0.0).iter().any(|e| matches!(e, Effect::Sound(_))));
        assert!(!web.apply(open(), 0.0).iter().any(|e| matches!(e, Effect::Sound(_))));
        assert_eq!(web.popover, Some(PopoverKind::Model), "the action itself still happens");
    }

    #[test]
    fn the_web_never_shows_get_started() {
        let mut web = on(Platform::WEB);
        web.apply(Action::ShowGetStarted, 0.0);
        assert!(!web.get_started);
    }

    #[test]
    fn windows_reads_no_other_browsers_logins_yet() {
        let mut windows = on(Platform::WINDOWS);
        windows.logins.sources = vec![BrowserKind::Chrome];
        let effects = windows.apply(Action::ImportLogins(BrowserKind::Chrome), 0.0);
        assert!(!effects.iter().any(|e| matches!(e, Effect::ImportLogins(_))), "{effects:?}");
        assert_eq!(Platform::WINDOWS.primary, Primary::Control);
        let mut sounding = on(Platform::WINDOWS);
        let open = Action::OpenPopover(PopoverKind::Model);
        assert!(sounding.apply(open, 0.0).iter().any(|e| matches!(e, Effect::Sound(_))), "it still has speakers");
    }

    #[test]
    fn linux_takes_ctrl_and_has_no_trackpad_or_system_unlock() {
        let linux = Platform::LINUX;
        assert_eq!(linux.primary, Primary::Control);
        assert!(!linux.haptics && !linux.touch_id);
        assert!(linux.sound && linux.native_dialogs && linux.browser_shortcuts);
    }

    #[test]
    fn linux_opens_web_pages_and_windows_not_yet() {
        let mut linux = on(Platform::LINUX);
        let effects = linux.apply(Action::OpenBrowser, 0.0);
        assert!(linux.browser().is_some(), "a card opens");
        assert!(effects.iter().any(|e| matches!(e, Effect::Browser(_))), "{effects:?}");
        assert_eq!((Platform::LINUX.page_input, Platform::WINDOWS.pages), (true, false));
    }

    #[test]
    fn linux_brings_logins_over_from_other_browsers() {
        let mut linux = on(Platform::LINUX);
        linux.logins.sources = vec![BrowserKind::Chrome];
        let effects = linux.apply(Action::ImportLogins(BrowserKind::Chrome), 0.0);
        assert!(effects.iter().any(|e| matches!(e, Effect::ImportLogins(BrowserKind::Chrome))), "{effects:?}");
    }

    #[test]
    fn the_web_never_imports_logins() {
        let mut web = on(Platform::WEB);
        web.logins.sources = vec![BrowserKind::Chrome];
        let effects = web.apply(Action::ImportLogins(BrowserKind::Chrome), 0.0);
        assert!(!effects.iter().any(|e| matches!(e, Effect::ImportLogins(_))), "{effects:?}");
        assert!(web.logins.importing.is_none());
    }
}
