//! Clickable things on the canvas and the per-frame hit map.

use superfik_core::ConversationId;
use superfik_render::{Point, Rect};
use superfik_ui::components::{BrowserPart, ComposerPart};

use super::layout::NodeKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Composer(ComposerPart),
    Input,
    /// An agent card: opens its session sheet.
    Agent(usize),
    /// The close knob of the agent session sheet.
    CloseAgent,
    /// The knob on the workspace repository's card.
    RemoveWorkspace,
    Branch,
    BranchItem(usize),
    /// "Add repository" on the Repository node.
    AddRepository,
    /// A recent repository in the attach picker.
    AttachRepositoryItem(usize),
    /// "Choose repository…" in the attach picker: opens the native dialog.
    ChooseAttachedRepository,
    /// The knob on an attached repository's row.
    RemoveRepository(usize),
    /// "Pull requests" row on the Repository node.
    PullRequests,
    /// "Open pull request" row on the Repository node.
    OpenPullRequest,
    Review(ReviewTarget),
    /// The plug at the sidebar's foot: opens Settings on Integrations.
    OpenPlugins,
    /// "Review with agent" under the pull request card.
    DelegateReview,
    /// The pull request card: opens the review screen.
    OpenReview,
    /// A field of the pull request sheet.
    PullRequestField(crate::state::PrField),
    WritePullRequestWithAgent,
    TogglePullRequestDraft,
    ConfirmPullRequest,
    CancelPullRequest,
    /// A pull request in the picker (`Session::pull_requests`).
    PullRequestItem(usize),
    ModelItem(usize),
    SkillItem(usize),
    /// A row of the Commands node: `Command::ALL[i]`.
    Command(usize),
    /// The Skills node's "+": lists the skills taken out of the session.
    AddSkill,
    /// A skill in that list (`Session::addable_skills`).
    AddSkillItem(usize),
    /// The knob on a skill's row (`Session::selected_skills`).
    RemoveSkill(usize),
    /// An arrow of a paged node: one page back (-1) or on (+1).
    Page(crate::state::Carousel, i32),
    /// A row of the Plugins node: opens its account select, or connects a
    /// first account (an index into `Session::plugin_rows`).
    PluginRow(usize),
    /// A line of the open account select (into `Session::account_choices`).
    AccountChoice(usize),
    AddReference,
    /// A reference tile: opens it in the viewer, or closes the viewer.
    Reference(usize),
    /// The Context node's "Compact context" row.
    CompactContext,
    /// The viewer's scrim: closes it.
    Scrim,
    /// The viewer's close knob.
    CloseViewer,
    RemoveReference(usize),
    Close(NodeKey),
    RepositoryItem(usize),
    ChooseRepository,
    /// A GitHub repository in the open picker (`Session::github_choices`).
    GitHubRepositoryItem(usize),
    /// A GitHub repository in the attach picker (`Session::github_attachable`).
    AttachGitHubRepositoryItem(usize),
    /// "Sign in with GitHub" in a picker, on an organization's server.
    SignInToGitHub,
    /// A node's background: swallows clicks and starts drags.
    Node(NodeKey),
    /// The status line of the turn at this index (expands its steps).
    Steps(usize),
    /// "Try again" under the failed turn at this index.
    RetryTurn(usize),
    /// A clickable part of an agent's visual: sends its prompt.
    VisualPrompt(crate::state::VisualPrompt),
    /// A tool step's row: shows or hides its output (turn, step index).
    StepOutput(usize, usize),
    /// "Centre" on the canvas: brings the composer back into view.
    RecentreComposer,
    DismissNotice,
    /// A surface that swallows clicks (closes popovers elsewhere).
    Surface,
    /// A session on the timeline.
    Conversation(ConversationId),
    /// The timeline's "New session" row.
    NewConversation,
    /// The archive glyph on a hovered session row.
    ArchiveConversation(ConversationId),
    /// A day group's row on the timeline: folds its sessions.
    DayGroup(i64),
    /// The "Archived" group's row: folds its sessions.
    ArchivedGroup,
    /// An archived session's row: brings it back and shows it.
    ArchivedConversation(ConversationId),
    /// The restore glyph on a hovered archived row: brings it back only.
    UnarchiveConversation(ConversationId),
    /// The gear at the foot of the sidebar: opens the Settings screen.
    OpenSettings,
    Settings(SettingsTarget),
    /// The loop at the foot of the sidebar: opens the Routines screen.
    OpenRoutines,
    Routines(RoutinesTarget),
    /// The Memory node and its explorer.
    Memory(MemoryTarget),
    Note(NoteTarget),
    /// The ask card in the composer's place.
    Ask(AskTarget),
    /// A mode in the permission menu.
    PermissionItem(superfik_core::PermissionMode),
    /// A vault passkey in the list a page's request opened.
    PasskeyItem(usize),
    PasskeyElsewhere,
    GetStarted(GetStartedTarget),
    Lock(LockTarget),
    /// The update screen, and the sidebar's update button.
    Update(UpdateTarget),
    /// A vault login in the browser card's list.
    LoginItem(usize),
    /// "Save to …" for the `n`th vault account, in the save menu.
    SaveLoginItem(usize),
    /// "Not now", in the save menu.
    DismissSaveLogin,
    /// A control of the browser card, or its page.
    Browser(superfik_ui::components::BrowserPart),
}

/// What can be clicked on the Routines screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutinesTarget {
    /// Everywhere else on the screen: inert.
    Surface,
    Back,
    New,
    RunNow(superfik_core::routine::RoutineId),
    Toggle(superfik_core::routine::RoutineId),
    Revise(superfik_core::routine::RoutineId),
    Delete(superfik_core::routine::RoutineId),
    Field(crate::state::routines::RoutineField),
    Cadence(crate::state::routines::Cadence),
    Autonomy(superfik_core::routine::Autonomy),
    Template(superfik_core::routine::Template),
    Account(superfik_core::ConnectionId),
    /// The switch that makes it answer messages as they arrive.
    Answers,
    /// The switch that gives a saved routine a webhook.
    Webhook,
    /// Copies a call to the routine's webhook.
    CopyWebhook(superfik_core::routine::RoutineId),
    /// A drafted reply's Send and Discard.
    ApproveDraft(superfik_core::ConnectionId, u32),
    DiscardDraft(superfik_core::ConnectionId, u32),
    /// A draft's row: opens it to rewrite it.
    EditDraft(superfik_core::ConnectionId, u32),
    /// The field of the draft being rewritten.
    DraftField,
    Save,
    Cancel,
    /// A report's row: shows it whole, or folds it.
    Report(superfik_core::RunId),
    Continue(superfik_core::RunId),
}

/// What can be clicked on the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTarget {
    Profile(ProfilesTarget),
    /// Everywhere else on the screen: inert, so the canvas under it is too.
    Surface,
    Back,
    /// A section in the column at the left.
    Pane(crate::state::SettingsPane),
    /// A switch, or an option of a choice.
    Choose(crate::state::Setting),
    /// An action button (import a browser's logins, clear cookies).
    Run(crate::view::settings_screen::rows::Run),
    /// A value typed in place: a click writes in it.
    Field(crate::view::settings_screen::rows::Field),
    /// A plugin card of the Integrations or Vaults pane.
    Plugin(PluginsTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfilesTarget {
    New,
    Edit(superfik_core::browser_profiles::ProfileId),
    Delete(superfik_core::browser_profiles::ProfileId),
    Assign(Option<superfik_core::browser_profiles::ProfileId>),
    Field(superfik_core::browser_profiles::ProfileField),
    Toggle(crate::state::browser_profiles::ProfileToggle),
    WebRtc(superfik_core::browser_profiles::WebRtc),
    Save,
    Cancel,
}

/// What can be clicked on the update screen, and the sidebar's button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateTarget {
    /// Update, try again, or restart.
    Primary,
    /// Not now (an optional update).
    Close,
    /// The sidebar's button: show the screen.
    Open,
    Surface,
}

/// What can be clicked on the lock screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockTarget {
    /// Unlock with Touch ID.
    Unlock,
    /// Everywhere else: swallows clicks.
    Surface,
}

/// What can be clicked on Get Started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetStartedTarget {
    Continue,
    /// Everywhere else: swallows clicks.
    Surface,
}

/// What can be clicked on the ask card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskTarget {
    /// An option of the question on screen.
    Option(usize),
    Reply(crate::state::Reply),
}

/// What can be clicked on the Notes node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteTarget {
    /// A linked note: writes in it.
    Card(superfik_core::note::NoteId),
    /// A checklist item's box: ticks it.
    Check(superfik_core::note::NoteId, usize),
    /// The knob on a hovered note: takes it off the session.
    Unlink(superfik_core::note::NoteId),
    /// A loose note's row: links it to the session.
    Link(superfik_core::note::NoteId),
    /// The note being written: keeps writing.
    Draft,
    /// A paper swatch on the note being written (an index into `Paper::ALL`).
    Paper(usize),
    /// "New note".
    New,
}

/// What can be clicked on the Memory node and in its explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTarget {
    Search,
    /// The graph or legend on the node: expands into the explorer.
    Open,
    /// A memory's dot on the graph or its entry in the list.
    Item(superfik_core::MemoryId),
    Forget(superfik_core::MemoryId),
    /// Share a memory with the project (in an organization).
    Share(superfik_core::MemoryId),
    /// The pencil on a memory: edit its text.
    Revise(superfik_core::MemoryId),
    /// The field editing a memory's text.
    Revision,
    /// A kind for the memory being edited.
    RevisionKind(superfik_core::MemoryKind),
    /// A kind for the memory being written by hand.
    Kind(superfik_core::MemoryKind),
    /// The field for writing a memory by hand.
    Draft,
    Remember,
    Close,
    /// Have an agent tidy the memory.
    Optimize,
    /// Undo the last optimisation.
    Undo,
    /// The explorer's graph, off any dot: drops the selection.
    Graph,
    /// The explorer's background: swallows clicks.
    Surface,
}

/// What can be clicked on a plugin pane of Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginsTarget {
    AddFolder,
    /// The "Get" button of a plugin of the list, by index: installs it.
    Get(usize),
    /// Choose an AI account connection method.
    AiConnect(usize),
    LocalModels,
    LocalModelField,
    DownloadModel,
    LocalModelPicker,
    LocalModelChoice(usize),
    /// An installed plugin's row, by index: expands its card.
    Open(usize),
    /// The expanded card's row: folds it again.
    Fold,
    Uninstall,
    AddAccount,
    Disconnect(superfik_core::ConnectionId),
    /// "Copy" beside a channel account's webhook.
    CopyHook(superfik_core::ConnectionId),
    /// A field of the account sheet (0 is the name).
    Field(usize),
    Connect,
    CancelSheet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewTarget {
    Back,
    File(usize),
    Layout(crate::state::DiffLayout),
    Line {
        side: superfik_core::CommentSide,
        line: u32,
    },
    AddComment,
    AskAgent,
    Approve,
    RequestChanges,
    /// A knob on the comment with this id.
    Knob {
        comment: u64,
        knob: superfik_ui::components::AnnotationKnob,
    },
    /// Include/exclude a draft in the publish sheet.
    Outgoing(u64),
    Publish,
    CancelPublish,
    /// Inert surface (panes, headers): swallows the click.
    Surface,
}

impl Target {
    /// Pointer shape while hovering.
    pub fn is_button(self) -> bool {
        !matches!(
            self,
            Self::Input
                | Self::Surface
                | Self::Node(_)
                | Self::Scrim
                | Self::Browser(BrowserPart::Address | BrowserPart::Page)
                | Self::Review(ReviewTarget::Surface)
                | Self::Memory(
                    MemoryTarget::Search
                        | MemoryTarget::Draft
                        | MemoryTarget::Revision
                        | MemoryTarget::Graph
                        | MemoryTarget::Surface
                )
        )
    }
}

/// Interactive regions recorded while painting, topmost last. Canvas
/// entries are in canvas coordinates (they pan and zoom with the camera);
/// screen entries (the sidebar) are in window coordinates and sit on top.
#[derive(Debug, Default, Clone)]
pub struct HitMap {
    entries: Vec<(Rect, Target)>,
    screen: Vec<(Rect, Target)>,
    /// The effort meter's strip, for dragging it like a slider.
    pub effort_track: Option<Rect>,
    /// The composer text's scroll after painting, and whether it overflows
    /// (so the wheel over the input scrolls the text, not the canvas).
    pub input_scroll: Option<(f32, bool)>,
    /// The composer text as shaped and where it was painted (canvas
    /// coordinates): clicks and arrow keys measure against it.
    pub input_text: Option<(std::sync::Arc<superfik_render::TextLayout>, Point)>,
    /// The tile of the reference open in the viewer, in canvas coordinates:
    /// where the viewer grows from.
    pub viewed_tile: Option<Rect>,
    /// The Memory node, in canvas coordinates: where the explorer grows
    /// from.
    pub memory_node: Option<Rect>,
    /// The Repository node's rect (canvas coordinates): where the pull
    /// request sheet grows from.
    pub repository_node: Option<Rect>,
    /// Paged nodes, whose pages the wheel flips.
    pub carousels: Vec<(Rect, crate::state::Carousel)>,
    /// The card whose session sheet is open (canvas coordinates): where
    /// the sheet grows from.
    pub open_agent_node: Option<Rect>,
    /// The explorer's list (window coordinates) and how far it can
    /// scroll, for routing the wheel while it is open.
    pub memory_list: Option<(Rect, f32)>,
    /// The agent session sheet's body (window coordinates) and how far it
    /// can scroll back, for routing the wheel while it is open.
    pub agent_sheet: Option<(Rect, f32)>,
    /// The explorer's graph (window coordinates), for panning and zooming.
    pub memory_graph: Option<Rect>,
    /// The review screen's file list and diff panes (window coordinates),
    /// for routing the wheel while it is open.
    pub review_panes: Option<(Rect, Rect)>,
    /// A Settings plugin pane's scrolling body and how far it can scroll.
    pub settings_scroll: Option<(Rect, f32)>,
    /// The model picker and its maximum scroll, in canvas coordinates.
    pub model_scroll: Option<(Rect, f32)>,
    /// The Routines screen's scrolling body and how far it can scroll.
    pub routines_scroll: Option<(Rect, f32)>,
    /// The browser card's page (canvas coordinates): pointer input there
    /// goes to the page.
    pub browser_page: Option<(superfik_core::BrowserId, Rect)>,
    /// The browser card (canvas coordinates), which the expanded one grows from.
    pub browser_card: Option<Rect>,
    /// The expanded browser's page (window coordinates), which takes the
    /// pointer instead while it is shown.
    pub expanded_page: Option<(superfik_core::BrowserId, Rect)>,
    /// Panels open off a node (`Some(key)`) or off the composer (`None`),
    /// in canvas coordinates: they collide as part of what they hang from.
    pub attached: Vec<(Option<crate::view::layout::NodeKey>, Rect)>,
}

impl HitMap {
    pub fn add(&mut self, rect: Rect, target: Target) {
        if rect.w > 0.0 && rect.h > 0.0 {
            self.entries.push((rect, target));
        }
    }

    pub fn add_screen(&mut self, rect: Rect, target: Target) {
        if rect.w > 0.0 && rect.h > 0.0 {
            self.screen.push((rect, target));
        }
    }

    /// The target under the pointer, given in window (`screen`) and canvas
    /// coordinates.
    pub fn at(&self, screen: Point, canvas: Point) -> Option<Target> {
        let hit = |entries: &[(Rect, Target)], point: Point| {
            entries.iter().rev().find(|(rect, _)| rect.contains(point)).map(|(_, target)| *target)
        };
        hit(&self.screen, screen).or_else(|| hit(&self.entries, canvas))
    }

    /// Whether the screen point lies on a screen-space region.
    pub fn on_screen(&self, screen: Point) -> bool {
        self.screen.iter().any(|(rect, _)| rect.contains(screen))
    }

    /// How many screen regions are recorded so far.
    pub fn screen_len(&self) -> usize {
        self.screen.len()
    }

    /// Whether a screen region recorded at index `from` or later lies on
    /// the screen point (something painted after that covers it).
    pub fn screen_covers_from(&self, from: usize, screen: Point) -> bool {
        self.screen.iter().skip(from).any(|(rect, _)| rect.contains(screen))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topmost_entry_wins() {
        let mut hits = HitMap::default();
        hits.add(Rect::new(0.0, 0.0, 100.0, 100.0), Target::Surface);
        hits.add(Rect::new(10.0, 10.0, 10.0, 10.0), Target::AddReference);
        let at = |x, y| hits.at(Point::new(x, y), Point::new(x, y));
        assert_eq!(at(15.0, 15.0), Some(Target::AddReference));
        assert_eq!(at(50.0, 50.0), Some(Target::Surface));
        assert_eq!(at(150.0, 50.0), None);
    }

    #[test]
    fn screen_entries_shadow_canvas_entries() {
        let mut hits = HitMap::default();
        hits.add(Rect::new(0.0, 0.0, 100.0, 100.0), Target::Surface);
        hits.add_screen(Rect::new(0.0, 0.0, 40.0, 100.0), Target::NewConversation);
        // The camera moved the canvas: the screen point and canvas point differ.
        assert_eq!(hits.at(Point::new(10.0, 10.0), Point::new(90.0, 90.0)), Some(Target::NewConversation));
        assert_eq!(hits.at(Point::new(60.0, 10.0), Point::new(90.0, 90.0)), Some(Target::Surface));
        assert!(hits.on_screen(Point::new(10.0, 10.0)));
        assert!(!hits.on_screen(Point::new(60.0, 10.0)));
    }

    #[test]
    fn empty_rects_are_ignored() {
        let mut hits = HitMap::default();
        hits.add(Rect::new(0.0, 0.0, 0.0, 10.0), Target::Surface);
        assert_eq!(hits.at(Point::new(0.0, 5.0), Point::new(0.0, 5.0)), None);
    }
}
