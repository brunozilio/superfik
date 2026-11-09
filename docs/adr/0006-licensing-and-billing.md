# Licenses are signed by our remote service; seats are billed through Stripe

> **Superseded by ADR 0017.** Superfik is open source (Apache-2.0): there are no
> licenses, plans, seats or billing, and nothing calls a license service.

Every Superfik server — embedded or self-hosted — runs under a **license**
issued by our remote license service: an Ed25519-signed document naming the
organization, its seats, its features and a short expiry. The server renews
it periodically, checks the signature offline with the public key it ships
with, and keeps working through a grace period when the service is
unreachable. A seat costs R$ 120 per period: **per month** for an
organization (a Stripe subscription whose quantity is the seat count) and
**per semester** for a personal license (one seat, local mode). Stripe
webhooks change what the service will sign.

We chose short-lived signed licenses over offline perpetual keys (no way to
end a cancelled subscription) and over a live check per request (a
self-hosted install would stop with our service).

## Consequences

- A self-hosted server reports only its active member count, never content.
- Past the grace period a server becomes read-only; data is never lost.
- An invitation beyond the licensed seats is refused.
- Local mode is a one-seat license, activated by signing in to a Superfik
  account.
