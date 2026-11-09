//! One conversation with an agent inside the workspace: its transcript,
//! the run in flight, the composer and the context attached to the next
//! prompt. The UI calls it a session.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use superfik_core::{
    AgentStatus, Compaction, Connection, ContextUsage, ConversationId, CustomAgent, Effort, EngineEvent,
    PermissionMode, PullRequest, Repository, ResearchItem, RunId, SessionId, Skill, SubAgent, Turn, TurnId,
};
use superfik_ui::TextEdit;

use super::activity::{Activity, Context, ContextNode};
use super::ask::{self, PendingAsk};
use super::context::skills_in;
use super::upkeep::Upkeep;

/// The run in flight, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveRun {
    pub id: RunId,
    pub started_at: f64,
}

#[derive(Debug, Clone)]
pub struct Conversation {
    pub id: ConversationId,
    /// Derived from the first prompt; `None` until something is sent.
    pub title: Option<String>,
    /// Wall-clock time (unix seconds) of the first prompt.
    pub started_unix: Option<i64>,
    pub turns: Vec<Turn>,
    pub run: Option<ActiveRun>,
    /// When the last run ended, so the face can celebrate briefly.
    pub finished_at: Option<f64>,
    /// Engine-side session, resumed on follow-ups.
    pub engine_session: Option<SessionId>,
    /// How full the engine session's context window was when last measured.
    pub context: Option<ContextUsage>,
    /// The last compaction, until the next prompt.
    pub compaction: Option<Compaction>,
    /// A session command in flight (measuring or compacting).
    pub upkeep: Option<Upkeep>,
    /// Side calls (title, suggestion, recap, `/btw`) and their answers.
    pub chores: super::chores::Chores,
    /// Sub-agents the main agent started in the last run, in spawn order.
    pub agents: Vec<SubAgent>,
    /// The agent whose session sheet is open.
    pub open_agent: Option<usize>,
    /// How far its session is scrolled up from the latest step, in px
    /// (0 follows the agent as it works).
    pub agent_scroll: f32,
    /// When each agent of the running run was spawned (by index).
    pub agent_started: HashMap<usize, f64>,
    pub research_items: Vec<ResearchItem>,
    /// Which context nodes the running agent is using.
    pub activity: Activity,
    /// Turns whose step list is expanded, with the time it opened.
    pub open_steps: HashMap<TurnId, f64>,
    /// Steps whose output is shown: (turn, step index).
    pub open_outputs: std::collections::HashSet<(TurnId, usize)>,
    pub composer: TextEdit,
    /// A run ended while another session was on screen: the timeline marks
    /// this one until it is shown.
    pub ended_unseen: bool,
    /// Workspace skills taken out of the session (by name); every other
    /// skill stays available for the agent to consult.
    pub removed_skills: Vec<String>,
    /// The page each paged node shows (zero-based; absent is the first).
    pub pages: HashMap<super::Carousel, usize>,
    /// Repositories the agent may work in besides the workspace's own.
    pub repositories: Vec<Repository>,
    /// The pull request this conversation works on, once checked out.
    pub pull_request: Option<PullRequest>,
    pub references: Vec<PathBuf>,
    /// Files of this computer on their way to an organization's server,
    /// to join `references` once it says where it keeps them.
    pub uploading: Vec<PathBuf>,
    /// For a reference kept on the server, the file of this computer it
    /// came from: what its tile shows.
    pub previews: HashMap<PathBuf, PathBuf>,
    /// The reference open in the full-window viewer, if any.
    pub expanded_reference: Option<usize>,
    /// Index into the workspace's model list.
    pub model: usize,
    /// The model a kept session used (id and account) while the list
    /// does not offer it yet; taken back when the list arrives.
    pub wanted_model: Option<(String, Option<superfik_core::ConnectionId>)>,
    pub effort: Effort,
    /// Hidden from the timeline; a run in flight still finishes.
    pub archived: bool,
    /// What the running agent asked and is waiting on, oldest first.
    pub asks: VecDeque<PendingAsk>,
    /// How much the agent may do without asking.
    pub permission: PermissionMode,
    /// Plugin accounts the agent works with in this session.
    pub connections: Vec<Connection>,
    /// Project notes linked to this session: on its canvas and in every
    /// prompt it sends.
    pub notes: Vec<superfik_core::note::NoteId>,
    /// Who else in the organization sees this session.
    pub visibility: superfik_core::sharing::Visibility,
    /// Another member's shared session, opened read-only: who shared it.
    /// Never kept as ours.
    pub shared_by: Option<String>,
    /// What a copy of someone's session tells the engine with its first
    /// prompt (the engine never saw their turns).
    pub carried: Option<String>,
    /// The web page open beside the session, if any.
    pub browser: Option<super::browser::BrowserCard>,
}

impl Conversation {
    pub fn new(model: usize, effort: Effort) -> Self {
        Self {
            id: ConversationId::new(),
            title: None,
            started_unix: None,
            turns: Vec::new(),
            run: None,
            finished_at: None,
            engine_session: None,
            context: None,
            compaction: None,
            upkeep: None,
            chores: Default::default(),
            agents: Vec::new(),
            open_agent: None,
            agent_scroll: 0.0,
            agent_started: HashMap::new(),
            research_items: Vec::new(),
            activity: Activity::default(),
            open_steps: HashMap::new(),
            open_outputs: std::collections::HashSet::new(),
            composer: TextEdit::default(),
            ended_unseen: false,
            removed_skills: Vec::new(),
            pages: HashMap::new(),
            repositories: Vec::new(),
            pull_request: None,
            references: Vec::new(),
            uploading: Vec::new(),
            previews: HashMap::new(),
            expanded_reference: None,
            model,
            wanted_model: None,
            effort,
            archived: false,
            asks: VecDeque::new(),
            permission: PermissionMode::default(),
            connections: Vec::new(),
            notes: Vec::new(),
            visibility: Default::default(),
            shared_by: None,
            carried: None,
            browser: None,
        }
    }

    /// An untouched conversation nobody is looking at can simply go.
    pub fn is_disposable(&self) -> bool {
        self.is_empty() && !self.is_running() && self.composer.is_empty()
    }

    pub fn is_running(&self) -> bool {
        self.run.is_some()
    }

    /// Whether the agent is paused on something only the user can answer.
    pub fn is_waiting(&self) -> bool {
        !self.asks.is_empty()
    }

    /// Nothing was ever sent.
    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    pub fn owns_run(&self, run: RunId) -> bool {
        self.run.as_ref().is_some_and(|active| active.id == run)
    }

    /// True while the running agent is using `node`.
    pub fn is_node_active(&self, node: ContextNode, now: f64) -> bool {
        self.is_running() && self.activity.is_active(node, now)
    }

    /// Whether the run is still gathering context: nothing written yet and
    /// no sub-agent picked up work. Context nodes look busy only then.
    pub fn is_gathering(&self) -> bool {
        let started = |a: &SubAgent| matches!(a.status, AgentStatus::Running { .. } | AgentStatus::Done { .. });
        self.is_running()
            && self.turns.last().is_none_or(|t| t.response.text.is_empty())
            && !self.agents.iter().any(started)
    }

    /// Skills the agent may consult: all of `available` but those taken
    /// out, unless a slash token being typed names them again.
    pub fn selected_skills(&self, available: &[Skill]) -> Vec<Skill> {
        let typed = skills_in(self.composer.text(), available);
        available
            .iter()
            .filter(|s| !self.removed_skills.contains(&s.name) || typed.iter().any(|t| t.name == s.name))
            .cloned()
            .collect()
    }

    /// The file a reference's tile shows: the one of this computer it was
    /// sent from, else the reference itself.
    pub fn preview<'a>(&'a self, reference: &'a std::path::Path) -> &'a std::path::Path {
        self.previews.get(reference).map_or(reference, PathBuf::as_path)
    }

    /// The Research node shows once sources were found, or while the
    /// running agent searches the web.
    pub fn shows_research(&self) -> bool {
        !self.research_items.is_empty() || (self.is_running() && self.activity.is_open(ContextNode::Research))
    }

    /// Folds one event of this conversation's run into it. `customs` are
    /// the workspace's custom agents, which spawned cards are matched
    /// against. Returns the run it belonged to.
    pub fn apply_run_event(&mut self, event: &EngineEvent, customs: &[CustomAgent], now: f64) -> Option<ActiveRun> {
        let active = self.run.clone()?;
        let context = Context { references: &self.references };
        self.activity.observe(event, context, now);
        match event {
            EngineEvent::SessionStarted(id) => self.engine_session = Some(id.clone()),
            EngineEvent::ResearchFound(item) => {
                if !self.research_items.iter().any(|i| i.title == item.title) {
                    self.research_items.push(item.clone());
                }
            }
            EngineEvent::Asked(asked) => ask::enqueue(&mut self.asks, active.id, asked, now),
            EngineEvent::AskWithdrawn(id) => ask::withdraw(&mut self.asks, id),
            EngineEvent::AgentSpawned { .. } | EngineEvent::AgentEvent { .. } | EngineEvent::AgentUpdate { .. } => {
                self.apply_agent_event(event, customs, now);
            }
            _ => {}
        }
        if let Some(turn) = self.turns.last_mut() {
            turn.response.apply(event);
            if turn.response.elapsed_ms == 0 && event.is_terminal() {
                turn.response.elapsed_ms = ((now - active.started_at) * 1000.0) as u64;
            }
        }
        if event.is_terminal() {
            self.asks.clear();
            self.finish_agents(now - active.started_at);
            self.run = None;
            self.finished_at = Some(now);
        }
        Some(active)
    }
}
