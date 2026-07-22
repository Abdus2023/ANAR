use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

use anar_event::AgentId;

/// Episodic memory - stores agent experiences and events
pub struct EpisodicMemory {
    episodes: Arc<RwLock<std::collections::HashMap<AgentId, Vec<Episode>>>>,
    max_episodes_per_agent: usize,
}

/// An episode (experience)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub agent_id: AgentId,
    pub event_type: EventType,
    pub description: String,
    pub data: serde_json::Value,
    pub importance: f64,
    pub emotional_valence: f64,
    pub created_at: DateTime<Utc>,
    pub metadata: std::collections::HashMap<String, String>,
}

/// Event types for episodes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventType {
    // Agent lifecycle
    AgentCreated,
    AgentStarted,
    AgentCompleted,
    AgentFailed,

    // Goal events
    GoalAssigned,
    GoalAchieved,
    GoalFailed,

    // Tool events
    ToolExecuted,
    ToolFailed,
    ToolDiscovered,

    // Interaction events
    MessageReceived,
    MessageSent,
    HumanInteraction,

    // Learning events
    NewSkillAcquired,
    MistakeMade,
    InsightGained,

    // Custom
    Custom(String),
}

impl Episode {
    pub fn new(id: String, event_type: EventType, data: serde_json::Value) -> Self {
        Self {
            id,
            agent_id: AgentId::new("unknown"),
            event_type,
            description: String::new(),
            data,
            importance: 0.5,
            emotional_valence: 0.0,
            created_at: Utc::now(),
            metadata: std::collections::HashMap::new(),
        }
    }

    pub fn with_agent(mut self, agent_id: AgentId) -> Self {
        self.agent_id = agent_id;
        self
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn with_importance(mut self, importance: f64) -> Self {
        self.importance = importance.clamp(0.0, 1.0);
        self
    }

    pub fn with_valence(mut self, valence: f64) -> Self {
        self.emotional_valence = valence.clamp(-1.0, 1.0);
        self
    }
}

impl EpisodicMemory {
    pub fn new(max_episodes_per_agent: usize) -> Self {
        Self {
            episodes: Arc::new(RwLock::new(std::collections::HashMap::new())),
            max_episodes_per_agent,
        }
    }

    /// Store an episode
    pub async fn store(&self, agent_id: AgentId, mut episode: Episode) -> Result<(), MemoryError> {
        episode.agent_id = agent_id.clone();

        let mut episodes = self.episodes.write().await;
        let agent_episodes = episodes.entry(agent_id.clone()).or_insert_with(Vec::new);

        // Enforce capacity (remove least important)
        while agent_episodes.len() >= self.max_episodes_per_agent {
            if let Some(min_idx) = agent_episodes.iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.importance.partial_cmp(&b.importance).unwrap())
                .map(|(idx, _)| idx)
            {
                agent_episodes.remove(min_idx);
            }
        }

        agent_episodes.push(episode);
        Ok(())
    }

    /// Get all episodes for an agent
    pub async fn get_all(&self, agent_id: &AgentId) -> Vec<Episode> {
        let episodes = self.episodes.read().await;
        episodes.get(agent_id).cloned().unwrap_or_default()
    }

    /// Get recent episodes
    pub async fn recent(&self, agent_id: &AgentId, count: usize) -> Vec<Episode> {
        let episodes = self.episodes.read().await;
        episodes.get(agent_id)
            .map_or_else(Vec::new, |eps| {
                eps.iter().rev().take(count).cloned().collect()
            })
    }

    /// Query episodes by event type
    pub async fn by_type(&self, agent_id: &AgentId, event_type: &EventType) -> Vec<Episode> {
        let episodes = self.episodes.read().await;
        episodes.get(agent_id)
            .map_or_else(Vec::new, |eps| {
                eps.iter().filter(|e| &e.event_type == event_type).cloned().collect()
            })
    }

    /// Query episodes by importance threshold
    pub async fn important(&self, agent_id: &AgentId, min_importance: f64) -> Vec<Episode> {
        let episodes = self.episodes.read().await;
        episodes.get(agent_id)
            .map_or_else(Vec::new, |eps| {
                eps.iter().filter(|e| e.importance >= min_importance).cloned().collect()
            })
    }

    /// Search episodes by description
    pub async fn search(&self, agent_id: &AgentId, query: &str) -> Vec<Episode> {
        let episodes = self.episodes.read().await;
        let query_lower = query.to_lowercase();

        episodes.get(agent_id)
            .map_or_else(Vec::new, |eps| {
                eps.iter()
                    .filter(|e| e.description.to_lowercase().contains(&query_lower))
                    .cloned()
                    .collect()
            })
    }

    /// Get episodes count for all agents
    pub async fn events_count(&self) -> usize {
        let episodes = self.episodes.read().await;
        episodes.values().map(|eps| eps.len()).sum()
    }

    /// Forget low-importance episodes
    pub async fn forget_below(&self, agent_id: &AgentId, threshold: f64) -> usize {
        let mut episodes = self.episodes.write().await;
        if let Some(agent_episodes) = episodes.get_mut(agent_id) {
            let before = agent_episodes.len();
            agent_episodes.retain(|e| e.importance >= threshold);
            return before - agent_episodes.len();
        }
        0
    }
}

impl Default for EpisodicMemory {
    fn default() -> Self {
        Self::new(10000)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Storage error: {0}")]
    StorageError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_and_retrieve() {
        let mem = EpisodicMemory::new(100);
        let agent_id = AgentId::new("agent1");

        let episode = Episode::new("e1".to_string(), EventType::GoalAchieved, serde_json::json!({}))
            .with_agent(agent_id.clone())
            .with_description("Completed analysis task")
            .with_importance(0.8);

        mem.store(agent_id.clone(), episode).await.unwrap();

        let episodes = mem.get_all(&agent_id).await;
        assert_eq!(episodes.len(), 1);
        assert_eq!(episodes[0].description, "Completed analysis task");
    }

    #[tokio::test]
    async fn test_query_by_type() {
        let mem = EpisodicMemory::new(100);
        let agent_id = AgentId::new("agent1");

        mem.store(agent_id.clone(), Episode::new("1".to_string(), EventType::ToolExecuted, serde_json::json!({})).with_agent(agent_id.clone())).await.unwrap();
        mem.store(agent_id.clone(), Episode::new("2".to_string(), EventType::GoalAchieved, serde_json::json!({})).with_agent(agent_id.clone())).await.unwrap();
        mem.store(agent_id.clone(), Episode::new("3".to_string(), EventType::ToolExecuted, serde_json::json!({})).with_agent(agent_id.clone())).await.unwrap();

        let tool_episodes = mem.by_type(&agent_id, &EventType::ToolExecuted).await;
        assert_eq!(tool_episodes.len(), 2);
    }

    #[tokio::test]
    async fn test_forget() {
        let mem = EpisodicMemory::new(100);
        let agent_id = AgentId::new("agent1");

        mem.store(agent_id.clone(), Episode::new("1".to_string(), EventType::Custom("a".to_string()), serde_json::json!({})).with_agent(agent_id.clone()).with_importance(0.1)).await.unwrap();
        mem.store(agent_id.clone(), Episode::new("2".to_string(), EventType::Custom("b".to_string()), serde_json::json!({})).with_agent(agent_id.clone()).with_importance(0.9)).await.unwrap();

        let forgotten = mem.forget_below(&agent_id, 0.5).await;
        assert_eq!(forgotten, 1);
        assert_eq!(mem.get_all(&agent_id).await.len(), 1);
    }
}
