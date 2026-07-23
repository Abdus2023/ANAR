//! Memory subsystem for ANAR
//!
//! Provides multi-layer memory architecture:
//! - Working Memory: Fast, volatile, short-term context
//! - Episodic Memory: Event-based experiences with importance tracking
//! - Semantic Memory: Facts, concepts, and relationships
//! - Session Memory: Conversation-scoped temporary memory

mod working;
mod episodic;
mod semantic;
mod session;
mod vector;
mod memory;

pub use working::*;
pub use episodic::*;
pub use semantic::*;
pub use session::*;
pub use vector::*;
pub use memory::*;

/// Unified memory interface combining all memory layers
pub struct MemorySystem {
    pub working: WorkingMemory,
    pub episodic: EpisodicMemory,
    pub semantic: SemanticMemory,
    pub session: SessionMemory,
    /// Local vector index for embedding/semantic search.
    pub vector: VectorMemory,
}

impl MemorySystem {
    pub fn new() -> Self {
        Self {
            working: WorkingMemory::new(1000),
            episodic: EpisodicMemory::new(10000),
            semantic: SemanticMemory::new(),
            session: SessionMemory::new(1000),
            vector: VectorMemory::new(256),
        }
    }

    /// Consolidate memories across layers
    pub async fn consolidate(&self) -> Result<ConsolidationResult, crate::MemoryError> {
        let new_concepts = self.semantic.consolidate().await?;

        Ok(ConsolidationResult {
            new_concepts_created: new_concepts.len(),
            concept_ids: new_concepts,
        })
    }

    /// Get system-wide memory statistics
    pub async fn stats(&self) -> SystemMemoryStats {
        let semantic_stats = self.semantic.stats().await;

        SystemMemoryStats {
            working_items: self.working.items_count().await,
            episodic_events: self.episodic.events_count().await,
            semantic_facts: semantic_stats.fact_count,
            semantic_concepts: semantic_stats.concept_count,
            semantic_relationships: semantic_stats.relationship_count,
            session_count: self.session.sessions.read().await.len(),
            vector_count: self.vector.count().await,
        }
    }
}

impl Default for MemorySystem {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct ConsolidationResult {
    pub new_concepts_created: usize,
    pub concept_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SystemMemoryStats {
    pub working_items: usize,
    pub episodic_events: usize,
    pub semantic_facts: usize,
    pub semantic_concepts: usize,
    pub semantic_relationships: usize,
    pub session_count: usize,
    pub vector_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anar_event::AgentId;

    #[tokio::test]
    async fn test_memory_system_integration() {
        let mem = MemorySystem::new();
        let agent_id = AgentId::new("test-agent");

        // Store working memory
        let working_item = WorkingItem::new(
            "test_item".to_string(),
            serde_json::json!({"data": "test"}),
        );
        mem.working.store(agent_id.clone(), working_item).await.unwrap();

        // Store episodic memory
        let episode = Episode::new(
            "test_event".to_string(),
            EventType::ToolExecution,
            serde_json::json!({"result": "success"}),
        ).with_agent(agent_id.clone());
        mem.episodic.store(agent_id.clone(), episode).await.unwrap();

        // Store semantic fact
        let fact = Fact {
            id: "fact1".to_string(),
            agent_id: agent_id.clone(),
            subject: "Test".to_string(),
            predicate: "is".to_string(),
            object: "working".to_string(),
            confidence: 1.0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            metadata: std::collections::HashMap::new(),
        };
        mem.semantic.store_fact(fact).await.unwrap();

        // Check stats
        let stats = mem.stats().await;
        assert_eq!(stats.working_items, 1);
        assert_eq!(stats.episodic_events, 1);
        assert_eq!(stats.semantic_facts, 1);
    }
}
