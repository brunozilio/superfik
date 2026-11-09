# Claude Code is the engine for every model; other providers go through our gateway

Superseded by ADR 0015: Superfik is the engine.

Runs always use the Claude Code CLI, whoever serves the model's tokens.
`ModelOption::provider` (`ModelProvider`) says who serves it: `Anthropic`
(the CLI's own sign-in), `Local` (an open model on this computer) or
`Codex` (the user's ChatGPT subscription, as Codex uses it).

- **The gateway speaks Anthropic's Messages API.** A model not served by
  Anthropic is reached through the app's gateway, a loopback server
  (`superfik-gateway`) the CLI is pointed at with `ANTHROPIC_BASE_URL` and
  a bearer token bound to the run (`PromptRequest::gateway`, never
  serialized, revoked on the terminal event). The gateway translates to
  what each provider speaks: Chat Completions for local models, the
  Responses API for Codex.
- **Every tier is the chosen model.** The CLI asks for Haiku, Sonnet or
  Opus by name for sub-agents and background calls; the adapter sets all
  of them (and `CLAUDE_CODE_SUBAGENT_MODEL`) to the chosen model so
  nothing leaves for Anthropic. A gateway model without a gateway fails
  the run instead.
- **Local models run on MLX, as a process.** The gateway downloads models
  from Hugging Face (`mlx-community`) into app data, installs `mlx-lm` in
  its own environment with `uv`, and runs `mlx_lm.server` for the model in
  use behind an `Inference` trait, unloading it when idle. MLX is Apple
  silicon only; other systems offer no local provider until they get a
  runtime behind the same trait.
- **Codex uses the user's own ChatGPT sign-in**, read from Codex's
  `auth.json` and renewed without fighting the Codex CLI. It serves the
  local owner only for now; members of an organization would need their
  own sign-in kept on the server (ADR 0011).
- **A conversation belongs to one provider.** Changing provider starts a
  fresh engine session: one provider cannot read another's signed thinking.

## Consequences

- What only Anthropic serves (server-side web search, prompt caching,
  exact effort semantics) is lost on other providers; `/context` reports
  what the gateway estimates.
- The terms under which a ChatGPT subscription may be used outside
  OpenAI's clients are the user's to check.

## Considered options

- *A native adapter per CLI* (Codex, …): each brings its own tools,
  permissions and transcript format, and the app's features (asks,
  sub-agents, memory, plugins) would be rebuilt per engine; rejected.
- *An external proxy* (CLIProxyAPI and the like): fast, but a third-party
  binary handling the user's tokens, outside our tests; rejected.
- *MLX in process (`mlx-rs`)*: no Python, but every architecture, chat
  template and tool-call format would be ours to write; deferred.
