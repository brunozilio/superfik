//! Everything that can happen to a session.

use std::path::PathBuf;

use superfik_core::{BranchRef, CommentSide, ConnectionId, ConversationId, PluginId, ReviewVerdict};
use superfik_protocol::ServerEvent;

pub use super::edit_key::EditKey;

/// Popovers that can be open (at most one at a time).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PopoverKind {
    Model,
    Branch,
    Skills,
    /// Recently opened repositories, beside the Repository node.
    Repository,
    /// Recent repositories that can be attached to the conversation.
    AttachRepository,
    /// Open pull requests of the workspace repository.
    PullRequests,
    /// Skills taken out of the session, beside the Skills node's "+".
    AddSkill,
    /// How much the agent may do without asking, beside the composer chip.
    Permission,
    /// The vault passkeys a page's request opened, under the card's key.
    Passkeys,
    /// A plugin's accounts, beside its row in the Plugins node.
    PluginAccounts,
    /// The vault logins saved for the browser card's page, under its key.
    Logins,
    /// Where to save a sign-in the user just sent, under the same key.
    SaveLogin,
}

#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant, reason = "actions are short-lived messages, never stored in bulk")]
pub enum Action {
    BrowserProfile(super::browser_profiles::ProfileAction),
    /// Writing the wake word, or what the agent calls the user, in
    /// Settings › Voice.
    VoiceField(super::VoiceFieldAction),
    /// The Routines screen and its form (ADR 0012).
    Routines(super::RoutineAction),
    Edit(EditKey),
    Submit,
    Cancel,
    /// Answer the ask on screen (Enter, ⌘Enter, Esc or a button).
    Reply(super::Reply),
    /// Pick row `n` of the ask on screen (a click or a digit key).
    PickChoice(usize),
    /// Move the ask's highlighted row (arrow keys).
    MoveChoice(i32),
    /// How much the agent may do without asking, from now on.
    SetPermissionMode(superfik_core::PermissionMode),
    /// Summarise the active conversation's history to free context.
    CompactContext,
    /// Turn the `/` picker's page in one node (the arrows ← →, or its pager).
    PagePick(super::Carousel, i32),
    /// Run a command picked from the `/` picker or the Commands node.
    RunCommand(super::Command),
    /// Dismiss the sources found on the web.
    ClearResearch,
    SetEffort(superfik_core::Effort),
    SelectModel(usize),
    OpenPopover(PopoverKind),
    ClosePopover,
    /// Detach the attached repository at this index.
    RemoveRepository(usize),
    /// Take the workspace repository out of the session (an attached one
    /// takes its place, else the session has none).
    RemoveWorkspace,
    /// Open the GitHub repository at this index of `Session::github_choices`
    /// as the workspace, cloning it first when it is not on disk.
    OpenGitHubRepository(usize),
    /// Sign in to GitHub through the organization's server (its GitHub App).
    SignInToGitHub,
    /// Attach the GitHub repository at this index of
    /// `Session::github_attachable`, cloning it first when needed.
    AttachGitHubRepository(usize),
    /// Check out the pull request at this index of `Session::pull_requests`
    /// and work on it in the active conversation.
    SelectPullRequest(usize),
    /// Detach the conversation's pull request (the branch stays).
    RemovePullRequest,
    /// Show the review screen of the conversation's pull request.
    OpenReview,
    /// Have an agent review the conversation's pull request.
    DelegateReview,
    CloseReview,
    SelectReviewFile(usize),
    SetDiffLayout(super::DiffLayout),
    /// Select a diff line; `extend` grows the current selection.
    SelectDiffLine {
        side: CommentSide,
        line: u32,
        extend: bool,
    },
    /// Wheel deltas for the file list and the diff (down and right).
    ScrollReview {
        files: f32,
        diff: f32,
        diff_x: f32,
    },
    /// Start a comment under the selected lines.
    AddReviewComment,
    EditReviewComment(u64),
    SaveReviewComment,
    CancelReviewComment,
    DeleteReviewComment(u64),
    /// Resolve or reopen a published thread by its comment id.
    ResolveReviewThread {
        id: u64,
        resolved: bool,
    },
    /// Put the selected lines in the composer and return to the canvas.
    AskAboutSelection,
    /// Open the publish sheet with this verdict.
    BeginPublishReview(ReviewVerdict),
    /// Leave a draft out of (or back into) the outgoing review.
    ToggleOutgoingComment(u64),
    CancelPublishReview,
    /// The user confirmed the publish sheet: submit the review.
    PublishReview,
    /// Open the "open a pull request" sheet for the current branch.
    ProposePullRequest,
    /// Have the agent write the sheet's title and body.
    RequestPullRequestDraft,
    FocusPullRequestField(super::PrField),
    TogglePullRequestDraft,
    /// The user confirmed the sheet: push and create the pull request.
    ConfirmPullRequest,
    CancelPullRequest,
    /// Choose a repository on disk to attach.
    RequestRepository,
    /// A repository chosen (on disk or from the recents), to be described
    /// by the backend before it is attached.
    AddRepositoryPath(PathBuf),
    /// Take a workspace skill out of the session, or bring it back.
    RemoveSkill(String),
    AddSkill(String),
    /// Flip a paged node by this many pages (arrows, wheel).
    Page(super::Carousel, i32),
    CompleteSkill(String),
    /// Tab: completes the `/word` being typed with the text shown after the caret.
    AcceptCompletion,
    /// Move the `/` picker's highlighted row (arrow keys).
    MovePick(i32),
    AddReferences(Vec<PathBuf>),
    RemoveReferences,
    /// Show the reference at this index large, or collapse it again.
    ToggleReference(usize),
    RemoveReference(usize),
    RemoveAgent(usize),
    /// Open (or close, when open) the session sheet of an agent card.
    ToggleAgent(usize),
    CloseAgent,
    /// Scroll the open agent session back by `by` px, up to `max`.
    ScrollAgent {
        by: f32,
        max: f32,
    },
    SelectBranch(BranchRef),
    OpenWorkspace(PathBuf),
    /// Recently opened workspaces restored at launch, newest first.
    RestoreRecents(Vec<PathBuf>),
    RequestWorkspace,
    RequestReferences,
    Server(ServerEvent),
    /// Expand or collapse the steps of the turn at this index.
    ToggleSteps(usize),
    DismissNotice,
    /// Start another conversation in this workspace (⌘N).
    NewConversation,
    /// A control of the Settings screen was picked.
    ChooseSetting(super::Setting),
    /// Open the Settings screen (the gear, ⌘, or the app menu).
    OpenSettings,
    /// Back from the Settings screen to the canvas.
    CloseSettings,
    /// A section in the Settings screen's column was picked.
    ShowSettingsPane(super::SettingsPane),
    /// Settings › Server: approvals, the library.
    Organization(super::OrgAction),
    /// Settings › Server: connecting to a server, its users and settings.
    ServerLink(super::ServerAction),
    /// The app's lock (Touch ID): locked at launch, unlocking.
    Lock(super::LockAction),
    /// Updating the app: what the manifest offers, the stages, restarting.
    Update(super::UpdateAction),
    /// Preferences read from disk at launch.
    RestorePreferences(super::Preferences),
    /// What device management set, read at launch.
    Managed(super::managed::Managed),
    /// The OS switched between light and dark (or reported it at launch).
    SystemAppearance(super::Appearance),
    /// Show this conversation on the canvas.
    SelectConversation(ConversationId),
    /// Show or hide what the tool step `step` of turn `index` returned.
    ToggleStepOutput(usize, usize),
    /// Send the prompt of the failed turn at this index again ("Try again").
    RetryTurn(usize),
    /// Send what a clicked part of an agent's visual asks (`sendPrompt`).
    VisualPrompt(super::VisualPrompt),
    /// Show the session of this timeline digit (⌘1 … ⌘9, counted from 1).
    SelectShortcut(usize),
    /// Show the session beside the active one (⌃Tab / ⌃⇧Tab).
    StepConversation(super::Toward),
    /// Show the session beside the active one, stopping at the ends
    /// (scrolling over the timeline).
    ScrollConversation(super::Toward),
    /// Hide this conversation from the timeline.
    ArchiveConversation(ConversationId),
    /// Bring an archived conversation back onto the timeline's days.
    UnarchiveConversation(ConversationId),
    /// Fold or unfold the timeline's "Archived" group.
    ToggleArchived,
    /// Edit this conversation's title inline (double-click on the timeline).
    BeginRename(ConversationId),
    CommitRename,
    CancelRename,
    /// Fold or unfold a day on the timeline (its local day number).
    ToggleGroup(i64),
    /// Give keys to a memory field, or back to the composer (`None`).
    FocusMemory(Option<super::MemoryField>),
    /// Expand the Memory node into the explorer.
    OpenMemory,
    /// Escape in the memory: leave the draft, clear the search or close.
    CloseMemory,
    /// Select (or deselect) a memory on the graph or the list.
    SelectMemory(superfik_core::MemoryId),
    /// The kind the draft will be remembered as.
    SetMemoryKind(superfik_core::MemoryKind),
    /// Save the draft as a memory.
    Remember,
    /// Wheel over the explorer's list, at most to `max`.
    ScrollMemory {
        by: f32,
        max: f32,
    },
    ForgetMemory(superfik_core::MemoryId),
    /// Share a copy of a memory with everyone in the project.
    ShareMemory(superfik_core::MemoryId),
    /// Have an agent tidy the memory (merge, correct, drop).
    OptimizeMemory,
    /// Restore the memory as it was before the last optimisation.
    UndoMemory,
    /// Project notes: write, link, change.
    Note(super::notes::NoteAction),
    /// Edit this memory's text and kind in place.
    ReviseMemory(superfik_core::MemoryId),
    /// The kind the memory being edited will have.
    SetRevisionKind(superfik_core::MemoryKind),
    /// Add this connected account to the session (from the `#` picker).
    PickConnection(ConnectionId),
    /// Take this account out of the session.
    RemoveConnection(ConnectionId),
    /// Use this account for its plugin in the session (from the Plugins node).
    UseConnection(ConnectionId),
    /// Open (or close) the account select of this plugin's row.
    OpenAccountMenu(PluginId),
    /// Open this installed plugin's connect sheet.
    ConnectPlugin(PluginId),
    /// The sidebar's plug: Settings on the Integrations pane.
    OpenPlugins,
    /// Escape or back in Settings: the sheet, then the expanded card, then
    /// Settings itself.
    PluginsBack,
    SelectPlugin(PluginId),
    InstallPlugin(PluginId),
    BeginAiAccount,
    ToggleLocalModels,
    FocusLocalModel,
    DownloadLocalModel,
    ToggleLocalModelPicker,
    ChooseLocalModel(usize),
    UninstallPlugin(PluginId),
    /// Choose a plugin folder on disk to install.
    RequestPluginFolder,
    InstallPluginFolder(PathBuf),
    /// Open the "add account" sheet for this plugin.
    BeginConnect(PluginId),
    /// Give keys to the sheet's field `n` (0 is the account's name).
    FocusConnectField(usize),
    /// Tab (or ⇧Tab, `back`) moves the sheet's focus through its fields and
    /// buttons, wrapping around.
    StepConnectFocus {
        back: bool,
    },
    ConfirmConnect,
    Disconnect(ConnectionId),
    /// Copy the path of a channel account's webhook, to give the provider.
    CopyChannelHook(ConnectionId),
    /// Wheel over a plugin pane of Settings, at most to `max`.
    ScrollSettings {
        by: f32,
        max: f32,
    },
    /// Wheel over the model catalog, bounded by its visible menu.
    ScrollModels {
        by: f32,
        max: f32,
    },
    /// Show the Get Started screen (first launch).
    ShowGetStarted,
    /// "Continue" on Get Started: hide it and remember it was seen.
    DismissGetStarted,
    /// ⌘T / ⌘L: open the browser card, or select its address.
    OpenBrowser,
    CloseBrowser,
    /// Give keys to the card's address bar or page, or back (`None`).
    FocusBrowser(Option<super::BrowserFocus>),
    BrowserBack,
    BrowserForward,
    Reload,
    /// Reopen the browser card in a profile kept in memory only, or back.
    TogglePrivateBrowsing,
    /// Show the browser card over the whole window, or back on the canvas.
    ToggleBrowserExpanded,
    /// The browsers found on this machine, at launch.
    BrowserSources(Vec<superfik_browser::import::BrowserKind>),
    /// Bring a browser's logins over (Settings › Browser).
    ImportLogins(superfik_browser::import::BrowserKind),
    /// How it went: how many cookies came over, or why none did.
    LoginsImported(superfik_browser::import::BrowserKind, Result<usize, String>),
    /// Sign every card out of every site, and forget the imported logins.
    ClearBrowserCookies,
    /// Sign in on the browser card's page with its `n`th vault login.
    FillLogin(usize),
    /// Keep the sign-in the card offers in the `n`th connected vault account.
    SaveLogin(usize),
    /// Do not keep it.
    DismissSaveLogin,
    /// Sign in with the `n`th vault passkey, or ask Touch ID, a phone, a key.
    UsePasskey(usize),
    PasskeyElsewhere,
    /// What a browser card's page reported.
    BrowserPage(superfik_core::BrowserId, superfik_browser::PageEvent),
    /// The voice agent: turned on or off, or its device reported.
    Voice(super::VoiceAction),
}
