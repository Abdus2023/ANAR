use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

use anar_event::AgentId;

/// Working memory - fast, volatile, agent-local storage
pub struct WorkingMemory {
    items: Arc<RwLock<std::collections::HashMap<AgentId, VecDeque<WorkingItem>>>>,
    max_items_per_agent: usize,
}

/// A working memory item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkingItem {
    pub id: String,
    pub content: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub access_count: u64,
    pub last_accessed: DateTime<Utc>,
    pub metadata: std::collections::HashMap<String, String>,
}

impl WorkingItem {
    pub fn new(id: String, content: serde_json::Value) -> Self {
        let now = Utc::now();
        Self {
            id,
            content,
            created_at: now,
            access_count: 0,
            last_accessed: now,
            metadata: std::collections::HashMap::new(),
        }
    }

    pub fn with_metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }

    pub fn record_access(&mut self) {
        self.access_count += 1;
        self.last_accessed = Utc::now();
    }
}

impl WorkingMemory {
    pub fn new(max_items_per_agent: usize) -> Self {
        Self {
            items: Arc::new(RwLock::new(std::collections::HashMap::new())),
            max_items_per_agent,
        }
    }

    /// Store an item for an agent
    pub async fn store(&self, agent_id: AgentId, item: WorkingItem) -> Result<(), MemoryError> {
        let mut items = self.items.write().await;
        let agent_items = items.entry(agent_id).or_insert_with(VecDeque::new);

        // Enforce capacity (FIFO eviction)
        while agent_items.len() >= self.max_items_per_agent {
            agent_items.pop_front();
        }

        agent_items.push_back(item);
        Ok(())
    }

    /// Retrieve all items for an agent
    pub async fn get_all(&self, agent_id: &AgentId) -> Vec<WorkingItem> {
        let items = self.items.read().await;
        items.get(agent_id).map_or_else(Vec::new, |q| q.iter().cloned().collect())
    }

    /// Get most recent items
    pub async fn recent(&self, agent_id: &AgentId, count: usize) -> Vec<WorkingItem> {
        let items = self.items.read().await;
        items.get(agent_id)
            .map_or_else(Vec::new, |q| q.iter().rev().take(count).cloned().collect())
    }

    /// Search items by content
    pub async fn search(&self, agent_id: &AgentId, query: &str) -> Vec<WorkingItem> {
        let items = self.items.read().await;
        let query_lower = query.to_lowercase();

        items.get(agent_id)
            .map_or_else(Vec::new, |q| {
                q.iter()
                    .filter(|item| {
                        item.content.to_string().to_lowercase().contains(&query_lower)
                    })
                    .cloned()
                    .collect()
            })
    }

    /// Remove an item by ID
    pub async fn remove(&self, agent_id: &AgentId, item_id: &str) -> bool {
        let mut items = self.items.write().await;
        if let Some(agent_items) = items.get_mut(agent_id) {
            let initial_len = agent_items.len();
            agent_items.retain(|item| item.id != item_id);
            return agent_items.len() < initial_len;
        }
        false
    }

    /// Clear all items for an agent
    pub async fn clear(&self, agent_id: &AgentId) {
        let mut items = self.items.write().await;
        items.remove(agent_id);
    }

    /// Get item count for an agent
    pub async fn items_count(&self) -> usize {
        let items = self.items.read().await;
        items.values().map(|q| q.len()).sum()
    }
}

impl Default for WorkingMemory {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Storage error: {0}")]
    StorageError(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Capacity exceeded")]
    CapacityExceeded,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_and_retrieve() {
        let mem = WorkingMemory::new(100);
        let agent_id = AgentId::new("agent1");

        let item = WorkingItem::new("item1".to_string(), serde_json::json!("hello"));
        mem.store(agent_id.clone(), item).await.unwrap();

        let items = mem.get_all(&agent_id).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "item1");
    }

    #[tokio::test]
    async fn test_capacity_eviction() {
        let mem = WorkingMemory::new(3);
        let agent_id = AgentId::new("agent1");

        for i in 0..5 {
            let item = WorkingItem::new(format!("item{}", i), serde_json::json!(i));
            mem.store(agent_id.clone(), item).await.unwrap();
        }

        let items = mem.get_all(&agent_id).await;
        assert_eq!(items.len(), 3);
        // Should have the last 3 items
        assert_eq!(items[0].id, "item2");
    }

    #[tokio::test]
    async fn test_search() {
        let mem = WorkingMemory::new(100);
        let agent_id = AgentId::new("agent1");

        mem.store(agent_id.clone(), WorkingItem::new("1".to_string(), serde_json::json!("Rust programming"))).await.unwrap();
        mem.store(agent_id.clone(), WorkingItem::new("2".to_string(), serde_json::json!("Python scripting"))).await.unwrap();
        mem.store(agent_id.clone(), WorkingItem::new("3".to_string(), serde_json::json!("Rust async runtime"))).await.unwrap();

        let results = mem.search(&agent_id, "rust").await;
        assert_eq!(results.len(), 2);
    }
}
