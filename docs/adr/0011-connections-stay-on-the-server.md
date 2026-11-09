# Connections stay on the server; Sofik only helps connect

> **Revised by ADR 0017.** There is no Sofik service any more: connections
> stay on the server as below, and public or confidential clients are
> apps the server's operator registers (its own client id and secret, e.g.
> `SUPERFIK_GITHUB_CLIENT_ID`).

A member's connections to other services (GitHub, Linear, Mercado
Livre…) are kept by the server they use, sealed, per member and per
connection, and every command acts as the member who sent it, never as
the server. Sofik never keeps a member's tokens. We rejected keeping
connections in the Sofik account: it would make Sofik the custodian of
every customer's tokens and put Sofik in the path of every run.

So that nobody registers OAuth apps, a connection is made one of three
ways, as the provider allows, declared in the plugin's manifest:

1. **Dynamic registration** (MCP authorization): the server registers
   itself with the provider and keeps the PKCE verifier; the client opens
   the browser and relays the redirect's `code` back to the server (a
   loopback on the desktop, a page of the web app), which exchanges it.
   No Sofik involved.
2. **Public client** (no secret: device flow, PKCE): Sofik registers the
   app once; the server uses only its public client id. GitHub works this
   way, through Sofik's GitHub App and the device flow.
3. **Confidential client** (the provider needs a client secret): Sofik's
   stateless relay keeps only the app's secret, exchanges the code and
   renews tokens on the server's behalf, and hands the tokens back to the
   server (sealed to it) without keeping them.

An organization may register its own apps instead (client id and secret
on its server), bypassing Sofik entirely.

## Consequences

- Sofik is needed to make or renew a type-3 connection, never to use one.
- The client relays redirects, so a server needs no public address.
- Vault unlock secrets never leave the server.
- Webhooks need a public address; they wait for the tunnel (later).
