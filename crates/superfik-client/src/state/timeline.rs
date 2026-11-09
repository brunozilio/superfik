//! The session timeline: every conversation of the workspace, newest
//! first, grouped by the local day it started.

use superfik_core::{ConversationId, DayGroup, days::local_day};
use superfik_i18n::Text;

use super::{Effect, Session};

/// How many rows carry a ⌘ digit (⌘1 … ⌘9).
pub const SHORTCUTS: usize = 9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineItem {
    pub id: ConversationId,
    pub title: String,
    pub running: bool,
    /// The agent waits on an answer from the user.
    pub waiting: bool,
    pub selected: bool,
    /// What the row says it needs, when it needs anything.
    pub attention: Option<Attention>,
}

/// Why a session row asks for a look: the user's answer, a failed run, or a
/// finished reply, while the session was out of sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attention {
    Asking,
    Failed,
    Done,
}

/// The attention a session shows. An open question always shows; a result
/// shows until the session is opened.
pub fn attention_of(conversation: &super::Conversation) -> Option<Attention> {
    if conversation.is_waiting() {
        return Some(Attention::Asking);
    }
    if !conversation.ended_unseen || conversation.is_running() {
        return None;
    }
    match conversation.turns.last()?.response.activity {
        superfik_core::Activity::Failed(_) => Some(Attention::Failed),
        superfik_core::Activity::Done => Some(Attention::Done),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineGroup {
    pub label: String,
    /// The local day, as [`local_day`] counts it: what collapsing is keyed by.
    pub day: i64,
    /// Rows hidden under the group (its items are still listed).
    pub collapsed: bool,
    pub items: Vec<TimelineItem>,
    /// The closing group of archived sessions (not a day: `day` is meaningless).
    pub archived: bool,
}

/// Which way to step along the timeline (⌃Tab goes down, to older ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    Older,
    Newer,
}

impl Session {
    /// Groups by day, newest first; the untouched active conversation
    /// heads "Today".
    pub fn timeline(&self, now: f64) -> Vec<TimelineGroup> {
        let now_unix = self.clock.wall_now(now);
        let offset = self.clock.utc_offset_secs;
        let started = self.started();
        let group = |unix: i64, items: Vec<TimelineItem>| {
            let day = local_day(unix, offset);
            TimelineGroup {
                label: self.strings().day(DayGroup::of(unix, now_unix, offset), now_unix, offset),
                day,
                collapsed: self.collapsed_days.contains(&day),
                items,
                archived: false,
            }
        };
        let mut groups: Vec<TimelineGroup> = Vec::new();
        if let Some(fresh) = self.conversations.iter().find(|c| c.id == self.active && c.started_unix.is_none()) {
            groups.push(group(now_unix, vec![self.item(fresh)]));
        }
        for conversation in started {
            let unix = conversation.started_unix.unwrap_or(now_unix);
            let item = self.item(conversation);
            match groups.last_mut() {
                Some(last) if last.day == local_day(unix, offset) => last.items.push(item),
                _ => groups.push(group(unix, vec![item])),
            }
        }
        groups.extend(self.shared_group());
        let archived: Vec<TimelineItem> = self.archived().into_iter().map(|c| self.item(c)).collect();
        if !archived.is_empty() {
            groups.push(TimelineGroup {
                label: self.strings().t(Text::ArchivedSessions),
                day: i64::MIN,
                collapsed: !self.archived_open,
                items: archived,
                archived: true,
            });
        }
        self.mark_presence(&mut groups);
        groups
    }

    /// The session beside the active one in timeline order (folded days
    /// included), wrapping around at the ends like tabs; `None` when the
    /// active one is alone.
    pub fn neighbour(&self, toward: Toward) -> Option<ConversationId> {
        let (order, at) = self.stepping_order()?;
        let len = order.len();
        let next = match toward {
            Toward::Older => (at + 1) % len,
            Toward::Newer => (at + len - 1) % len,
        };
        Some(order[next]).filter(|id| *id != self.active)
    }

    /// The session beside the active one, stopping at the ends: scrolling
    /// runs down the list and halts at either end instead of wrapping.
    pub fn neighbour_within(&self, toward: Toward) -> Option<ConversationId> {
        let (order, at) = self.stepping_order()?;
        let next = match toward {
            Toward::Older => at + 1,
            Toward::Newer => at.checked_sub(1)?,
        };
        order.get(next).copied()
    }

    /// Every session in timeline order (the active one if still fresh,
    /// then the started ones) and where the active one sits in it.
    fn stepping_order(&self) -> Option<(Vec<ConversationId>, usize)> {
        let fresh = self.conversations.iter().filter(|c| c.id == self.active && c.started_unix.is_none());
        let order: Vec<ConversationId> = fresh.chain(self.started()).map(|c| c.id).collect();
        let at = order.iter().position(|id| *id == self.active)?;
        Some((order, at))
    }

    /// The sessions ⌘1 … ⌘9 select, in timeline order: the first nine rows
    /// the timeline shows above the archive (a folded day's rows are not
    /// shown, so they are not counted). The digit of `order[i]` is `i + 1`.
    pub fn shortcut_order(&self, now: f64) -> Vec<ConversationId> {
        self.timeline(now)
            .iter()
            .filter(|g| !g.archived && !g.collapsed)
            .flat_map(|g| g.items.iter().map(|i| i.id))
            .take(SHORTCUTS)
            .collect()
    }

    pub(super) fn select_shortcut(&mut self, digit: usize, now: f64) -> Vec<Effect> {
        match self.shortcut_order(now).get(digit.wrapping_sub(1)).copied() {
            Some(id) => self.select_conversation(id),
            None => Vec::new(),
        }
    }

    pub(super) fn step_conversation(&mut self, toward: Toward) -> Vec<Effect> {
        match self.neighbour(toward) {
            Some(id) => self.select_conversation(id),
            None => Vec::new(),
        }
    }

    pub(super) fn scroll_conversation(&mut self, toward: Toward) -> Vec<Effect> {
        match self.neighbour_within(toward) {
            Some(id) => self.select_conversation(id),
            None => Vec::new(),
        }
    }

    /// Conversations that have started and are not archived, newest first.
    fn started(&self) -> Vec<&super::Conversation> {
        let mut started: Vec<&super::Conversation> = self
            .conversations
            .iter()
            .filter(|c| c.started_unix.is_some() && !c.archived && c.shared_by.is_none())
            .collect();
        started.sort_by_key(|c| std::cmp::Reverse(c.started_unix));
        started
    }

    /// Conversations that have started and were archived, newest first.
    fn archived(&self) -> Vec<&super::Conversation> {
        let mut archived: Vec<&super::Conversation> =
            self.conversations.iter().filter(|c| c.started_unix.is_some() && c.archived).collect();
        archived.sort_by_key(|c| std::cmp::Reverse(c.started_unix));
        archived
    }

    /// Folds or unfolds the archived group.
    pub(super) fn toggle_archived(&mut self) -> Vec<Effect> {
        self.archived_open = !self.archived_open;
        Vec::new()
    }

    /// Hides or shows the sessions of a day on the timeline.
    pub(super) fn toggle_group(&mut self, day: i64) -> Vec<Effect> {
        if !self.collapsed_days.remove(&day) {
            self.collapsed_days.insert(day);
        }
        Vec::new()
    }

    fn item(&self, conversation: &super::Conversation) -> TimelineItem {
        TimelineItem {
            id: conversation.id,
            title: conversation.title.clone().unwrap_or_else(|| self.strings().t(Text::NewSession)),
            running: conversation.is_running(),
            waiting: conversation.is_waiting(),
            selected: conversation.id == self.active,
            attention: attention_of(conversation),
        }
    }
}
