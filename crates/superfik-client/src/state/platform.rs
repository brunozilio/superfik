//! What the client running this session can do (ADR 0010). The desktop
//! can do everything; a browser tab has no speakers we may start on our
//! own, no trackpad actuator, no Keychain, no other browser's cookies and
//! no native dialogs, and the browser keeps its own shortcuts. The reducer
//! never asks for what the platform lacks, and the views hide it, so
//! nothing below the shell needs a `cfg`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primary {
    Command,
    Control,
}

impl Primary {
    pub fn label(self) -> &'static str {
        match self {
            Self::Command => "⌘",
            Self::Control => "Ctrl+",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platform {
    pub primary: Primary,
    pub sound: bool,
    pub haptics: bool,
    pub get_started: bool,
    pub touch_id: bool,
    pub import_logins: bool,
    pub native_dialogs: bool,
    pub page_input: bool,
    pub pages: bool,
    pub browser_shortcuts: bool,
    pub voice: bool,
}

impl Platform {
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

    pub const WINDOWS: Self = Self {
        primary: Primary::Control,
        haptics: false,
        touch_id: false,
        import_logins: false,
        page_input: false,
        pages: false,
        ..Self::DESKTOP
    };

    pub const LINUX: Self = Self { page_input: true, pages: true, import_logins: true, ..Self::WINDOWS };

    pub const WEB: Self = Self {
        primary: Primary::Command,
        sound: false,
        haptics: false,
        get_started: false,
        touch_id: false,
        import_logins: false,
        native_dialogs: false,
        page_input: true,
        pages: true,
        browser_shortcuts: false,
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
