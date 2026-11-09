# Agents operate the product after it ships: routines, channels, autonomy

A developer who ships alone then has to support, announce and sell it, and
most products die there. Superfik's agents already know the code, the
project's memory and the member's accounts, so they should also **operate**
the product. Our edge over helpdesks and social schedulers is closing the
loop they cannot: a customer reports a problem on a channel, the agent
answers from the code and memory, a bug becomes an issue and a fix, and the
customer is told when it ships.

First customer: the solo developer. Three primitives make this possible:

- **Routine**: a run started without a human prompt, by a **schedule** or a
  **trigger** (a message arrived, a webhook, a release, an alert). It reuses
  everything a prompt run has (memory, plugins, vault, handoffs, policy) and
  carries a budget. Its rules (next firing, what fires) are pure, with time
  passed in.
- **Channel**: a plugin capability that receives and sends messages
  (WhatsApp, e-mail, Instagram, X, LinkedIn), behind a `Channel` trait.
  Messages belong to a **Contact** and an **Exchange**.
- **Autonomy**, per routine and channel: **Draft** (default: a member
  approves in the operations inbox), **Bounded** (sends inside rules: hours,
  amounts, kinds of reply) and **Auto**. Every message sent is audited with
  its routine, run and approver.

## Where they run

The same rule as ADR 0001/0002: routines run on the organization's server.
In local mode that is the desktop, so they run only while the app is open,
and the app says so. A server in Docker on a VPS runs them around the clock
and the desktop connects to it remotely. Superfik does not host runners yet:
one machine per customer is too expensive for now.

Channels that open their own outbound connection (IMAP, polling, the
unofficial WhatsApp client) work in local mode without a public address.
Official Meta APIs need a webhook, so they need a server reachable from the
internet. Where an API is hostile or expensive (X, a person's LinkedIn), a
local agent may act through its signed-in browser card instead.

A routine may also have a **webhook**: `POST /hooks/<id>` on the server,
with the routine's token as a bearer, starts it with the body. Anyone who
learns the address can write that body, so the token lives with the
server's secrets (never in the book, a prompt or a log) and is compared in
constant time; an unknown address and a wrong token answer the same 404;
bodies are capped (64 KiB) and each routine takes six calls a minute. The
body reaches the model fenced as untrusted content it must not obey, as
channel messages do; the routine's autonomy, not the caller, decides what
the agent may do. Webhooks need a server reachable from the internet, so
the desktop alone has none.

Messages may carry files both ways (up to 16 MB). An agent sends only a
file from its run's project or one the account received, never any path
on the server.

### The official channels

The adapters for the official APIs are built. Each is a
`superfik_channels` `Opener`/`Channel` over an `Http` seam and is tested
against scripted answers and fixtures in each provider's documented
shape, never against a real account. Their credentials are an
`api_key` plugin account kept in the `SecretStore`. Providers call
`/hooks/channels/<connection>` next to the routines' webhooks, and each
provider's signature is checked in constant time. An unknown account
and a bad signature both get the same 404. Each kind's send ceilings
stay below its API's limits, and Meta's 24-hour reply window is a pure
rule (`ChannelKind::may_answer`) checked before a send is queued.
`docs/architecture.md` (Channels) describes each adapter.

None has run against a live account yet. What only the member (or we,
as the app's publisher) can do:

- **Official WhatsApp (Cloud API).** Needs a Meta Business account with
  business verification, a number registered to the API, a system
  user's permanent token, and a Meta app whose webhook points at the
  account's address on a server reachable over HTTPS (ADR 0007). The
  webhook subscribes to `messages`, plus `smb_message_echoes` when the
  number is also on the Business app.
  - Not built: messages outside the 24-hour window need pre-approved
    templates. The agent is told it cannot send there.
  - Not built: Meta's messaging tiers. A new number may open 250
    conversations a day, which is already the ceiling.
- **Instagram (Graph API).** Needs a professional account linked to a
  Facebook Page, and a Meta app through App Review for
  `instagram_manage_messages` and `instagram_manage_comments` (and
  `pages_messaging`), with the same public webhook. DMs follow the
  24-hour window; the `HUMAN_AGENT` tag (seven days) is not used.
  - Not built: sending files, because the API takes them only from a
    public URL.
- **X (API v2).** Needs a paid tier: Basic at least, since Free cannot
  read mentions or DMs. The app needs read, write and Direct Message
  permissions and its OAuth 1.0a keys. Polling works without a public
  address. The Account Activity webhook is optional, needs its own
  (paid) access, and has to be registered and subscribed through X's
  API.
  - Not built: OAuth 2.0 with PKCE (its tokens need refreshing, and a
    refreshed token cannot be written back to the account from the
    link yet).
  - Not built: sending and receiving files.
- **LinkedIn.** Needs the Community Management API, which LinkedIn
  grants to approved apps only, and a page admin's token. That token
  expires after 60 days, and refresh tokens go to approved partners
  only, so the member reconnects the account.
  - Not open to apps: comments and messages on a person's profile, and
    private messages to a page. Where an API is closed, a local agent
    may use the browser card, signed in.
  - The organization notifications webhook is optional: polling reads
    comments without it.
- **Everywhere.** The member gives the provider the account's webhook
  address, copied from Settings. Superfik does not register it through
  each provider's API yet.

## Considered and rejected

- **Our own helpdesk, CRM or post scheduler.** We operate on top of them
  through plugins; building them is not where the code context helps.
- **Publishing on its own by default.** Speaking in public for a customer is
  the largest risk; Draft is the default until a member loosens it.
- **Hosting runners now.** Revisit with the SaaS.

## Consequences

- WhatsApp is offered both ways. The unofficial client breaks WhatsApp's
  terms and can get the number banned: it is opt-in, warned about,
  rate-limited and always on the member's own number; the official Cloud API
  remains the safe path.
- Meta (business verification, app review), X (paid API) and LinkedIn
  (company pages) gate their APIs. The code arrived in that order:
  e-mail and unofficial WhatsApp, then official WhatsApp, Instagram, X,
  LinkedIn. Turning each one on is the member's (or our app's) approval
  with the provider, as listed above.
- Order of work: routines and the operations inbox first, piloted on
  production upkeep (an alert becomes a triaged issue and a draft fix);
  then channels, for release announcements and customer support.
