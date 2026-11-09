# Enterprise foundations (phase 0)

> **History.** The license service, Sofik accounts, seats and SaaS tenants
> described below were removed when Superfik became open source (ADR
> 0017); a server now keeps its own users. Kept as the record of how the
> server took shape.

Prepare the code for a shared server without changing what a person sees.
Decisions: `docs/adr/0001`–`0006`. Vocabulary: `GLOSSARY.md`. After this
phase the app behaves exactly as today (snapshots unchanged); the seams a
server needs exist and are tested.

## Out of scope

The server itself, `RemoteBackend`, sign-in, the license service, Stripe,
runners, sharing UI, SSO/SCIM. They are phase 1+.

## 1. Core: who and where (`superfik-core`)

- Ids: `OrgId`, `TeamId`, `ProjectId` beside `UserId` in `ids.rs`.
- `Principal::User(UserId)` becomes `Principal::Member(Member)`, where
  `Member { user: UserId, org: OrgId }`. `LocalOwner` stays and belongs to
  the implicit local organization (`OrgId::LOCAL`).
  `Principal::org()` answers the organization of either.
- `access` module (pure): `OrgRole { Owner, Admin, Member, Guest }`,
  `ProjectRole { Maintainer, Contributor, Viewer }`, and
  `Ability` — what a command needs (`Read`, `Run`, `Configure`, `Administer`).
  `fn allows(org: OrgRole, project: Option<ProjectRole>, need: Ability) -> bool`.
- `Visibility { Private, Shared(Vec<Audience>), Project }` and
  `MemoryScope { Personal, Project, Team(TeamId), Organization }`, with
  `fn can_see(...)` / `fn can_write(...)` rules. Not used by the app yet;
  their rules are what phase 2 builds on, so they are tested now.
- `ProjectRef`: what identifies a project — `Remote(url)` normalised
  (`git@github.com:a/b.git` ≡ `https://github.com/a/b`) or `Local(PathBuf)`
  for a folder with no remote. Pure normalisation, tested.

## 2. Protocol (`superfik-protocol`)

- `PROTOCOL_VERSION` and `ClientCommand::Hello { version }` /
  `ServerEvent::Welcome { version, member }` (the local backend answers at
  once). A mismatched version is a clear error, not a parse failure.
- `ClientCommand::ability()` maps every command to the `Ability` it needs
  (exhaustive `match`, so a new command must decide).
- Addressing: the handler sends `Addressed { to: Audience, event }`
  through the `Outbox`, `Audience = Principal | Run(RunId) | Project(ProjectId)`.
  The local backend delivers everything to its one client; a server will
  fan out by subscription. Every current `send` site names its audience.

## 3. Backend stores (`superfik-backend`)

- `SessionStore`, `MemoryStore`, `PluginStore`, `SecretStore` take a
  `StoreKey { org, owner, project }` instead of `(&Principal, &Path)`.
  `owner_key`/`project_key` become `StoreKey`'s path. For `LocalOwner` the
  path stays `local/<project>` so existing data is read as before — a test
  pins that layout.
- `LocalAuthorizer` keeps admitting only the local owner. A new
  `RoleAuthorizer` (behind a `Roles` lookup trait) implements
  `ClientCommand::ability()` + `access::allows`; tested with a fake lookup,
  not wired yet.

## 4. Seams for later phases (traits only, no implementation)

- `IdentityProvider` (sign-in, ADR 0003).
- `LicenseAuthority` (current license, renew) and a pure
  `License::state(now) -> Valid | Grace | Expired` with
  `fn admits(seats_in_use)` (ADR 0006). Signature checking uses
  `ed25519-dalek` with a test key.
- `Runner` (start, answer, cancel a run), implemented by today's in-process
  engine path (ADR 0001).

## Tests

- Core: role × ability table; visibility and scope rules; `ProjectRef`
  normalisation; license validity, grace and seats with an injected clock.
- Protocol: every command has an ability; `Hello` version mismatch;
  `Envelope` and `Addressed` round-trip through serde.
- Backend: local store layout unchanged; `RoleAuthorizer` allows and
  forbids per role; local backend still delivers every event.
- `/verify` green and every snapshot identical to `main`.

## Status

Done: core ids and `Principal::Member` (`principal.rs`), `access`,
`sharing` (visibility and memory scopes, in one module), `ProjectRef`
(`project.rs`), `ClientCommand::ability` (`protocol/ability.rs`),
`Hello`/`Welcome`, `Recipient`/`Addressed` through the `Outbox`,
`RoleAuthorizer` + `Roles`, and the `superfik-licensing` crate (license,
plans, grace, renewal, Ed25519 signatures, `LicenseAuthority`).

Moved to phase 1, where they are first used (no speculative code):
`StoreKey` keyed by `ProjectId` (stores already separate organizations,
since a member's folder names their organization), `IdentityProvider` and
`Runner`.

## Phase 1 status

Done: embedded server for local mode (`superfik-server`, `Hub`); network
transport (`/ws`, bearer tokens) and `RemoteBackend`; `Hybrid` routing
(runs, checkouts, plugins and memory on the device; sessions and members
on the organization's server, `ClientCommand::home`); accounts
(`superfik-identity`: set-up, invitations, argon2 passwords, tokens,
roles, removal, `FileAccounts`); `/auth/set-up`, `/auth/sign-in`,
`/auth/join`; the self-hosted binary, configuration, Docker image and
`docs/self-hosting.md`; the license checked at start, read-only past the
grace period (`Licensed`), hourly renewal (`renewal`, `HttpAuthority`,
contract in `license-service.md`); member commands over `/ws`; the audit
log (`audit.jsonl`); Settings › Organization (members, removal).

Also done since: the license service (brunozilio/superfik-license:
Checkout, webhooks, installations, renewal; Stripe sandbox products
created, a real sandbox Checkout opened); the Docker image validated
(trixie); joining from Settings › Organization (address, e-mail,
password; membership in the Keychain; the backend becomes `Hybrid`
without a restart); inviting from the pane (link to the server's
`/join` page, `SUPERFIK_PUBLIC_URL`). (All of the password path —
set-up, invitation codes, passwords, server tokens, the join sheet and
the Keychain membership — was later removed: members sign in only with
their Sofik account, ADR 0009.)

The license service runs at `licenses.superfik.com` (Cloudflare Workers +
D1, Stripe sandbox), checked end to end. Local mode has a 30-day trial,
then reads only until licensed.

Since then: buying the Personal plan from the app (Checkout, the
installation kept in the Keychain, renewed on its own), later moved to
the Sofik console (`accounts.sofik.ai`) with the rest of the organization
and subscription management; Sofik's public key
is a constant in the source, in every build; plugin secrets
on a server are sealed in the data volume (`SealedSecretStore`). A real
purchase inside a release build is still to be tried end to end.

## Phase 2 status (collaboration)

Done:

- **Sharing sessions.** `/share` makes a session visible to the project.
  Others see it under "Shared with you" and open it read-only. Writing in
  it continues it in a private copy whose first prompt carries the
  transcript.
- **Turn authors.** In an organization each turn names who asked.
- **Delegated approvals.** "Ask an admin" on a permission ask. Owners and
  admins answer from Settings › Organization, and the requester's
  desktop resumes the run.
- **Shared memory.** Project and organization scopes. Members share a
  memory with the project from the explorer; admins may write the
  organization's scope. Every prompt recalls it.
- **Library.** Admins `/publish` a skill or agent; every desktop lays it
  out as the `org` plugin.
- **Presence.** Each desktop reports the session on screen, and timeline
  rows say who else is there.

Since then:

- **Teams.** Admins type `/team <name>` to make a team, and set who is in
  it with switches in Settings › Organization. `/share <team>` shares a
  session with that team.
- **Comments.** `/comment <text>` on a started or shared session. Only
  members who can see the session read the comments or hear new ones.
  They show in the transcript after the turn they follow.

Deferred:

- Team memory (`MemoryScope::Team`): it needs shared memory sent per
  member, not one list for everyone.
- A UI to share memory with the organization's scope (the protocol
  allows it).
- Comments anchored to nodes or diff lines.

After an architecture review, the organization's events reach only active
members who may read them; guests and the open sockets of removed members
are left out.

## Phase 3 status (governance)

Done:

- **Policy.** Owners and admins set the loosest permission mode, the
  allowed models and a monthly budget per member in Settings ›
  Organization. Every app applies it and so does its own runner.
- **Usage.** Each completed run reports its cost. Admins see each
  member's spending this month.
- **Audit export.** `GET /admin/audit?since=` serves JSON lines to owners
  and admins, for a SIEM.
- **Two-step sign-in.** Now the Sofik account's (a code e-mailed at each
  sign-in); the server's TOTP page was removed (ADR 0009).
- **MDM.** A configuration profile (or `managed.json`) can require
  joining before any work. (It no longer sets the server: that comes
  from the Sofik account.)

Deferred: a managed update channel (the app has no updater of its own
yet; releases ship as signed DMGs); requiring two-step for everyone
(policy flag); a fuller admin console (teams, per-project roles in the
UI).

## Phase 4 status (whole company)

Done:

- **Server runs.** `/server` moves a session's runs to the organization's
  server. The server keeps a checkout per member and project and uses
  the organization's model key. Admins allow it in the policy. A hosted
  server now refuses every command meant for a member's device.
- **Business connectors.** Atlassian (Jira, Confluence) and Intercom
  join Notion and Linear in the catalog, over their official remote MCP
  servers.

Deferred:

- **Spaces.** Projects without a repository, kept on the server. They
  build on server runs, but need a workspace that is not a local folder
  throughout the app.
- **More connectors.** Asana and HubSpot need pre-registered OAuth
  clients; our sign-in only does dynamic registration. Slack and Google
  Drive have no official remote MCP server.
- **Per-run sandboxes** (gVisor, Firecracker). Today the container is the
  sandbox.
- **Per-area templates and non-developer wording.**
- **Windows.** The seams are in place, but there is no Windows build to
  test on.

## Phase 5 status (SaaS)

Done: `SUPERFIK_SAAS_DOMAIN` runs many organizations in one process
(`tenants`). Each has its own data folder, accounts, workers and stores
(`tenant::open`, also what a self-hosted server runs). A request reaches
the tenant its subdomain names. The platform adds tenants and sets their
seats with `POST /platform/tenants` and its own token. A member of one
tenant is nobody at another.

Deferred: the license service calling `/platform/tenants` from its Stripe
webhooks (in brunozilio/superfik-license); per-tenant model keys and
quotas at the platform level; SOC 2.

## Order of work

1. Core ids, `Principal::Member`, `access`, `ProjectRef` (tdd).
2. `ClientCommand::ability`, `Hello`/`Welcome`, `PROTOCOL_VERSION`.
3. `Addressed` through `Outbox`, every send site.
4. `StoreKey` through the four stores.
5. `RoleAuthorizer`, license types, `IdentityProvider`/`LicenseAuthority`/`Runner` traits.
6. Update `docs/architecture.md`.
