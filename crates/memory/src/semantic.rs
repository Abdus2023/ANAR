use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

use anar_agent::AgentId;

/// Semantic memory layer - stores facts, knowledge, and relationships
pub struct SemanticMemory {
    facts: Arc<RwLock<HashMap<String, Fact>>>,
    concepts: Arc<RwLock<HashMap<String, Concept>>>,
    relationships: Arc<RwLock<Vec<Relationship>>>,
}

/// A fact in semantic memory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    pub id: String,
    pub agent_id: AgentId,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    pub confidence: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: HashMap<String, String>,
}

/// A concept (cluster of related facts)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Concept {
    pub id: String,
    pub name: String,
    pub description: String,
    pub fact_ids: Vec<String>,
    pub related_concept_ids: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// Relationship between concepts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: String,
    pub from_concept: String,
    pub to_concept: String,
    pub relation_type: String,
    pub strength: f64,
}

impl SemanticMemory {
    pub fn new() -> Self {
        Self {
            facts: Arc::new(RwLock::new(HashMap::new())),
            concepts: Arc::new(RwLock::new(HashMap::new())),
            relationships: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Store a fact
    pub async fn store_fact(&self, fact: Fact) -> Result<(), MemoryError> {
        let mut facts = self.facts.write().await;
        facts.insert(fact.id.clone(), fact);
        Ok(())
    }

    /// Query facts by pattern
    pub async fn query_facts(&self, subject: Option<&str>, predicate: Option<&str>, object: Option<&str>) -> Vec<Fact> {
        let facts = self.facts.read().await;
        facts.values()
            .filter(|f| {
                subject.map_or(true, |s| f.subject == s) &&
                predicate.map_or(true, |p| f.predicate == p) &&
                object.map_or(true, |o| f.object == o)
            })
            .cloned()
            .collect()
    }

    /// Store a concept
    pub async fn store_concept(&self, concept: Concept) -> Result<(), MemoryError> {
        let mut concepts = self.concepts.write().await;
        concepts.insert(concept.id.clone(), concept);
        Ok(())
    }

    /// Query concepts by name
    pub async fn query_concepts(&self, name: &str) -> Vec<Concept> {
        let concepts = self.concepts.read().await;
        concepts.values()
            .filter(|c| c.name.contains(name))
            .cloned()
            .collect()
    }

    /// Store a relationship
    pub async fn store_relationship(&self, rel: Relationship) -> Result<(), MemoryError> {
        let mut relationships = self.relationships.write().await;
        relationships.push(rel);
        Ok(())
    }

    /// Query relationships for a concept
    pub async fn query_relationships(&self, concept_id: &str) -> Vec<Relationship> {
        let relationships = self.relationships.read().await;
        relationships.iter()
            .filter(|r| r.from_concept == concept_id || r.to_concept == concept_id)
            .cloned()
            .collect()
    }

    /// Get concept graph (concept + related concepts)
    pub async fn get_concept_graph(&self, concept_id: &str, depth: usize) -> HashMap<String, Concept> {
        let mut result = HashMap::new();
        let mut to_visit = vec![(concept_id.to_string(), 0)];

        while let Some((id, current_depth)) = to_visit.pop() {
            if current_depth > depth {
                continue;
            }

            let concepts = self.concepts.read().await;
            if let Some(concept) = concepts.get(&id) {
                result.insert(id.clone(), concept.clone());

                // Add related concepts to visit
                for related_id in &concept.related_concept_ids {
                    if !result.contains_key(related_id) {
                        to_visit.push((related_id.clone(), current_depth + 1));
                    }
                }
            }
        }

        result
    }

    /// Consolidate facts into concepts
    pub async fn consolidate(&self) -> Result<Vec<String>, MemoryError> {
        // Simple consolidation: group facts by subject
        let facts = self.facts.read().await;
        let mut subject_groups: HashMap<String, Vec<&Fact>> = HashMap::new();

        for fact in facts.values() {
            subject_groups.entry(fact.subject.clone())
                .or_insert_with(Vec::new)
                .push(fact);
        }

        let mut created_concepts = Vec::new();

        for (subject, group_facts) in subject_groups {
            if group_facts.len() >= 3 { // Only create concept if enough facts
                let concept_id = format!("concept_{}", uuid::Uuid::new_v4());
                let concept = Concept {
                    id: concept_id.clone(),
                    name: subject,
                    description: format!("Auto-generated concept from {} facts", group_facts.len()),
                    fact_ids: group_facts.iter().map(|f| f.id.clone()).collect(),
                    related_concept_ids: Vec::new(),
                    created_at: Utc::now(),
                };

                drop(facts);
                self.store_concept(concept).await?;
                created_concepts.push(concept_id);
                break;
            }
        }

        Ok(created_concepts)
    }

    /// Get memory statistics
    pub async fn stats(&self) -> MemoryStats {
        let facts = self.facts.read().await;
        let concepts = self.concepts.read().await;
        let relationships = self.relationships.read().await;

        MemoryStats {
            fact_count: facts.len(),
            concept_count: concepts.len(),
            relationship_count: relationships.len(),
        }
    }
}

impl Default for SemanticMemory {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub fact_count: usize,
    pub concept_count: usize,
    pub relationship_count: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Storage error: {0}")]
    StorageError(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_and_query_fact() {
        let mem = SemanticMemory::new();
        let fact = Fact {
            id: "fact1".to_string(),
            agent_id: AgentId::new("agent1"),
            subject: "Rust".to_string(),
            predicate: "is".to_string(),
            object: "memory-safe".to_string(),
            confidence: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            metadata: HashMap::new(),
        };

        mem.store_fact(fact.clone()).await.unwrap();
        let results = mem.query_facts(Some("Rust"), None, None).await;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "fact1");
    }

    #[tokio::test]
    async fn test_consolidation() {
        let mem = SemanticMemory::new();

        // Store multiple facts about same subject
        for i in 0..5 {
            let fact = Fact {
                id: format!("fact{}", i),
                agent_id: AgentId::new("agent1"),
                subject: "Tokio".to_string(),
                predicate: "has".to_string(),
                object: format!("feature{}", i),
                confidence: 1.0,
                created_at: Utc::now(),
                updated_at: Utc::now(),
                metadata: HashMap::new(),
            };
            mem.store_fact(fact).await.unwrap();
        }

        let created = mem.consolidate().await.unwrap();
        assert!(!created.is_empty());
    }
}
