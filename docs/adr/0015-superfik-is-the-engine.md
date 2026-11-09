# Superfik is the engine; no agent CLI runs underneath

Supersedes ADR 0014.

Runs no longer start the Claude Code CLI, Codex or any other agent CLI.
The agent loop is ours (`superfik-native`, `EngineKind::Native`): it calls
the model provider's API itself, runs its tools as Rust functions in the
server's process, and emits the same `EngineEvent`s, so the reducer, the
protocol and the canvas do not change.

- **Providers are APIs behind `ModelApi`.** Anthropic Messages, OpenAI
  (Responses for Codex models) and Chat Completions for local models.
  HTTP sits behind a trait and every provider is tested against captured
  streams. Accounts are API keys kept on the server in the Superfik Vault
  or the system store (ADR 0011); a provider's consumer subscription is
  not used outside its own clients.
- **Local models run on MLX, Qwen first.** `mlx_lm.server` started on
  demand behind the `Inference` trait (from ADR 0014's work), spoken to
  as Chat Completions. Apple silicon only until another runtime sits
  behind the same trait.
- **The system prompt is ours** (`superfik-native::prompt`), in English,
  answering in the user's language. It loads `SUPERFIK.md` (the user's,
  then the project's), the project's memory through `memory_search`, and
  names Superfik, never another product.
- **Tools are ours.** Files (Read, Write, Edit, Glob, Grep), Bash in a
  process `Tree`, sub-agents, skills, plan mode, asks through the ask
  card, and the app's MCP servers named `mcp__superfik_<server>__<tool>`.
  Plugins' MCP servers are reached by our MCP client.
- **Scheduling stays local.** Schedules, triggers and webhooks are
  Routines (ADR 0012) on the user's or the organization's server; the
  agent drives them through tools with the same schema as before, and no
  cloud of ours runs them.
- **The vault is the Superfik Vault.** Agents see one credential
  interface (request, autofill, list, release, verification codes);
  Bitwarden is today's implementation behind `VaultProvider`, 1Password
  and others follow.

## Consequences

- Session continuity, compaction and context measurement are ours to
  build (`superfik-native::sessions`), no longer `--resume`, `/compact`
  and `/context`.
- The `claude_code` adapter and the gateway's role in front of it are
  removed once the native engine covers what the canvas uses; until then
  both engines sit in the `EngineRegistry`.
- Server-side features of one provider (Anthropic's web search) are not
  used: web search and fetch go through the app's own browser or a plain
  HTTP fetch.

## Considered options

- *Claude Code for every model* (ADR 0014): the prompt, tool names,
  memory and instruction files stay the CLI's, not ours; rejected.
- *One adapter per CLI*: each brings its own tools and transcript, and
  the app's features would be rebuilt per engine; rejected.
