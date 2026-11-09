# The license service lives in its own repository

> **Superseded by ADR 0017.** There is no license service any more.

The service that bills through Stripe and signs licenses is a separate
repository and deployment, not a crate of this workspace: it holds the
signing key and customer billing data, which must never ship inside the
app or a self-hosted server. It depends on `superfik-licensing` (by git)
for the `License` it signs; this workspace holds only the public key and
the `LicenseAuthority` client.
