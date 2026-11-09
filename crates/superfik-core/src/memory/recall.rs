//! The graph's links and what a prompt recalls.

use std::collections::{BTreeMap, BTreeSet};

use super::search::{Semantic, search};
use super::{Memory, MemoryKind};

/// Pairs of memories (by index) that share a tag: the graph's lines.
/// Members of a tag are chained in id order rather than all joined, so a
/// popular tag adds a line per memory, not a clique.
pub fn links(memories: &[Memory]) -> Vec<(usize, usize)> {
    let mut by_tag: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, memory) in memories.iter().enumerate() {
        for tag in &memory.tags {
            by_tag.entry(tag.as_str()).or_default().push(i);
        }
    }
    let mut edges = BTreeSet::new();
    for members in by_tag.values_mut() {
        members.sort_by_key(|&i| memories[i].id);
        for pair in members.windows(2) {
            edges.insert((pair[0].min(pair[1]), pair[0].max(pair[1])));
        }
    }
    edges.into_iter().collect()
}

/// How much of the memory a prompt carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallBudget {
    /// Semantic and procedural memories.
    pub facts: usize,
    /// Episodic memories.
    pub episodes: usize,
}

impl Default for RecallBudget {
    fn default() -> Self {
        Self { facts: 40, episodes: 8 }
    }
}

impl RecallBudget {
    /// What a prompt carries when the agent can search the memory itself:
    /// a short index, the rest on demand.
    pub const WITH_TOOL: Self = Self { facts: 15, episodes: 3 };
}

/// The memories a prompt starts with: facts and procedures (the ones
/// `prompt` activates first, then the newest), and the episodes it
/// activates, topped up with the most recent ones. Grouped by kind, each
/// group in id order. `semantic` carries the prompt's and the memories'
/// vectors when an embedding model is available.
pub fn recall(prompt: &str, memories: &[Memory], semantic: Option<Semantic>, budget: RecallBudget) -> Vec<Memory> {
    let scores = search(prompt, memories, semantic);
    let ranked = |episodic: bool, take: usize| -> Vec<usize> {
        let mut picked: Vec<usize> =
            (0..memories.len()).filter(|&i| (memories[i].kind == MemoryKind::Episodic) == episodic).collect();
        picked.sort_by(|&a, &b| {
            scores[b].total_cmp(&scores[a]).then(memories[b].created.cmp(&memories[a].created)).then(b.cmp(&a))
        });
        picked.truncate(take);
        picked
    };
    let mut picked = ranked(false, budget.facts);
    picked.extend(ranked(true, budget.episodes));
    picked.sort_by_key(|&i| (memories[i].kind, memories[i].id));
    picked.into_iter().map(|i| memories[i].clone()).collect()
}
