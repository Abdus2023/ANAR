//! Local vector memory (embedding index).
//!
//! This module provides a lightweight, dependency-free vector store with
//! cosine-similarity search. It is a self-contained stand-in for an external
//! vector database (e.g. LanceDB); swapping in a production backend later
//! only requires implementing the same `add_text` / `search` surface.
//!
//! Embeddings are computed from text with a deterministic bag-of-tokens
//! hashing scheme. It is intentionally simple (no ML dependency) so the
//! crate remains network/dependency free, while still exercising the full
//! retrieval path used by semantic memory.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use anar_event::AgentId;
use serde_json::Value;

/// A dense embedding vector.
#[derive(Debug, Clone)]
pub struct Embedding {
    pub vector: Vec<f32>,
}

impl Embedding {
    pub fn new(vector: Vec<f32>) -> Self {
        Self { vector }
    }

    /// Cosine similarity in `[-1, 1]`. Returns `0.0` for zero-length or
    /// mismatched vectors (which cannot be meaningfully compared).
    pub fn cosine_similarity(&self, other: &Embedding) -> f32 {
        let (a, b) = (&self.vector, &other.vector);
        if a.is_empty() || b.is_empty() || a.len() != b.len() {
            return 0.0;
        }

        let mut dot = 0.0f32;
        let mut na = 0.0f32;
        let mut nb = 0.0f32;
        for i in 0..a.len() {
            dot += a[i] * b[i];
            na += a[i] * a[i];
            nb += b[i] * b[i];
        }

        if na == 0.0 || nb == 0.0 {
            return 0.0;
        }
        dot / (na.sqrt() * nb.sqrt())
    }
}

/// A single stored vector entry.
#[derive(Debug, Clone)]
pub struct VectorEntry {
    pub id: String,
    pub agent_id: AgentId,
    pub embedding: Embedding,
    pub text: String,
    pub metadata: Value,
}

/// A local in-memory vector index with cosine-similarity search.
pub struct VectorMemory {
    entries: Arc<RwLock<HashMap<String, VectorEntry>>>,
    dimension: usize,
}

impl VectorMemory {
    pub fn new(dimension: usize) -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
            dimension: dimension.max(1),
        }
    }

    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Insert or replace an entry by id.
    pub async fn upsert(&self, entry: VectorEntry) {
        let mut entries = self.entries.write().await;
        entries.insert(entry.id.clone(), entry);
    }

    /// Build an embedding for `text` using a hashed bag-of-tokens
    /// representation projected into `dimension` bins and L2-normalized.
    /// Deterministic and dependency-free.
    pub fn embed_text(&self, text: &str) -> Embedding {
        let mut vec = vec![0.0f32; self.dimension];
        let tokens = tokenize(text);
        if tokens.is_empty() {
            return Embedding::new(vec);
        }
        for tok in tokens {
            vec[hash_token(&tok) % vec.len()] += 1.0;
        }
        let norm = vec.iter().map(|v| v * v).sum::<f32>().sqrt();
        if norm > 0.0 {
            for v in vec.iter_mut() {
                *v /= norm;
            }
        }
        Embedding::new(vec)
    }

    /// Convenience helper: embed `text` and store it as a new entry.
    pub async fn add_text(
        &self,
        agent_id: AgentId,
        id: String,
        text: &str,
        metadata: Value,
    ) -> VectorEntry {
        let embedding = self.embed_text(text);
        let entry = VectorEntry {
            id: id.clone(),
            agent_id,
            embedding,
            text: text.to_string(),
            metadata,
        };
        self.upsert(entry.clone()).await;
        entry
    }

    /// Return up to `top_k` entries most similar to `query`, optionally
    /// scoped to a single agent.
    pub async fn search(
        &self,
        query: &Embedding,
        top_k: usize,
        agent_id: Option<&AgentId>,
    ) -> Vec<(VectorEntry, f32)> {
        let entries = self.entries.read().await;
        let mut scored: Vec<(VectorEntry, f32)> = entries
            .values()
            .filter(|e| agent_id.map_or(true, |a| &e.agent_id == a))
            .map(|e| (e.clone(), query.cosine_similarity(&e.embedding)))
            .collect();

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(top_k);
        scored
    }

    /// Embed `text` and search for the nearest entries for `agent_id`.
    pub async fn search_text(
        &self,
        agent_id: AgentId,
        text: &str,
        top_k: usize,
    ) -> Vec<(VectorEntry, f32)> {
        let query = self.embed_text(text);
        self.search(&query, top_k, Some(&agent_id)).await
    }

    /// Total number of stored entries.
    pub async fn count(&self) -> usize {
        self.entries.read().await.len()
    }
}

impl Default for VectorMemory {
    fn default() -> Self {
        Self::new(256)
    }
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// FNV-1a 64-bit hash folded to `usize` — cheap, stable, no dependencies.
fn hash_token(tok: &str) -> usize {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in tok.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_vector_search_ranks_relevant_first() {
        let vm = VectorMemory::new(128);
        let a = AgentId::new("agent-1");
        vm.add_text(a.clone(), "1".into(), "rust async runtime scheduler", Value::Null)
            .await;
        vm.add_text(a.clone(), "2".into(), "python data analysis pandas", Value::Null)
            .await;
        vm.add_text(
            a.clone(),
            "3".into(),
            "rust memory safety borrow checker",
            Value::Null,
        )
        .await;

        let results = vm.search_text(a.clone(), "rust runtime", 2).await;
        assert_eq!(results.len(), 2);
        // "rust async runtime scheduler" should be the closest match.
        assert_eq!(results[0].0.id, "1");
    }

    #[tokio::test]
    async fn test_vector_search_scoped_to_agent() {
        let vm = VectorMemory::new(64);
        let a1 = AgentId::new("a1");
        let a2 = AgentId::new("a2");
        vm.add_text(a1.clone(), "x".into(), "rust systems programming", Value::Null)
            .await;
        vm.add_text(a2.clone(), "y".into(), "rust systems programming", Value::Null)
            .await;

        let results = vm
            .search_text(a1.clone(), "rust systems", 10)
            .await;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0.id, "x");
    }

    #[tokio::test]
    async fn test_cosine_similarity() {
        let e1 = Embedding::new(vec![1.0, 0.0, 0.0]);
        let e2 = Embedding::new(vec![1.0, 0.0, 0.0]);
        let e3 = Embedding::new(vec![0.0, 1.0, 0.0]);
        assert!((e1.cosine_similarity(&e2) - 1.0).abs() < 1e-5);
        assert!((e1.cosine_similarity(&e3) - 0.0).abs() < 1e-5);
    }
}
