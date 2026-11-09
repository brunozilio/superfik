//! Whether a relying party id belongs to the page that names it.

use url::Url;

/// Whether `rp_id` may be used by a page at `origin`: a secure origin
/// (HTTPS, or `localhost`), whose host is `rp_id` or a subdomain of it,
/// and `rp_id` a registrable domain (never a public suffix like `co.uk`).
pub fn rp_id_allowed(rp_id: &str, origin: &str) -> bool {
    let Ok(origin) = Url::parse(origin) else { return false };
    let Some(host) = origin.host_str().map(str::to_ascii_lowercase) else { return false };
    let rp_id = rp_id.to_ascii_lowercase();
    let local = host == "localhost";
    let secure = origin.scheme() == "https" || (local && origin.scheme() == "http");
    let within = host == rp_id || host.ends_with(&format!(".{rp_id}"));
    let registrable = local && rp_id == "localhost" || psl::domain_str(&rp_id).is_some();
    secure && within && registrable
}
