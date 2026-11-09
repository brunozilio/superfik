//! What the Server pane is written with and sends: its fields, the
//! request the shell signs in with, and the actions the reducer takes.

use superfik_core::UserId;
use superfik_core::access::OrgRole;

use crate::state::EditKey;

/// A value written in the Server pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServerField {
    Address,
    Name,
    Code,
    Password,
    Domain,
    ResendKey,
    NewUser,
}

impl ServerField {
    /// What it shows when empty (examples, not words: never translated).
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Address => "superfik.acme.io",
            Self::Name => "ana",
            Self::Code => "XXXX-XXXX-XXXX",
            Self::Password | Self::ResendKey => "••••••••••",
            Self::Domain => "superfik.acme.io",
            Self::NewUser => "username",
        }
    }

    /// Whether what is typed is hidden.
    pub fn secret(self) -> bool {
        matches!(self, Self::Password | Self::ResendKey | Self::Code)
    }
}

/// What the shell needs to sign in to a server. Its `Debug` hides the
/// secrets.
#[derive(Clone, PartialEq, Eq)]
pub struct JoinRequest {
    /// As typed: a domain, `host:port`, or an address with its scheme.
    pub address: String,
    pub name: String,
    pub password: String,
    /// The first-access code, the first time.
    pub code: Option<String>,
    /// The user allowed plain HTTP to this address (`server_urls`).
    pub insecure: bool,
}

impl std::fmt::Debug for JoinRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JoinRequest")
            .field("address", &self.address)
            .field("name", &self.name)
            .field("first_access", &self.code.is_some())
            .field("insecure", &self.insecure)
            .finish_non_exhaustive()
    }
}

/// Where the app is connected, as the shell reported it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pub address: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerAction {
    Focus(ServerField),
    Edit(EditKey),
    /// Enter: what the focused field belongs to.
    Submit,
    /// Tab (`true`) or ⇧Tab: the next field of the same card.
    Step(bool),
    /// Escape: leave the field.
    Blur,
    /// Between signing in with a password and the first access.
    ToggleFirstAccess,
    Join,
    /// Join over plain HTTP after all: the user accepts that the password
    /// travels in clear to the address written.
    AllowInsecure,
    Leave,
    /// The shell's answer to `JoinServer` (or, at launch, the server it
    /// reconnected to).
    Joined(Result<Joined, String>),
    /// The shell went back to this computer's server.
    Left,
    AddUser,
    /// The role a new user gets.
    NewUserRole(OrgRole),
    /// A new first-access code for this user. Users are named by id, not
    /// row: the list is sorted again whenever the server sends it.
    NewCode(UserId),
    /// Admin, or back to member, for this user.
    ToggleAdmin(UserId),
    Remove(UserId),
    CopyCode,
    DismissCode,
    /// Save the domain and Resend key written.
    SaveSettings,
}
