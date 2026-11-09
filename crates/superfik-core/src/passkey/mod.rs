//! Passkeys from a vault, as the Bitwarden extension answers a page's
//! `navigator.credentials` call: which saved passkeys a request may use,
//! whether its relying party belongs to the page, and the bytes of the
//! ceremony (client data, authenticator data, attestation). Signing
//! happens where the key is kept (the backend). Pure.

mod ceremony;
mod rp;

pub use ceremony::{
    Ceremony, PublicKey, attestation_object, authenticator_data, client_data_json, credential_bytes, credential_id,
    decode,
};
pub use rp::rp_id_allowed;

use serde::{Deserialize, Serialize};

/// A passkey kept in a vault login, without its private key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPasskey {
    /// The login item that holds it.
    pub item: String,
    /// Which vault account holds it (`Bitwarden · Work`).
    pub account: String,
    /// Its id as the vault keeps it (a GUID, or `b64.` and base64url).
    pub credential: String,
    pub rp_id: String,
    pub user_name: Option<String>,
    /// Whether the page may find it without naming it.
    pub discoverable: bool,
}

/// A sign-in the user chose: passkey `credential` of `account`, for the
/// page at `origin` asking for `rp_id` with `challenge` (base64url).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasskeyUse {
    pub origin: String,
    pub rp_id: String,
    pub challenge: String,
    pub account: String,
    pub credential: String,
}

/// What answers the page's `navigator.credentials.get`, every field
/// base64url. Bound to one challenge, so it is no secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assertion {
    pub credential_id: String,
    pub client_data: String,
    pub authenticator_data: String,
    pub signature: String,
    pub user_handle: Option<String>,
}

/// A passkey the page asked to create, to keep in vault account
/// `account`. Ids and the challenge are base64url.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewPasskey {
    pub origin: String,
    pub rp_id: String,
    pub rp_name: String,
    pub challenge: String,
    pub user_id: String,
    pub user_name: String,
    pub user_display_name: String,
    /// Ids the page already knows for this account: none may be made again.
    pub excluded: Vec<String>,
    pub account: String,
}

/// What answers the page's `navigator.credentials.create`, every field
/// base64url (`public_key`: SubjectPublicKeyInfo DER, ES256).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attestation {
    pub credential_id: String,
    pub client_data: String,
    pub attestation_object: String,
    pub authenticator_data: String,
    pub public_key: String,
}

/// The passkeys among `stored` a request for `rp_id` may use: those named
/// in `allowed` (base64url ids), or the discoverable ones when it names none.
pub fn offered(stored: &[StoredPasskey], rp_id: &str, allowed: &[String]) -> Vec<StoredPasskey> {
    stored
        .iter()
        .filter(|p| p.rp_id.eq_ignore_ascii_case(rp_id))
        .filter(|p| match allowed.is_empty() {
            true => p.discoverable,
            false => credential_id(&p.credential).is_some_and(|id| allowed.contains(&id)),
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
