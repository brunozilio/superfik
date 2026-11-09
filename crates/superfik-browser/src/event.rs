//! What a page reports back to the app.

use superfik_core::page::{PageCursor, PageReport};
use superfik_core::{BrowseId, BrowserAnswer};

/// Something that happened in a page, in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageEvent {
    /// The address changed (navigation, redirect, history step).
    Address(String),
    Title(String),
    /// A load started (`true`) or finished (`false`).
    Loading(bool),
    /// Whether back and forward have anywhere to go.
    History {
        back: bool,
        forward: bool,
    },
    /// A load failed; the text is Chromium's (`net::ERR_NAME_NOT_RESOLVED`).
    Failed {
        url: String,
        error: String,
    },
    /// The page's process died; reloading brings it back.
    Crashed,
    /// The selection, after `EditCommand::Copy` or `Cut`.
    Copied(String),
    /// The cursor the page wants over it now (a link's hand, text's beam).
    Cursor(PageCursor),
    /// What a login fill (`Call::FillLogin`) came to.
    LoginFilled(superfik_core::autofill::FillOutcome),
    /// The user sent a sign-in form. The shell keeps its password; the
    /// session gets it without one.
    LoginSubmitted(crate::capture::Submitted),
    /// The page asked for a passkey; answer with `Call::AnswerPasskey`.
    PasskeyRequested(crate::passkey::PasskeyAsk),
    /// What an agent's operation (`Call::Agent`) came to.
    Answered {
        request: BrowseId,
        answer: Result<BrowserAnswer, String>,
    },
}

impl PageEvent {
    /// What a client of a page on the server hears of this event: sign-ins
    /// and passkeys stay on the server.
    pub fn report(self) -> Option<PageReport> {
        Some(match self {
            Self::Address(url) => PageReport::Address(url),
            Self::Title(title) => PageReport::Title(title),
            Self::Loading(loading) => PageReport::Loading(loading),
            Self::History { back, forward } => PageReport::History { back, forward },
            Self::Failed { url, error } => PageReport::Failed { url, error },
            Self::Crashed => PageReport::Crashed,
            Self::Copied(text) => PageReport::Copied(text),
            Self::Cursor(cursor) => PageReport::Cursor(cursor),
            Self::Answered { request, answer } => PageReport::Answered { request, answer },
            Self::LoginFilled(_) | Self::LoginSubmitted(_) | Self::PasskeyRequested(_) => return None,
        })
    }
}

impl From<PageReport> for PageEvent {
    fn from(report: PageReport) -> Self {
        match report {
            PageReport::Address(url) => Self::Address(url),
            PageReport::Title(title) => Self::Title(title),
            PageReport::Loading(loading) => Self::Loading(loading),
            PageReport::History { back, forward } => Self::History { back, forward },
            PageReport::Failed { url, error } => Self::Failed { url, error },
            PageReport::Crashed => Self::Crashed,
            PageReport::Copied(text) => Self::Copied(text),
            PageReport::Cursor(cursor) => Self::Cursor(cursor),
            PageReport::Answered { request, answer } => Self::Answered { request, answer },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_comes_back_as_the_event_it_was() {
        let event = PageEvent::History { back: true, forward: false };
        assert_eq!(PageEvent::from(event.clone().report().expect("travels")), event);
        let filled = PageEvent::LoginFilled(superfik_core::autofill::FillOutcome::Filled);
        assert_eq!(filled.report(), None, "sign-ins stay on the server");
    }
}
