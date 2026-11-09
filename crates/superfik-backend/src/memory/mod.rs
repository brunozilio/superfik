//! Project memories: where they live, how they are searched, and the one
//! place they change.
//!
//! A [`MemoryStore`] keeps one [`MemoryBook`] per owner and project.
//! [`Memories`] caches the books it has read, serialises every change
//! (runs finish on their own threads), keeps each memory's embedding
//! vector up to date and answers searches with the hybrid ranking of
//! `superfik_core::memory::search`.

mod embedder;
pub mod mcp;
mod store;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

pub use embedder::{Embedder, ModelChoice, NoEmbedder, Purpose, local};
pub use store::{FileMemoryStore, InMemoryStore, MemoryStore, app_data_dir, owner_key, project_key};
use superfik_core::memory::{Semantic, recall, search};
use superfik_core::{
    Author, Memory, MemoryBook, MemoryBrief, MemoryEdit, MemoryId, MemoryTool, ModelOption, Principal, PromptRequest,
    Provenance, RecallBudget, RunId,
};
use superfik_protocol::ServerEvent;

type BookKey = (Principal, PathBuf);

/// The store, an embedder, and the books read so far.
#[derive(Clone)]
pub struct Memories {
    store: Arc<dyn MemoryStore>,
    embedder: Arc<dyn Embedder>,
    books: Arc<Mutex<HashMap<BookKey, MemoryBook>>>,
    /// Each project's memory as it was before its last optimisation, while
    /// that can still be undone (any later edit forgets it).
    before_optimizing: Arc<Mutex<HashMap<BookKey, MemoryBook>>>,
}

impl std::fmt::Debug for Memories {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Memories").field("model", &self.embedder.model()).finish_non_exhaustive()
    }
}

impl Memories {
    pub fn new(store: Arc<dyn MemoryStore>, embedder: Arc<dyn Embedder>) -> Self {
        Self { store, embedder, books: Arc::default(), before_optimizing: Arc::default() }
    }

    /// The same embedder over another store, with nothing read yet.
    pub fn with_store(&self, store: Arc<dyn MemoryStore>) -> Self {
        Self::new(store, Arc::clone(&self.embedder))
    }

    /// Words-only memories, for tests and machines without a model.
    pub fn plain(store: Arc<dyn MemoryStore>) -> Self {
        Self::new(store, Arc::new(NoEmbedder))
    }

    /// The book of `project`, read once and then kept, with vectors filled
    /// in for memories that have none (saved when that changed anything).
    fn book<'a>(
        &self,
        books: &'a mut MutexGuard<HashMap<BookKey, MemoryBook>>,
        owner: &Principal,
        project: &Path,
    ) -> &'a mut MemoryBook {
        let key = (owner.clone(), project.to_path_buf());
        let book = books.entry(key).or_insert_with(|| self.store.load(owner, project));
        if self.embed_missing(book) && self.store.save(owner, project, book).is_err() {
            tracing::warn!("could not save memory vectors");
        }
        book
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<BookKey, MemoryBook>> {
        self.books.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Embeds memories that have no vector from the current model; false
    /// when nothing changed (no model yet, or nothing missing).
    fn embed_missing(&self, book: &mut MemoryBook) -> bool {
        let model = self.embedder.model();
        if model == NoEmbedder.model() {
            return false;
        }
        let missing = book.unembedded(model);
        if missing.is_empty() {
            return false;
        }
        let texts: Vec<String> = missing.iter().map(|(_, text)| text.clone()).collect();
        let Some(vectors) = self.embedder.embed(&texts, Purpose::Passage) else { return false };
        for ((id, _), vector) in missing.into_iter().zip(vectors) {
            book.vectors.insert(id, vector);
        }
        true
    }

    /// The whole memory of `project`, as the client shows it.
    pub fn load(&self, owner: &Principal, project: &Path) -> ServerEvent {
        let mut books = self.lock();
        let book = self.book(&mut books, owner, project);
        ServerEvent::Memory { path: project.to_path_buf(), memories: book.memories.clone(), learned: Vec::new() }
    }

    /// Applies `edits` and answers with the new memory; an edit that
    /// cannot be saved is an error and changes nothing.
    pub fn edit(&self, owner: &Principal, project: &Path, edits: &[MemoryEdit], by: Provenance) -> ServerEvent {
        self.undo_point(owner, project, None);
        self.apply(owner, project, edits, by)
    }

    /// Sets (or, with `None`, forgets) what an undo would restore.
    fn undo_point(&self, owner: &Principal, project: &Path, book: Option<MemoryBook>) {
        let mut points = self.before_optimizing.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = (owner.clone(), project.to_path_buf());
        match book {
            Some(book) => points.insert(key, book),
            None => points.remove(&key),
        };
    }

    fn apply(&self, owner: &Principal, project: &Path, edits: &[MemoryEdit], by: Provenance) -> ServerEvent {
        let mut books = self.lock();
        let book = self.book(&mut books, owner, project);
        let mut changed = book.clone();
        let learned = changed.apply(edits, &by);
        self.embed_missing(&mut changed);
        if let Err(error) = self.store.save(owner, project, &changed) {
            tracing::warn!(%error, "could not save memory");
            return ServerEvent::error(format!("could not save memory: {error}"));
        }
        *book = changed;
        ServerEvent::Memory { path: project.to_path_buf(), memories: book.memories.clone(), learned }
    }

    /// Scores of the memories `query` activates (words and, when the
    /// model is ready, meaning), strongest first.
    pub fn search(&self, owner: &Principal, project: &Path, query: &str) -> Vec<(MemoryId, f32)> {
        let mut books = self.lock();
        let book = self.book(&mut books, owner, project);
        let scores = self.scores(book, query);
        let mut hits: Vec<(MemoryId, f32)> =
            book.memories.iter().zip(scores).filter(|(_, s)| *s > 0.0).map(|(m, s)| (m.id, s)).collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        hits
    }

    /// The `limit` memories `query` activates most, strongest first.
    pub fn find(&self, owner: &Principal, project: &Path, query: &str, limit: usize) -> Vec<Memory> {
        let mut books = self.lock();
        let book = self.book(&mut books, owner, project);
        let scores = self.scores(book, query);
        let mut order: Vec<usize> = (0..book.memories.len()).filter(|&i| scores[i] > 0.0).collect();
        order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]).then(a.cmp(&b)));
        order.into_iter().take(limit).map(|i| book.memories[i].clone()).collect()
    }

    /// The answer to the client's search field.
    pub fn search_event(&self, owner: &Principal, project: &Path, query: &str) -> ServerEvent {
        let scores = self.search(owner, project, query);
        ServerEvent::MemorySearch { path: project.to_path_buf(), query: query.to_owned(), scores }
    }

    fn scores(&self, book: &MemoryBook, query: &str) -> Vec<f32> {
        let vector = self.query_vector(book, query);
        let aligned = book.aligned_vectors();
        let semantic = vector.as_deref().map(|query| Semantic { query, memories: &aligned });
        search(query, &book.memories, semantic)
    }

    /// The query's vector, when the book's vectors come from the model.
    fn query_vector(&self, book: &MemoryBook, query: &str) -> Option<Vec<f32>> {
        if query.trim().is_empty() || book.model.as_deref() != Some(self.embedder.model()) {
            return None;
        }
        self.embedder.embed(&[query.to_owned()], Purpose::Query)?.into_iter().next()
    }

    /// A run that tidies `project`'s memory with `model`: its prompt lists
    /// every memory and asks for merges, corrections and removals.
    pub fn optimization(&self, owner: &Principal, project: &Path, model: ModelOption) -> PromptRequest {
        let memories = {
            let mut books = self.lock();
            self.book(&mut books, owner, project).memories.clone()
        };
        let prompt = superfik_core::memory::optimize_prompt(&memories);
        PromptRequest {
            memory: Some(MemoryBrief { optimizing: true, ..MemoryBrief::default() }),
            ..PromptRequest::plain(project.to_path_buf(), prompt, model)
        }
    }

    /// Restores the memory as it was before its last optimisation.
    pub fn undo(&self, owner: &Principal, project: &Path) -> ServerEvent {
        let key = (owner.clone(), project.to_path_buf());
        let point = self.before_optimizing.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&key);
        let Some(book) = point else { return ServerEvent::error("nothing to undo in the memory") };
        if let Err(error) = self.store.save(owner, project, &book) {
            return ServerEvent::error(format!("could not save memory: {error}"));
        }
        let memories = book.memories.clone();
        self.lock().insert(key, book);
        ServerEvent::Memory { path: project.to_path_buf(), memories, learned: Vec::new() }
    }

    /// `request` with its memory brief filled in: what the prompt recalls,
    /// the file the agent writes edits to, and the search tool when there
    /// is one (then only a short index is recalled).
    pub fn brief(
        &self,
        owner: &Principal,
        run: RunId,
        request: &PromptRequest,
        tool: Option<MemoryTool>,
    ) -> PromptRequest {
        let Some(brief) = &request.memory else { return request.clone() };
        if brief.optimizing {
            // The prompt already lists everything; keep what it saw to undo.
            let book = {
                let mut books = self.lock();
                self.book(&mut books, owner, &request.cwd).clone()
            };
            self.undo_point(owner, &request.cwd, Some(book));
            let output = edits_file(run);
            return PromptRequest { memory: Some(MemoryBrief { output, ..brief.clone() }), ..request.clone() };
        }
        let budget = if tool.is_some() { RecallBudget::WITH_TOOL } else { RecallBudget::default() };
        let recalled = {
            let mut books = self.lock();
            let book = self.book(&mut books, owner, &request.cwd);
            let vector = self.query_vector(book, &request.prompt);
            let aligned = book.aligned_vectors();
            let semantic = vector.as_deref().map(|query| Semantic { query, memories: &aligned });
            recall(&request.prompt, &book.memories, semantic, budget)
        };
        let output = edits_file(run);
        let brief = MemoryBrief {
            recalled,
            output,
            origin: brief.origin.clone(),
            tool,
            optimizing: false,
            shared: brief.shared.clone(),
        };
        PromptRequest { memory: Some(brief), ..request.clone() }
    }

    /// Removes the edits file a run wrote and, when the run `completed`,
    /// applies it; `None` when nothing changed.
    pub fn finish(&self, owner: &Principal, request: &PromptRequest, completed: bool) -> Option<ServerEvent> {
        let brief = request.memory.as_ref()?;
        let json = completed.then(|| std::fs::read_to_string(&brief.output).ok()).flatten();
        let _ = std::fs::remove_file(&brief.output);
        let edits = json.and_then(|json| superfik_core::memory::parse_memory_edits(&json)).unwrap_or_default();
        if edits.is_empty() {
            if brief.optimizing {
                // Nothing changed: nothing to undo.
                self.undo_point(owner, &request.cwd, None);
            }
            return None;
        }
        let by = Provenance { author: Author::Agent, now: now(), origin: brief.origin.clone() };
        if brief.optimizing {
            Some(self.apply(owner, &request.cwd, &edits, by))
        } else {
            Some(self.edit(owner, &request.cwd, &edits, by))
        }
    }
}

/// Where run `run` writes its memory edits: a folder of its own, so the
/// engine may write there without asking and nothing else of the temp dir
/// is exposed.
fn edits_file(run: RunId) -> PathBuf {
    let folder = std::env::temp_dir().join("superfik-memory");
    if let Err(error) = std::fs::create_dir_all(&folder) {
        tracing::warn!(%error, "could not create the memory edits folder");
    }
    folder.join(format!("{run}.json"))
}

/// Unix seconds now.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

#[cfg(test)]
mod tests;
