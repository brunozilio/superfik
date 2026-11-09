# Runs execute on runners, not on the server

_Superseded by ADR 0010: runs execute on the server the client is
connected to; there is no separate runner._

A shared server keeps state and rules (sessions, memory, plugins, secrets,
policies, audit), but a run executes on a **runner**: the member's desktop
(their local checkouts, as today) or an ephemeral sandbox the server starts.
Both speak the same contract, so the reducer and the engines never learn
which one ran. We rejected "server only" (loses the local repo, the reason
developers adopt us) and "desktop only" (no governance, no runs for people
without a checkout, no runs while the laptop is closed).

## Consequences

- A workspace stops being a local path: a **Project** has an identity
  (its git remote, or none); the path is a detail of a desktop runner.
- Model credentials belong to the organization and reach a runner per run.
- The browser card stays with the client, as it already does.
