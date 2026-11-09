//! The seam between the app and a browser engine.

use superfik_core::page::PageCall;
use superfik_core::{BrowseId, BrowserId, BrowserOp};

use crate::{PageEvent, PageInput, Profile};

/// A command for the host. Hosts may queue them: the real one applies them
/// on its next [`BrowserHost::pump`].
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// Start a page at `url`, `size` page pixels at `scale` pixels per CSS
    /// pixel, in `profile`.
    Open {
        id: BrowserId,
        url: String,
        profile: Profile,
        size: (u32, u32),
        scale: f32,
    },
    Close(BrowserId),
    Navigate(BrowserId, String),
    Back(BrowserId),
    Forward(BrowserId),
    Reload(BrowserId),
    Stop(BrowserId),
    Resize {
        id: BrowserId,
        size: (u32, u32),
        scale: f32,
    },
    /// Whether the page has the keyboard (shows its caret, takes keys).
    Focus(BrowserId, bool),
    Input(BrowserId, PageInput),
    /// Puts cookies in the page's profile (a session brought over).
    SetCookies {
        id: BrowserId,
        cookies: Vec<crate::import::Cookie>,
    },
    /// Deletes every cookie of the page's profile.
    ClearCookies(BrowserId),
    /// Signs in with a login from the vault, on the page at `url` only
    /// (same origin and path); the page answers with
    /// `PageEvent::LoginFilled`. The values go to the page and nowhere else.
    FillLogin {
        id: BrowserId,
        url: String,
        fill: superfik_core::autofill::LoginFill,
    },
    /// Answers the page's passkey request `request`
    /// (`PageEvent::PasskeyRequested`).
    AnswerPasskey {
        id: BrowserId,
        request: u64,
        reply: crate::passkey::PasskeyReply,
    },
    /// An agent's operation; the page answers with `PageEvent::Answered`.
    Agent {
        id: BrowserId,
        request: BrowseId,
        op: BrowserOp,
    },
}

impl Call {
    /// The call for a page on the server, when it can travel there. Vault
    /// fills, passkeys and imported cookies are the desktop's own for now.
    pub fn remote(self) -> Option<PageCall> {
        Some(match self {
            Self::Open { id, url, profile, size, scale } => PageCall::Open { id, url, profile, size, scale },
            Self::Close(id) => PageCall::Close(id),
            Self::Navigate(id, url) => PageCall::Navigate(id, url),
            Self::Back(id) => PageCall::Back(id),
            Self::Forward(id) => PageCall::Forward(id),
            Self::Reload(id) => PageCall::Reload(id),
            Self::Stop(id) => PageCall::Stop(id),
            Self::Resize { id, size, scale } => PageCall::Resize { id, size, scale },
            Self::Focus(id, focused) => PageCall::Focus(id, focused),
            Self::Input(id, input) => PageCall::Input(id, input),
            Self::ClearCookies(id) => PageCall::ClearCookies(id),
            Self::Agent { id, request, op } => PageCall::Agent { id, request, op },
            Self::SetCookies { .. } | Self::FillLogin { .. } | Self::AnswerPasskey { .. } => return None,
        })
    }

    /// The host's call for what a client asked of a page on the server;
    /// `None` for what the server answers itself (`Refresh`).
    pub fn from_remote(call: PageCall) -> Option<Self> {
        Some(match call {
            PageCall::Open { id, url, profile, size, scale } => Self::Open { id, url, profile, size, scale },
            PageCall::Close(id) => Self::Close(id),
            PageCall::Navigate(id, url) => Self::Navigate(id, url),
            PageCall::Back(id) => Self::Back(id),
            PageCall::Forward(id) => Self::Forward(id),
            PageCall::Reload(id) => Self::Reload(id),
            PageCall::Stop(id) => Self::Stop(id),
            PageCall::Resize { id, size, scale } => Self::Resize { id, size, scale },
            PageCall::Focus(id, focused) => Self::Focus(id, focused),
            PageCall::Input(id, input) => Self::Input(id, input),
            PageCall::ClearCookies(id) => Self::ClearCookies(id),
            PageCall::Agent { id, request, op } => Self::Agent { id, request, op },
            PageCall::Refresh(_) => return None,
        })
    }
}

/// The latest picture of a page, on the app's GPU device.
#[derive(Debug, Clone)]
pub struct Frame {
    pub view: wgpu::TextureView,
    pub size: (u32, u32),
    /// The texture's format (whether its pixels are sRGB-encoded).
    pub format: wgpu::TextureFormat,
    /// Changes whenever the page paints.
    pub generation: u64,
}

/// A browser engine the app drives. Every method is cheap; the work
/// happens in `pump`.
pub trait BrowserHost {
    /// Starts the engine ahead of the first page. Call it before the
    /// window toolkit's loop runs: an engine starting under it can swallow
    /// the window's events (CEF does on macOS).
    fn warm_up(&mut self) {}

    fn send(&mut self, call: Call);

    /// Returns what pages reported (and keeps the engine working while a
    /// page is open). Call it outside the window toolkit's event dispatch.
    fn pump(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<(BrowserId, PageEvent)>;

    fn frame(&self, id: BrowserId) -> Option<Frame>;

    /// Whether any page is open or opening (the app then pumps often).
    fn is_active(&self) -> bool;

    /// Stops the engine's own loop work until the next `pump`. Call it
    /// before a native modal dialog: the dialog's nested run loop would
    /// otherwise fire the engine's timer inside the toolkit's dispatch.
    fn suspend(&mut self) {}
}

/// No engine: calls are dropped and nothing is ever painted.
#[derive(Debug, Default, Clone, Copy)]
pub struct Unavailable;

impl BrowserHost for Unavailable {
    fn send(&mut self, _call: Call) {}

    fn pump(&mut self, _device: &wgpu::Device, _queue: &wgpu::Queue) -> Vec<(BrowserId, PageEvent)> {
        Vec::new()
    }

    fn frame(&self, _id: BrowserId) -> Option<Frame> {
        None
    }

    fn is_active(&self) -> bool {
        false
    }
}

/// Records calls and replays scripted events, for tests.
#[derive(Debug, Default)]
pub struct Recorder {
    pub calls: Vec<Call>,
    /// Returned (and emptied) by the next `pump`.
    pub events: Vec<(BrowserId, PageEvent)>,
}

impl BrowserHost for Recorder {
    fn send(&mut self, call: Call) {
        self.calls.push(call);
    }

    fn pump(&mut self, _device: &wgpu::Device, _queue: &wgpu::Queue) -> Vec<(BrowserId, PageEvent)> {
        std::mem::take(&mut self.events)
    }

    fn frame(&self, _id: BrowserId) -> Option<Frame> {
        None
    }

    fn is_active(&self) -> bool {
        let opened = self.calls.iter().filter(|c| matches!(c, Call::Open { .. })).count();
        let closed = self.calls.iter().filter(|c| matches!(c, Call::Close(_))).count();
        opened > closed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_that_travel_come_back_unchanged_and_vault_fills_never_leave() {
        let id = BrowserId::new();
        let open =
            Call::Open { id, url: "https://a.test".into(), profile: Profile::Ephemeral, size: (8, 8), scale: 2.0 };
        assert_eq!(Call::from_remote(open.clone().remote().expect("travels")), Some(open));
        assert_eq!(Call::ClearCookies(id).remote(), Some(PageCall::ClearCookies(id)));
        assert_eq!(Call::SetCookies { id, cookies: vec![] }.remote(), None);
        assert_eq!(Call::from_remote(PageCall::Refresh(id)), None, "the server answers it itself");
    }
}
