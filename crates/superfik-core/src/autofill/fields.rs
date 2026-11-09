//! A page's form fields as the read script reports them, and the words
//! that name a username field (after Bitwarden's `autofill-constants.ts`).

use serde::Deserialize;

/// One field of the page, in document order. Values are never read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PageField {
    /// The `[ref=N]` the page tagged it with, how the fill finds it again.
    #[serde(rename = "ref")]
    pub reference: u32,
    /// The input's `type`, lower case (`text`, `email`, `password`…).
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub id: String,
    pub autocomplete: String,
    pub placeholder: String,
    /// The text of its `<label>` or `aria-label`.
    pub label: String,
    /// Which `<form>` of the page holds it; `None` outside any form.
    pub form: Option<u32>,
    pub visible: bool,
    pub readonly: bool,
    pub disabled: bool,
    pub focused: bool,
}

impl PageField {
    /// Whether the user could type into it.
    pub(super) fn usable(&self) -> bool {
        self.visible && !self.readonly && !self.disabled
    }

    pub(super) fn is_password(&self) -> bool {
        self.kind == "password" && self.usable()
    }

    /// A field a username or email can go in.
    pub(super) fn takes_text(&self) -> bool {
        matches!(self.kind.as_str(), "text" | "email" | "tel" | "")
    }

    fn autocomplete_has(&self, token: &str) -> bool {
        self.autocomplete.split_ascii_whitespace().any(|t| t.eq_ignore_ascii_case(token))
    }

    /// Asks for a new password: a registration or change form.
    pub(super) fn wants_new_password(&self) -> bool {
        self.autocomplete_has("new-password")
    }

    /// Named, typed or marked as the account's username.
    pub(super) fn names_username(&self) -> bool {
        if self.autocomplete_has("username") || self.autocomplete_has("email") || self.kind == "email" {
            return true;
        }
        let words = self.words();
        !contains_any(&words, NOT_USERNAME) && contains_any(&words, USERNAME)
    }

    /// Asks for something that is not the login: a search, a code, a captcha.
    pub(super) fn names_something_else(&self) -> bool {
        self.autocomplete_has("one-time-code") || self.kind == "search" || contains_any(&self.words(), NOT_USERNAME)
    }

    /// Its attributes as one lower-case text, `-` and `_` read as spaces.
    fn words(&self) -> String {
        [&self.name, &self.id, &self.placeholder, &self.label, &self.autocomplete]
            .iter()
            .map(|s| s.to_lowercase().replace(['-', '_'], " "))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn contains_any(words: &str, keywords: &[&str]) -> bool {
    keywords.iter().any(|k| words.contains(k))
}

/// Words that name the account's login field.
const USERNAME: &[&str] = &[
    "username",
    "user name",
    "userid",
    "user id",
    "login",
    "email",
    "e mail",
    "account",
    "customer id",
    "usuario",
    "usuário",
    "nome de usuário",
    "conta",
    "identifier",
    "handle",
];

/// Words that name a field that is not the login, though it may share one
/// of the words above (`login code`, `search accounts`).
const NOT_USERNAME: &[&str] =
    &["search", "pesquis", "buscar", "captcha", "otp", "one time", "verification", "verificação", "código", "code"];
