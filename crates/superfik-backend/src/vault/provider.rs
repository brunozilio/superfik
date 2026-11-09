//! The seam between the vault tools and a kind of vault. A provider only
//! lists one scope's items with their values; asking, running, hiding
//! values and the MCP tools are the same for every kind. Adding a vault is
//! a [`VaultKind`] variant, a [`VaultProvider`] and a catalog manifest.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use superfik_core::VaultKind;
use superfik_core::autofill::{LoginUri, NewLogin};

use super::bitwarden::{Bitwarden, SystemBitwarden};
use crate::plugins::Secrets;

/// One vault account a run may use: a scope (a Bitwarden folder, a
/// 1Password vault) and the secrets its connection keeps.
#[derive(Clone)]
pub struct VaultAccount {
    /// What the user calls it (`Bitwarden · Work`).
    pub title: String,
    pub kind: VaultKind,
    /// The part of the vault the account opens.
    pub scope: String,
    /// The connection's secrets (a master password, a service token).
    pub secrets: Secrets,
}

impl std::fmt::Debug for VaultAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultAccount").field("title", &self.title).field("scope", &self.scope).finish_non_exhaustive()
    }
}

/// One vault item: its values by field name (`username`, `password`,
/// `notes`, custom fields) and, for a login, the addresses it was saved
/// for.
#[derive(Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub values: BTreeMap<String, String>,
    pub uris: Vec<LoginUri>,
}

impl std::fmt::Debug for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item")
            .field("name", &self.name)
            .field("fields", &self.values.keys())
            .field("uris", &self.uris)
            .finish()
    }
}

pub trait VaultProvider: Send + Sync {
    /// The items of `account`'s scope. `session` carries what the provider
    /// keeps between calls of one run (an unlocked session key); it starts
    /// empty and is dropped with the run. Errors are read by the agent, so
    /// they never hold a secret.
    fn items(&self, account: &VaultAccount, session: &mut Option<String>) -> Result<Vec<Item>, String>;

    /// The logins saved for `url` anywhere in the vault `account` opens,
    /// beyond its scope: what the user's own fills in the browser card
    /// pick from, as the Bitwarden extension does. Agents keep to
    /// [`items`](Self::items).
    fn logins(&self, account: &VaultAccount, session: &mut Option<String>, _url: &str) -> Result<Vec<Item>, String> {
        self.items(account, session)
    }

    /// Brings a session kept for a while up to date with the vault's
    /// server (items added or changed elsewhere since it was opened).
    fn refresh(&self, _account: &VaultAccount, _session: &str) -> Result<(), String> {
        Ok(())
    }

    /// Keeps `login` in `account`'s scope.
    fn save(&self, account: &VaultAccount, _session: &mut Option<String>, _login: &NewLogin) -> Result<(), String> {
        Err(format!("{} cannot keep new logins", account.kind.name()))
    }

    /// Every passkey kept anywhere in the vault `account` opens, with its
    /// private key: the user picks one in the browser card.
    fn passkeys(&self, _account: &VaultAccount, _session: &mut Option<String>) -> Result<Vec<VaultPasskey>, String> {
        Ok(Vec::new())
    }

    /// Keeps a new passkey: on the vault's login for its account and site
    /// when there is one, else on a new login in `account`'s scope.
    fn keep_passkey(
        &self,
        account: &VaultAccount,
        _session: &mut Option<String>,
        _new: &KeptPasskey,
    ) -> Result<(), String> {
        Err(format!("{} cannot keep passkeys", account.kind.name()))
    }
}

/// A passkey just made, with what the vault shows beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptPasskey {
    pub passkey: VaultPasskey,
    pub rp_name: String,
    pub user_display_name: String,
    /// When it was made, RFC 3339.
    pub created: String,
}

/// A passkey as the vault keeps it, private key included; it never leaves
/// the backend ([`Debug`] hides the key).
#[derive(Clone, PartialEq, Eq)]
pub struct VaultPasskey {
    /// The login item that holds it.
    pub item: String,
    /// Its id as the vault keeps it (a GUID, or `b64.` and base64url).
    pub credential: String,
    pub rp_id: String,
    pub user_name: Option<String>,
    /// The account's id at the relying party, base64url.
    pub user_handle: Option<String>,
    pub discoverable: bool,
    /// The P-256 private key, PKCS#8, base64 or base64url.
    pub key: String,
}

impl std::fmt::Debug for VaultPasskey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultPasskey")
            .field("item", &self.item)
            .field("credential", &self.credential)
            .field("rp_id", &self.rp_id)
            .finish_non_exhaustive()
    }
}

/// A provider per kind of vault.
#[derive(Clone, Default)]
pub struct VaultProviders(HashMap<VaultKind, Arc<dyn VaultProvider>>);

impl std::fmt::Debug for VaultProviders {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

impl VaultProviders {
    /// The real vaults on this machine.
    pub fn system() -> Self {
        Self::default().with(VaultKind::Bitwarden, Arc::new(Bitwarden::new(Arc::new(SystemBitwarden))))
    }

    pub fn with(mut self, kind: VaultKind, provider: Arc<dyn VaultProvider>) -> Self {
        self.0.insert(kind, provider);
        self
    }

    pub fn get(&self, kind: VaultKind) -> Option<&Arc<dyn VaultProvider>> {
        self.0.get(&kind)
    }
}
