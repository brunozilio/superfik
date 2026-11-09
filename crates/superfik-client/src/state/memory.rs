//! The project's memory as the canvas shows it: the Memory node and the
//! explorer it expands into, with its search. The backend owns the
//! memories; edits go out as `EditMemory` and come back as `Memory`.
//! Searches go out as you type; what is lit stays until the backend's
//! hybrid answer (words and meaning) for the new text replaces it.

use std::path::PathBuf;

use superfik_core::{EngineEvent, Memory, MemoryEdit, MemoryId, MemoryKind, RunId};
use superfik_protocol::ClientCommand;
use superfik_ui::TextEdit;

use super::composer::apply_key;
use super::{EditKey, Effect, Session};

/// The text field taking keys instead of the composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryField {
    Search,
    /// A memory being written by hand in the explorer.
    Draft,
    /// An existing memory's text being edited in the explorer's list.
    Revision,
}

/// A memory being edited in place: its new text and kind, saved together.
#[derive(Debug, Clone)]
pub struct Revision {
    pub id: MemoryId,
    pub edit: TextEdit,
    pub kind: MemoryKind,
}

#[derive(Debug, Clone)]
pub struct MemoryState {
    /// Every memory of the workspace's project, oldest first.
    pub memories: Vec<Memory>,
    /// Whether the backend has answered for this workspace.
    pub loaded: bool,
    /// Ids the last run added or revised, and when (they pulse).
    pub learned: Vec<MemoryId>,
    pub learned_at: f64,
    pub query: TextEdit,
    pub focus: Option<MemoryField>,
    /// The explorer is shown over the canvas.
    pub open: bool,
    pub selected: Option<MemoryId>,
    pub draft: TextEdit,
    pub draft_kind: MemoryKind,
    /// The memory being edited in place, if any.
    pub revising: Option<Revision>,
    /// How far the explorer's list is scrolled, in px.
    pub scroll: f32,
    /// How strongly the search activates each memory, aligned with
    /// `memories` (all zero without a search).
    pub activation: Vec<f32>,
    /// Memories sharing a tag, by index.
    pub links: Vec<(usize, usize)>,
    /// The last search answer: what is lit, by id.
    pub lit: Vec<(MemoryId, f32)>,
    /// The run tidying the memory, while it works.
    pub optimizing: Option<RunId>,
    /// The last optimisation changed something and can still be undone.
    pub can_undo: bool,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            memories: Vec::new(),
            loaded: false,
            learned: Vec::new(),
            learned_at: f64::NEG_INFINITY,
            query: TextEdit::default(),
            focus: None,
            open: false,
            selected: None,
            draft: TextEdit::default(),
            draft_kind: MemoryKind::Semantic,
            revising: None,
            scroll: 0.0,
            activation: Vec::new(),
            links: Vec::new(),
            lit: Vec::new(),
            optimizing: None,
            can_undo: false,
        }
    }
}

impl MemoryState {
    pub fn searching(&self) -> bool {
        !self.query.text().trim().is_empty()
    }

    /// Links for the current memories, and the activation kept aligned
    /// with them (by id): a search's result stays lit until the backend's
    /// next answer replaces it, so typing never blinks it off and on.
    pub fn refresh(&mut self) {
        self.links = superfik_core::memory::links(&self.memories);
        self.activation = if self.searching() {
            let ids: Vec<MemoryId> = self.memories.iter().map(|m| m.id).collect();
            let previous = std::mem::take(&mut self.lit);
            self.lit = previous.into_iter().filter(|(id, _)| ids.contains(id)).collect();
            self.aligned()
        } else {
            self.lit.clear();
            vec![0.0; self.memories.len()]
        };
    }

    /// The backend's scores for a search. Answers arrive in the order the
    /// searches were sent, so each one is newer than what is shown; none
    /// applies once the search is cleared.
    fn scored(&mut self, scores: &[(MemoryId, f32)]) {
        if !self.searching() {
            return;
        }
        self.lit = scores.to_vec();
        self.activation = self.aligned();
    }

    fn aligned(&self) -> Vec<f32> {
        self.memories.iter().map(|m| self.lit.iter().find(|(id, _)| *id == m.id).map_or(0.0, |(_, s)| *s)).collect()
    }

    /// Indices of the memories to list: the selected one alone, else the
    /// newest first, or, while searching, only those the search activates,
    /// strongest first.
    pub fn listed(&self) -> Vec<usize> {
        // A selected memory is shown alone.
        if let Some(i) = self.selected.and_then(|id| self.memories.iter().position(|m| m.id == id)) {
            return vec![i];
        }
        let mut order: Vec<usize> = (0..self.memories.len()).rev().collect();
        if self.searching() {
            let scores = &self.activation;
            order.retain(|&i| scores[i] > 0.0);
            order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]).then(b.cmp(&a)));
        }
        order
    }

    pub fn is_learned(&self, id: MemoryId) -> bool {
        self.learned.contains(&id)
    }
}

impl Session {
    /// Asks the backend for the memory of the project at `path`.
    pub(super) fn load_memory(path: PathBuf) -> Effect {
        Effect::Command(Box::new(ClientCommand::LoadMemory { path }))
    }

    pub(super) fn memory_arrived(
        &mut self,
        path: &std::path::Path,
        memories: Vec<Memory>,
        learned: Vec<MemoryId>,
        now: f64,
    ) -> Vec<Effect> {
        if self.root.as_deref() != Some(path) {
            return Vec::new();
        }
        self.memory.memories = memories;
        if self.memory.optimizing.is_some() {
            self.memory.can_undo = true;
        }
        self.memory.refresh();
        self.memory.loaded = true;
        if !learned.is_empty() {
            self.memory.learned = learned;
            self.memory.learned_at = now;
        }
        if self.memory.selected.is_some_and(|id| !self.memory.memories.iter().any(|m| m.id == id)) {
            self.memory.selected = None;
        }
        self.search_memory()
    }

    pub(super) fn memory_scored(&mut self, path: &std::path::Path, scores: &[(MemoryId, f32)]) {
        if self.root.as_deref() == Some(path) {
            self.memory.scored(scores);
        }
    }

    /// Asks the backend to search for what the field holds.
    fn search_memory(&self) -> Vec<Effect> {
        let (Some(path), true) = (self.root.clone(), self.memory.searching()) else { return Vec::new() };
        let query = self.memory.query.text().to_owned();
        vec![Effect::Command(Box::new(ClientCommand::SearchMemory { path, query }))]
    }

    /// Keys for the focused memory field; `None` when none has focus.
    pub(super) fn edit_memory_field(&mut self, key: &EditKey) -> Option<Vec<Effect>> {
        match self.memory.focus? {
            MemoryField::Search => {
                let before = self.memory.query.text().to_owned();
                apply_key(&mut self.memory.query, key.clone());
                if self.memory.query.text() == before {
                    return Some(Vec::new());
                }
                self.memory.scroll = 0.0;
                self.memory.selected = None;
                self.memory.refresh();
                Some(self.search_memory())
            }
            MemoryField::Draft => {
                apply_key(&mut self.memory.draft, key.clone());
                Some(Vec::new())
            }
            MemoryField::Revision => {
                if let Some(revision) = &mut self.memory.revising {
                    apply_key(&mut revision.edit, key.clone());
                }
                Some(Vec::new())
            }
        }
    }

    /// Starts editing a memory's text and kind in place (it is selected too).
    pub(super) fn revise_memory(&mut self, id: MemoryId) -> Vec<Effect> {
        let Some(memory) = self.memory.memories.iter().find(|m| m.id == id) else { return Vec::new() };
        let mut edit = TextEdit::new(memory.text.clone());
        edit.select_all();
        self.memory.revising = Some(Revision { id, edit, kind: memory.kind });
        self.memory.selected = Some(id);
        self.memory.focus = Some(MemoryField::Revision);
        Vec::new()
    }

    /// The kind the memory being edited will have.
    pub(super) fn set_revision_kind(&mut self, kind: MemoryKind) -> Vec<Effect> {
        if let Some(revision) = &mut self.memory.revising {
            revision.kind = kind;
            self.memory.focus = Some(MemoryField::Revision);
        }
        Vec::new()
    }

    /// Saves the text and kind being edited; what did not change (or a
    /// blank text) saves nothing.
    pub(super) fn save_revision(&mut self) -> Vec<Effect> {
        let Some(Revision { id, edit, kind }) = self.memory.revising.take() else { return Vec::new() };
        self.memory.focus = Some(MemoryField::Search);
        let text = edit.text().split_whitespace().collect::<Vec<_>>().join(" ");
        let Some(memory) = self.memory.memories.iter_mut().find(|m| m.id == id) else { return Vec::new() };
        let mut edits = Vec::new();
        if !text.is_empty() && text != memory.text {
            memory.text = text.clone();
            edits.push(MemoryEdit::Revise { id, text });
        }
        if kind != memory.kind {
            memory.kind = kind;
            edits.push(MemoryEdit::Reclassify { id, kind });
        }
        // Shown at once; the backend's answer confirms it.
        if edits.is_empty() { Vec::new() } else { self.edit_memory(edits) }
    }

    pub(super) fn focus_memory(&mut self, field: Option<MemoryField>) -> Vec<Effect> {
        self.memory.focus = field;
        if field.is_some() {
            self.popover = None;
            self.renaming = None;
        }
        Vec::new()
    }

    pub(super) fn open_memory(&mut self) -> Vec<Effect> {
        if self.root.is_some() {
            self.memory.open = true;
            self.popover = None;
            self.memory.focus = Some(MemoryField::Search);
        }
        Vec::new()
    }

    /// Escape in the memory: leaves the draft or the edit, else drops the
    /// selection, else closes the explorer
    /// (the search goes with it: the node has no field to show it).
    pub(super) fn close_memory(&mut self) -> Vec<Effect> {
        let memory = &mut self.memory;
        if matches!(memory.focus, Some(MemoryField::Draft | MemoryField::Revision)) {
            memory.revising = None;
            memory.focus = Some(MemoryField::Search);
            return Vec::new();
        }
        if memory.selected.take().is_some() {
            memory.scroll = 0.0;
            return Vec::new();
        }
        memory.open = false;
        memory.focus = None;
        memory.selected = None;
        memory.revising = None;
        memory.scroll = 0.0;
        memory.query.set("");
        memory.refresh();
        Vec::new()
    }

    /// Selects a memory (pinned atop the explorer's list), or deselects it.
    pub(super) fn select_memory(&mut self, id: MemoryId) -> Vec<Effect> {
        self.memory.selected = if self.memory.selected == Some(id) { None } else { Some(id) };
        self.memory.scroll = 0.0;
        Vec::new()
    }

    pub(super) fn scroll_memory(&mut self, by: f32, max: f32) -> Vec<Effect> {
        self.memory.scroll = (self.memory.scroll + by).clamp(0.0, max.max(0.0));
        Vec::new()
    }

    pub(super) fn set_memory_kind(&mut self, kind: MemoryKind) -> Vec<Effect> {
        self.memory.draft_kind = kind;
        self.memory.focus = Some(MemoryField::Draft);
        Vec::new()
    }

    /// Saves the draft as a memory of the chosen kind.
    pub(super) fn remember(&mut self) -> Vec<Effect> {
        let text = self.memory.draft.text().trim().to_owned();
        if text.is_empty() {
            return Vec::new();
        }
        self.memory.draft.set("");
        let edit = MemoryEdit::Remember { kind: self.memory.draft_kind, text, tags: Vec::new() };
        self.edit_memory(vec![edit])
    }

    pub(super) fn forget_memory(&mut self, id: MemoryId) -> Vec<Effect> {
        // Gone at once; the backend's answer confirms it.
        self.memory.memories.retain(|m| m.id != id);
        self.memory.refresh();
        if self.memory.selected == Some(id) {
            self.memory.selected = None;
        }
        self.edit_memory(vec![MemoryEdit::Forget { id }])
    }

    fn edit_memory(&mut self, edits: Vec<MemoryEdit>) -> Vec<Effect> {
        let Some(path) = self.root.clone() else { return Vec::new() };
        // The backend forgets the undo point on any other edit.
        self.memory.can_undo = false;
        vec![Effect::Command(Box::new(ClientCommand::EditMemory { path, edits }))]
    }

    /// Enter in a memory field: a draft is remembered, a search selects
    /// its best match. `None` when no memory field has focus.
    pub(super) fn enter_memory(&mut self) -> Option<Vec<Effect>> {
        match self.memory.focus? {
            MemoryField::Draft => Some(self.remember()),
            MemoryField::Revision => Some(self.save_revision()),
            MemoryField::Search => {
                let best = self.memory.searching().then(|| self.memory.listed().first().copied()).flatten();
                if let Some(i) = best {
                    self.memory.selected = Some(self.memory.memories[i].id);
                    self.memory.scroll = 0.0;
                }
                Some(Vec::new())
            }
        }
    }

    /// Has an agent tidy the memory with the active conversation's model.
    pub(super) fn optimize_memory(&mut self) -> Vec<Effect> {
        let Some(path) = self.root.clone() else { return Vec::new() };
        if self.memory.optimizing.is_some() || self.memory.memories.len() < 2 {
            return Vec::new();
        }
        let run = RunId::new();
        self.memory.optimizing = Some(run);
        self.memory.can_undo = false;
        self.memory.revising = None;
        vec![Effect::Command(Box::new(ClientCommand::OptimizeMemory { run, path, model: self.model().clone() }))]
    }

    pub(super) fn undo_memory(&mut self) -> Vec<Effect> {
        let Some(path) = self.root.clone().filter(|_| self.memory.can_undo) else { return Vec::new() };
        self.memory.can_undo = false;
        vec![Effect::Command(Box::new(ClientCommand::UndoMemory { path }))]
    }

    /// Whether `run` is the memory's optimisation; its end clears it, and a
    /// failure raises a notice. Its changes arrive as `Memory` before the end.
    pub(super) fn optimization_event(&mut self, run: RunId, event: &EngineEvent) -> bool {
        if self.memory.optimizing != Some(run) {
            return false;
        }
        if event.is_terminal() {
            self.memory.optimizing = None;
        }
        if let EngineEvent::Failed(message) = event {
            self.notice = Some(super::Notice::Raw(message.clone()));
        }
        true
    }
}
