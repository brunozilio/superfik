//! Requests a client sends to a backend.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use superfik_core::project::ProjectRef;
use superfik_core::provider::ModelProvider;
use superfik_core::{
    AskId, BranchRef, BrowserId, ConnectionId, Decision, MemoryEdit, ModelOption, PermissionMode, PluginId,
    PromptRequest, PullRequestDraft, ReviewCommentDraft, ReviewVerdict, RunId, SessionRecord, UserId,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant, reason = "commands are short-lived messages, never stored in bulk")]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ClientCommand {
    /// The first message of a connection: the client's `PROTOCOL_VERSION`.
    /// Answered with `Welcome`, or an error naming both versions.
    Hello {
        version: u32,
    },
    /// The server's users; answered with `Members`.
    ListMembers,
    /// Adds user `name` as `role` (owners and admins); answered, to the
    /// sender only, with `FirstAccessCode`, and `Members` to everyone.
    AddUser {
        name: String,
        role: superfik_core::access::OrgRole,
    },
    /// A new first-access code for `user`, ending their password and
    /// sign-ins (a forgotten password); answered with `FirstAccessCode`.
    NewFirstAccessCode {
        user: UserId,
    },
    RemoveUser {
        user: UserId,
    },
    SetUserRole {
        user: UserId,
        role: superfik_core::access::OrgRole,
    },
    /// How the server is reached and what it sends with (owners and
    /// admins); answered with `ServerSettings`.
    LoadServerSettings,
    /// Changes what is given: `domain` (`Some("")` clears it) and the
    /// Resend API key (`Some("")` clears it; never sent back).
    SaveServerSettings {
        domain: Option<String>,
        resend_key: Option<String>,
    },
    /// Start a run. The client picks the id so it can track the run before
    /// the first event arrives.
    SubmitPrompt {
        run: RunId,
        request: PromptRequest,
    },
    CancelRun {
        run: RunId,
    },
    /// Answer what run `run` asked (`EngineEvent::Asked`); the run resumes.
    AnswerAsk {
        run: RunId,
        ask: AskId,
        decision: Decision,
    },
    /// Hand run `run`'s permission ask to the organization's approvers
    /// (`session`: the title of the session it belongs to).
    DelegateAsk {
        run: RunId,
        ask: superfik_core::AgentAsk,
        session: Option<String>,
    },
    /// The asks waiting for an approver (answered with `Delegated`).
    ListDelegated,
    /// An approver's answer to a delegated ask, or its requester taking it
    /// back; the requester's app hears `DelegatedAnswered`.
    AnswerDelegated {
        run: RunId,
        ask: AskId,
        decision: Decision,
    },
    /// What teammates shared with `project` and the organization
    /// (answered with `SharedMemory`).
    LoadSharedMemory {
        project: ProjectRef,
    },
    /// Share a copy of one of this member's memories in `scope`.
    ShareMemory {
        project: ProjectRef,
        scope: superfik_core::sharing::MemoryScope,
        memory: superfik_core::Memory,
    },
    /// Take shared memory `id` of `scope` back (its author, or an admin).
    UnshareMemory {
        project: ProjectRef,
        scope: superfik_core::sharing::MemoryScope,
        id: superfik_core::MemoryId,
    },
    /// The session this member has on screen (`None`: none of the
    /// organization's), for everyone's presence (`Presence`).
    Viewing {
        session: Option<superfik_core::ConversationId>,
    },
    /// The organization's policy and what this member spent this month
    /// (answered with `Policy` and `Spent`).
    GetPolicy,
    SetPolicy {
        policy: superfik_core::policy::Policy,
    },
    /// What a finished run cost (in an organization, for budgets).
    ReportUsage {
        run: RunId,
        model: String,
        cost_usd: f64,
    },
    /// Every member's spending this month (answered with `Usage`).
    ListUsage,
    /// The comments on session `session` of `project` (answered with
    /// `Comments`, when this member can see it).
    LoadComments {
        project: ProjectRef,
        session: superfik_core::ConversationId,
    },
    AddComment {
        project: ProjectRef,
        session: superfik_core::ConversationId,
        after_turn: usize,
        text: String,
    },
    /// The organization's teams (answered with `Teams`).
    ListTeams,
    CreateTeam {
        name: String,
    },
    RemoveTeam {
        team: superfik_core::TeamId,
    },
    /// Put `user` in `team` (`member`), or take them out.
    SetTeamMember {
        team: superfik_core::TeamId,
        user: UserId,
        member: bool,
    },
    /// The organization's library (answered with `Library`).
    ListLibrary,
    /// Publish a skill or agent to the library, or replace it.
    PublishToLibrary {
        item: superfik_core::library::LibraryItem,
    },
    RemoveFromLibrary {
        kind: superfik_core::library::LibraryKind,
        name: String,
    },
    /// Lay the library out on this device, so runs use it (nothing: remove it).
    InstallLibrary {
        items: Vec<superfik_core::library::LibraryItem>,
    },
    /// Read this member's own skill or agent `name` in `path`'s project
    /// or their home, to publish it (answered with `LibraryItemRead`).
    ReadLibraryItem {
        path: PathBuf,
        name: String,
    },
    /// What the browser card did with run `run`'s `EngineEvent::Browse`.
    AnswerBrowse {
        run: RunId,
        id: superfik_core::BrowseId,
        answer: Result<superfik_core::BrowserAnswer, String>,
    },
    /// Drives a browser card's page on the server (ADR 0010): answered with
    /// `Page` reports and `PageFrame`s, to the principal that opened it.
    Page(superfik_core::page::PageCall),
    /// Change what the rest of run `run` may do without asking.
    SetPermissionMode {
        run: RunId,
        mode: PermissionMode,
    },
    ListModels,
    /// Repository of a workspace directory.
    InspectWorkspace {
        path: PathBuf,
    },
    /// Skills available in a workspace directory (and the user's own).
    ListSkills {
        path: PathBuf,
    },
    /// Check out `branch` in the repository at `path`; answered with a fresh
    /// `Workspace` snapshot, or an `Error` when git refuses.
    SwitchBranch {
        path: PathBuf,
        branch: BranchRef,
    },
    /// Custom sub-agents available in a workspace directory.
    ListAgents {
        path: PathBuf,
    },
    /// Describe the git repository at `path` so a conversation can attach
    /// it; answered with a `Repository` event, or an `Error` when it is not
    /// a repository.
    InspectRepository {
        path: PathBuf,
    },
    /// Repositories of the GitHub account signed in on this machine;
    /// answered with `GitHubRepositories`.
    ListGitHubRepositories,
    /// Find `slug` on disk: among `known` checkouts, then under
    /// `clone_root`, cloning it there when absent. Answered with
    /// `RepositoryLocated` or an `Error`.
    LocateRepository {
        slug: String,
        known: Vec<PathBuf>,
        clone_root: PathBuf,
    },
    /// Open pull requests of the repository at `path`; answered with
    /// `PullRequests`.
    ListPullRequests {
        path: PathBuf,
    },
    /// Check out the head branch of pull request `number` at `path`;
    /// answered with a fresh `Workspace` snapshot, or an `Error`.
    CheckoutPullRequest {
        path: PathBuf,
        number: u64,
    },
    /// Push the branch checked out at `path` and open a pull request for
    /// it; answered with `PullRequestCreated` (and a fresh `Workspace`
    /// snapshot), or an `Error`.
    CreatePullRequest {
        path: PathBuf,
        draft: PullRequestDraft,
    },
    /// Facts, diff and comments of pull request `number`; answered with
    /// `PullRequestLoaded`.
    LoadPullRequest {
        path: PathBuf,
        number: u64,
    },
    /// Publish a review with these comments; answered with `ReviewSubmitted`.
    SubmitReview {
        path: PathBuf,
        number: u64,
        verdict: ReviewVerdict,
        body: String,
        comments: Vec<ReviewCommentDraft>,
    },
    /// Resolve or reopen a review thread; answered with `ThreadResolved`.
    ResolveThread {
        path: PathBuf,
        thread: String,
        resolved: bool,
    },
    /// The memory of the project at `path`; answered with `Memory`.
    LoadMemory {
        path: PathBuf,
    },
    /// Search the memory of the project at `path` (words and meaning);
    /// answered with `MemorySearch`. Only the latest pending search runs.
    SearchMemory {
        path: PathBuf,
        query: String,
    },
    /// Tidy the memory of the project at `path` with an agent run of
    /// `model` (merges, corrections, removals); the run streams as `Run`
    /// events and its changes arrive as `Memory`, undoable once.
    OptimizeMemory {
        run: RunId,
        path: PathBuf,
        model: ModelOption,
    },
    /// Restore the memory of the project at `path` as it was before its
    /// last optimisation; answered with `Memory`, or an `Error`.
    UndoMemory {
        path: PathBuf,
    },
    /// Change the memory of the project at `path` by hand; answered with
    /// `Memory`, or an `Error` when it cannot be saved.
    EditMemory {
        path: PathBuf,
        edits: Vec<MemoryEdit>,
    },
    /// The notes of the project at `path`; answered with `Notes`.
    LoadNotes {
        path: PathBuf,
    },
    /// Change the notes of the project at `path` by hand; answered with
    /// `Notes`, or an `Error` when they cannot be saved.
    EditNotes {
        path: PathBuf,
        edits: Vec<superfik_core::note::NoteEdit>,
    },
    /// The routines of the project at `path` and their reports; answered
    /// with `Routines`.
    LoadRoutines {
        path: PathBuf,
    },
    /// Change the routines of the project at `path`; answered with
    /// `Routines`, or an `Error` when they cannot be saved.
    EditRoutines {
        path: PathBuf,
        edits: Vec<superfik_core::routine::RoutineEdit>,
    },
    /// The address and token of a routine's webhook, to give the service
    /// that will call it; answered with `RoutineWebhook`, to its owner only.
    RevealWebhook {
        path: PathBuf,
        routine: superfik_core::routine::RoutineId,
    },
    /// Every channel account's link and drafts; answered with one
    /// `Channel` per account.
    ListChannels,
    /// Sends a reply an agent drafted, as `text` (the member may have
    /// edited it); answered with `Channel`.
    ApproveDraft {
        connection: superfik_core::ConnectionId,
        draft: u32,
        text: String,
    },
    /// Drops a drafted reply; answered with `Channel`.
    DiscardDraft {
        connection: superfik_core::ConnectionId,
        draft: u32,
    },
    /// The sessions kept for the project at `path`; answered with
    /// `Sessions`. An organization's server keeps them by `project` (the
    /// same for every member) and also answers `SharedSessions`.
    LoadSessions {
        path: PathBuf,
        #[serde(default)]
        project: Option<ProjectRef>,
    },
    /// Keep one session of the project at `path` for the next launch
    /// (replacing what was kept for it); only an `Error` answers.
    SaveSession {
        path: PathBuf,
        #[serde(default)]
        project: Option<ProjectRef>,
        session: Box<SessionRecord>,
    },
    /// A file of the client's computer for the member's runs: an
    /// organization's server keeps it among the member's checkouts and
    /// answers `Uploaded` with where (ADR 0010). `from` is the client's own
    /// name for it, echoed back; `data` is the file, base64.
    Upload {
        from: PathBuf,
        name: String,
        data: String,
    },
    /// This user's settings (language, theme, sounds, recents…), answered
    /// with `Settings`. The server keeps them per user as the client wrote
    /// them (ADR 0010); there is no settings file on the client.
    LoadSettings,
    /// Keep this user's settings, replacing what was kept; only an `Error`
    /// answers.
    SaveSettings {
        settings: serde_json::Value,
    },
    /// Sign this member in to GitHub through the organization's GitHub
    /// App: answered with `GitHubCode` to type at GitHub, then
    /// `GitHubSignedIn` once they did.
    SignInToGitHub,
    /// Forget this member's GitHub sign-in; answered with `GitHubSignedIn`.
    SignOutOfGitHub,
    /// The plugin catalog, what is installed and the connected accounts.
    ListPlugins,
    /// Install a catalog plugin (`folder: None`) or the plugin in `folder`.
    InstallPlugin {
        plugin: Option<PluginId>,
        folder: Option<PathBuf>,
    },
    /// Remove a plugin and forget its accounts.
    UninstallPlugin {
        plugin: PluginId,
    },
    /// Connect an account: the typed values for an API-key plugin, nothing
    /// for a plugin without sign-in or signed in through a CLI, or the
    /// browser sign-in for an OAuth plugin (answered with `AuthorizeAt`).
    Connect {
        plugin: PluginId,
        label: String,
        #[serde(default)]
        values: Vec<(String, String)>,
    },
    Disconnect {
        connection: ConnectionId,
    },
    /// The model providers and the owner's account with each; answered
    /// with `Providers(Listed)`.
    ListProviders,
    /// Connect a model provider with its API key or subscription token JSON.
    /// Browser sign-in is also available through its catalog plugin.
    /// Answered with the list or `Providers(Failed)`.
    ConnectProvider {
        provider: ModelProvider,
        key: String,
    },
    /// Download a local model (a Hugging Face id, `<org>/<name>`) onto the
    /// server; answered with `Providers(Download)` as it starts and ends.
    DownloadModel {
        id: String,
    },
    /// Forget the owner's account with a provider.
    DisconnectProvider {
        provider: ModelProvider,
    },
    /// The vault logins that belong to the page at `url` in card `browser`,
    /// from every vault account the owner connected; answered with
    /// `LoginCandidates` (names and usernames, never passwords).
    FindLogins {
        browser: BrowserId,
        url: String,
    },
    /// The values of login `item` in vault account `account`, to sign in
    /// on the page at `url`; answered with `LoginSecret` when the login
    /// still belongs to that page, else `LoginFailed`. The user picks from
    /// every vault account they connected; an agent's sign-in (`run`) uses
    /// only the accounts its session picked, after the user allows it.
    FillLogin {
        browser: BrowserId,
        url: String,
        account: String,
        item: String,
        #[serde(default)]
        run: Option<RunId>,
    },
    /// Keep a login the user just signed in with on card `browser` in
    /// vault account `account`; answered with `LoginSaved`, else
    /// `LoginFailed`.
    SaveLogin {
        browser: BrowserId,
        account: String,
        login: superfik_core::autofill::NewLogin,
    },
    /// The vault passkeys a page in card `browser` asking for `rp_id` may
    /// use (`allowed`: the ids it named, base64url), from every vault
    /// account the owner connected; answered with `PasskeyCandidates`.
    FindPasskeys {
        browser: BrowserId,
        rp_id: String,
        #[serde(default)]
        allowed: Vec<String>,
    },
    /// Sign the page's challenge with the passkey the user chose;
    /// answered with `PasskeySigned`, else `PasskeyFailed`. Only the user
    /// chooses: agents never sign in with passkeys.
    SignPasskey {
        browser: BrowserId,
        chosen: superfik_core::passkey::PasskeyUse,
    },
    /// Make the passkey the page asked for and keep it in the vault
    /// account the user chose; answered with `PasskeyCreated`, else
    /// `PasskeyFailed`.
    CreatePasskey {
        browser: BrowserId,
        new: superfik_core::passkey::NewPasskey,
    },
}

impl ClientCommand {
    /// Short name for logs; never includes prompt text.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Hello { .. } => "hello",
            Self::ListMembers => "list_members",
            Self::AddUser { .. } => "add_user",
            Self::NewFirstAccessCode { .. } => "new_first_access_code",
            Self::RemoveUser { .. } => "remove_user",
            Self::SetUserRole { .. } => "set_user_role",
            Self::LoadServerSettings => "load_server_settings",
            Self::SaveServerSettings { .. } => "save_server_settings",
            Self::SubmitPrompt { .. } => "submit_prompt",
            Self::CancelRun { .. } => "cancel_run",
            Self::AnswerAsk { .. } => "answer_ask",
            Self::DelegateAsk { .. } => "delegate_ask",
            Self::ListDelegated => "list_delegated",
            Self::AnswerDelegated { .. } => "answer_delegated",
            Self::LoadSharedMemory { .. } => "load_shared_memory",
            Self::ShareMemory { .. } => "share_memory",
            Self::UnshareMemory { .. } => "unshare_memory",
            Self::Viewing { .. } => "viewing",
            Self::GetPolicy => "get_policy",
            Self::SetPolicy { .. } => "set_policy",
            Self::ReportUsage { .. } => "report_usage",
            Self::ListUsage => "list_usage",
            Self::LoadComments { .. } => "load_comments",
            Self::AddComment { .. } => "add_comment",
            Self::ListTeams => "list_teams",
            Self::CreateTeam { .. } => "create_team",
            Self::RemoveTeam { .. } => "remove_team",
            Self::SetTeamMember { .. } => "set_team_member",
            Self::ListLibrary => "list_library",
            Self::PublishToLibrary { .. } => "publish_to_library",
            Self::RemoveFromLibrary { .. } => "remove_from_library",
            Self::InstallLibrary { .. } => "install_library",
            Self::ReadLibraryItem { .. } => "read_library_item",
            Self::AnswerBrowse { .. } => "answer_browse",
            Self::Page(_) => "page",
            Self::SetPermissionMode { .. } => "set_permission_mode",
            Self::ListModels => "list_models",
            Self::DownloadModel { .. } => "download_model",
            Self::InspectWorkspace { .. } => "inspect_workspace",
            Self::ListSkills { .. } => "list_skills",
            Self::SwitchBranch { .. } => "switch_branch",
            Self::ListAgents { .. } => "list_agents",
            Self::InspectRepository { .. } => "inspect_repository",
            Self::ListGitHubRepositories => "list_github_repositories",
            Self::LocateRepository { .. } => "locate_repository",
            Self::ListPullRequests { .. } => "list_pull_requests",
            Self::CheckoutPullRequest { .. } => "checkout_pull_request",
            Self::CreatePullRequest { .. } => "create_pull_request",
            Self::LoadPullRequest { .. } => "load_pull_request",
            Self::SubmitReview { .. } => "submit_review",
            Self::ResolveThread { .. } => "resolve_thread",
            Self::LoadMemory { .. } => "load_memory",
            Self::EditMemory { .. } => "edit_memory",
            Self::SearchMemory { .. } => "search_memory",
            Self::OptimizeMemory { .. } => "optimize_memory",
            Self::UndoMemory { .. } => "undo_memory",
            Self::LoadNotes { .. } => "load_notes",
            Self::EditNotes { .. } => "edit_notes",
            Self::LoadRoutines { .. } => "load_routines",
            Self::EditRoutines { .. } => "edit_routines",
            Self::RevealWebhook { .. } => "reveal_webhook",
            Self::ListChannels => "list_channels",
            Self::ApproveDraft { .. } => "approve_draft",
            Self::DiscardDraft { .. } => "discard_draft",
            Self::LoadSessions { .. } => "load_sessions",
            Self::SaveSession { .. } => "save_session",
            Self::ListPlugins => "list_plugins",
            Self::Upload { .. } => "upload",
            Self::LoadSettings => "load_settings",
            Self::SaveSettings { .. } => "save_settings",
            Self::SignInToGitHub => "sign_in_to_github",
            Self::SignOutOfGitHub => "sign_out_of_github",
            Self::InstallPlugin { .. } => "install_plugin",
            Self::UninstallPlugin { .. } => "uninstall_plugin",
            Self::Connect { .. } => "connect",
            Self::Disconnect { .. } => "disconnect",
            Self::ListProviders => "list_providers",
            Self::ConnectProvider { .. } => "connect_provider",
            Self::DisconnectProvider { .. } => "disconnect_provider",
            Self::FindLogins { .. } => "find_logins",
            Self::FillLogin { .. } => "fill_login",
            Self::SaveLogin { .. } => "save_login",
            Self::FindPasskeys { .. } => "find_passkeys",
            Self::SignPasskey { .. } => "sign_passkey",
            Self::CreatePasskey { .. } => "create_passkey",
        }
    }
}

#[cfg(test)]
mod tests {
    use superfik_core::{Effort, EngineKind, ModelOption, WorkspaceId};

    use super::*;

    fn request() -> PromptRequest {
        PromptRequest {
            workspace: WorkspaceId::new(),
            cwd: PathBuf::from("/repo"),
            prompt: "Build a sky".into(),
            model: ModelOption::new(EngineKind::Native, "claude-opus-5-5", "Opus 5.5"),
            effort: Effort::High,
            repositories: vec![],
            skills: vec![],
            disabled_skills: Vec::new(),
            references: vec![],
            notes: vec![],
            resume: None,
            command: None,
            handoff: None,
            memory: None,
            permission: Default::default(),
            output_style: None,
            connections: vec![],
            plugins: None,
            browser: None,
            credentials: Default::default(),
        }
    }

    fn session() -> SessionRecord {
        SessionRecord {
            id: superfik_core::ConversationId::new(),
            title: Some("Sky".into()),
            started_unix: 1,
            turns: vec![],
            engine_session: None,
            model: "claude-opus-5-5".into(),
            model_account: None,
            effort: Effort::High,
            archived: true,
            repositories: vec![],
            pull_request: None,
            references: vec![],
            agents: vec![],
            research_items: vec![],
            connections: vec![],
            notes: vec![],
            visibility: Default::default(),
        }
    }

    fn round_trip(command: &ClientCommand) -> ClientCommand {
        let json = serde_json::to_string(command).expect("serialize");
        serde_json::from_str(&json).expect("deserialize")
    }

    #[test]
    fn every_command_round_trips() {
        let run = RunId::new();
        let commands = [
            ClientCommand::Hello { version: crate::PROTOCOL_VERSION },
            ClientCommand::ListMembers,
            ClientCommand::AddUser { name: "ana".into(), role: superfik_core::access::OrgRole::Member },
            ClientCommand::NewFirstAccessCode { user: UserId::new() },
            ClientCommand::RemoveUser { user: UserId::new() },
            ClientCommand::SetUserRole { user: UserId::new(), role: superfik_core::access::OrgRole::Admin },
            ClientCommand::LoadServerSettings,
            ClientCommand::SaveServerSettings { domain: Some("superfik.acme.io".into()), resend_key: None },
            ClientCommand::SubmitPrompt { run, request: request() },
            ClientCommand::CancelRun { run },
            ClientCommand::AnswerAsk {
                run,
                ask: superfik_core::AskId("r1".into()),
                decision: superfik_core::Decision::Answer(vec![vec![0, 2]]),
            },
            ClientCommand::DelegateAsk {
                run,
                ask: superfik_core::AgentAsk {
                    id: superfik_core::AskId("p1".into()),
                    kind: superfik_core::AskKind::Permission {
                        tool: "Bash".into(),
                        subject: "cargo publish".into(),
                        rememberable: false,
                    },
                },
                session: Some("Release".into()),
            },
            ClientCommand::ListDelegated,
            ClientCommand::ListLibrary,
            ClientCommand::ListTeams,
            ClientCommand::LoadComments {
                project: ProjectRef::Remote("github.com/a/b".into()),
                session: superfik_core::ConversationId::new(),
            },
            ClientCommand::AddComment {
                project: ProjectRef::Remote("github.com/a/b".into()),
                session: superfik_core::ConversationId::new(),
                after_turn: 2,
                text: "Looks good".into(),
            },
            ClientCommand::CreateTeam { name: "Design".into() },
            ClientCommand::RemoveTeam { team: superfik_core::TeamId::new() },
            ClientCommand::SetTeamMember { team: superfik_core::TeamId::new(), user: UserId::new(), member: true },
            ClientCommand::Viewing { session: Some(superfik_core::ConversationId::new()) },
            ClientCommand::GetPolicy,
            ClientCommand::ListUsage,
            ClientCommand::SetPolicy {
                policy: superfik_core::policy::Policy {
                    models: Some(vec!["claude-sonnet-5-5".into()]),
                    max_mode: Some(PermissionMode::AcceptEdits),
                    monthly_budget_usd: Some(50.0),
                },
            },
            ClientCommand::ReportUsage { run, model: "claude-opus-5-5".into(), cost_usd: 0.25 },
            ClientCommand::RemoveFromLibrary { kind: superfik_core::library::LibraryKind::Agent, name: "r".into() },
            ClientCommand::ReadLibraryItem { path: "/repo".into(), name: "motion".into() },
            ClientCommand::InstallLibrary {
                items: vec![superfik_core::library::LibraryItem {
                    kind: superfik_core::library::LibraryKind::Skill,
                    name: "motion".into(),
                    body: "---\nname: motion\n---".into(),
                    author_name: "Olga".into(),
                }],
            },
            ClientCommand::LoadSharedMemory { project: ProjectRef::Remote("github.com/a/b".into()) },
            ClientCommand::UnshareMemory {
                project: ProjectRef::Remote("github.com/a/b".into()),
                scope: superfik_core::sharing::MemoryScope::Organization,
                id: superfik_core::MemoryId(3),
            },
            ClientCommand::AnswerDelegated {
                run,
                ask: superfik_core::AskId("p1".into()),
                decision: superfik_core::Decision::Allow,
            },
            ClientCommand::AnswerBrowse {
                run,
                id: superfik_core::BrowseId("b1".into()),
                answer: Ok(superfik_core::BrowserAnswer::text("Example Domain")),
            },
            ClientCommand::SetPermissionMode { run, mode: PermissionMode::Plan },
            ClientCommand::ListModels,
            ClientCommand::DownloadModel { id: "mlx-community/Qwen3.8-27B-8bit".into() },
            ClientCommand::InspectWorkspace { path: "/repo".into() },
            ClientCommand::ListSkills { path: "/repo".into() },
            ClientCommand::SwitchBranch { path: "/repo".into(), branch: BranchRef::remote("spike") },
            ClientCommand::ListAgents { path: "/repo".into() },
            ClientCommand::InspectRepository { path: "/other".into() },
            ClientCommand::ListGitHubRepositories,
            ClientCommand::ListPullRequests { path: "/repo".into() },
            ClientCommand::CheckoutPullRequest { path: "/repo".into(), number: 42 },
            ClientCommand::CreatePullRequest {
                path: "/repo".into(),
                draft: PullRequestDraft { title: "Sky".into(), ..PullRequestDraft::default() },
            },
            ClientCommand::LoadPullRequest { path: "/repo".into(), number: 5 },
            ClientCommand::SubmitReview {
                path: "/repo".into(),
                number: 5,
                verdict: ReviewVerdict::Approve,
                body: String::new(),
                comments: vec![],
            },
            ClientCommand::ResolveThread { path: "/repo".into(), thread: "T1".into(), resolved: true },
            ClientCommand::LocateRepository {
                slug: "acme/rocket".into(),
                known: vec!["/repo".into()],
                clone_root: "/w".into(),
            },
            ClientCommand::LoadSessions {
                path: "/repo".into(),
                project: Some(ProjectRef::Remote("github.com/a/b".into())),
            },
            ClientCommand::SaveSession { path: "/repo".into(), project: None, session: Box::new(session()) },
            ClientCommand::ListPlugins,
            ClientCommand::SignInToGitHub,
            ClientCommand::SignOutOfGitHub,
            ClientCommand::LoadSettings,
            ClientCommand::SaveSettings { settings: serde_json::json!({"theme": "dark", "onboarded": true}) },
            ClientCommand::Upload { from: "/Users/olga/sky.png".into(), name: "sky.png".into(), data: "AAEC".into() },
            ClientCommand::InstallPlugin { plugin: Some(PluginId("linear".into())), folder: None },
            ClientCommand::InstallPlugin { plugin: None, folder: Some("/p".into()) },
            ClientCommand::UninstallPlugin { plugin: PluginId("linear".into()) },
            ClientCommand::Connect {
                plugin: PluginId("context7".into()),
                label: "me".into(),
                values: vec![("api_key".into(), "k".into())],
            },
            ClientCommand::Disconnect { connection: ConnectionId::new() },
            ClientCommand::ListProviders,
            ClientCommand::ConnectProvider { provider: ModelProvider::Anthropic, key: "sk-ant-x".into() },
            ClientCommand::DisconnectProvider { provider: ModelProvider::Anthropic },
            ClientCommand::FindLogins { browser: BrowserId::new(), url: "https://a.com/login".into() },
            ClientCommand::FillLogin {
                browser: BrowserId::new(),
                url: "https://a.com/login".into(),
                account: "Bitwarden · Superfik".into(),
                item: "A".into(),
                run: Some(run),
            },
            ClientCommand::SaveLogin {
                browser: BrowserId::new(),
                account: "Bitwarden · Superfik".into(),
                login: superfik_core::autofill::NewLogin {
                    name: "a.com".into(),
                    url: "https://a.com/login".into(),
                    username: "bruno".into(),
                    password: "p".into(),
                },
            },
        ];
        for command in &commands {
            assert_eq!(&round_trip(command), command);
        }
    }

    #[test]
    fn commands_are_adjacently_tagged() {
        let json = serde_json::to_value(ClientCommand::ListModels).expect("serialize");
        assert_eq!(json, serde_json::json!({"type": "list_models"}));
        let cancel = serde_json::to_value(ClientCommand::CancelRun { run: RunId::new() }).expect("serialize");
        assert_eq!(cancel["type"], "cancel_run");
        assert!(cancel["data"]["run"].is_string());
        assert_eq!(ClientCommand::CancelRun { run: RunId::new() }.name(), "cancel_run");
    }
}
