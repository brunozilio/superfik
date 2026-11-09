# 0016 — API keys and subscriptions are separate provider plugins

Status: accepted (2026-11-07)

The provider contracts are implemented in Rust (`superfik-plugins/src/providers`)
so they run in Superfik's native engine and use the existing plugin UI.

The catalog exposes OpenAI API, ChatGPT Subscription, Claude Subscription and
Anthropic API as four independently connected plugins. API keys and OAuth tokens
have separate credentials and model identities. Catalogs come from the connected
account, including pagination, filters and upstream fallback behavior.

The backend handles PKCE and loopback callbacks. Credentials remain in its
SecretStore, and rotated refresh tokens are saved. Native runs carry a live,
redacted credential handle that re-reads that account before requests; a client
cannot supply that handle over the protocol.

This supersedes the API-key-only connection decision in ADR 0015 and its blanket
restriction on provider-specific prompt preludes: the subscription adapters apply
the upstream preludes, while the native engine still supplies Superfik's tools,
agent loop and project instructions. Local MLX execution is unchanged.

See [provider-plugins](../provider-plugins.md) for use and verification.
