//! Storage Engine
//!
//! Persistence layer for checkpoints, event sourcing, snapshots,
//! and artifact storage.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Checkpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Checkpoint ID
    pub id: String,
    
    /// Agent ID
    pub agent_id: AgentId,
    
    /// State data
    pub state: serde_json::Value,
    
    /// Timestamp
    pub created_at: DateTime<Utc>,
    
    /// State hash (for integrity)
    pub state_hash: String,
}

/// Snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Snapshot ID
    pub id: String,
    
    /// Complete agent state
    pub agent_state: serde_json::Value,
    
    /// Memory references
    pub memory_refs: Vec<String>,
    
    /// Workflow state
    pub workflow_state: Option<serde_json::Value>,
    
    /// Timestamp
    pub created_at: DateTime<Utc>,
}

/// Artifact
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// Artifact ID
    pub id: String,
    
    /// Owner agent
    pub owner: AgentId,
    
    /// Content type
    pub content_type: String,
    
    /// Storage location
    pub location: String,
    
    /// Content hash
    pub hash: String,
    
    /// Provenance
    pub provenance: Vec<String>,
    
    /// Created at
    pub created_at: DateTime<Utc>,
}

/// Storage engine trait
#[async_trait]
pub trait StorageEngine: Send + Sync {
    /// Save a checkpoint
    async fn save_checkpoint(&self, checkpoint: Checkpoint) -> Result<(), StorageError>;
    
    /// Load the latest checkpoint for an agent
    async fn load_checkpoint(&self, agent_id: &AgentId) -> Result<Option<Checkpoint>, StorageError>;
    
    /// Save a snapshot
    async fn save_snapshot(&self, snapshot: Snapshot) -> Result<(), StorageError>;
    
    /// Load a snapshot
    async fn load_snapshot(&self, id: &str) -> Result<Option<Snapshot>, StorageError>;
    
    /// Store an artifact
    async fn store_artifact(&self, artifact: Artifact) -> Result<(), StorageError>;
    
    /// Load an artifact
    async fn load_artifact(&self, id: &str) -> Result<Option<Artifact>, StorageError>;
}

/// Storage errors
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("IO error: {0}")]
    IoError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Integrity check failed")]
    IntegrityCheckFailed,
}

/// In-memory implementation of [`StorageEngine`]: checkpoints, snapshots, and
/// artifacts are held in `RwLock`-guarded maps. Suitable for local runs and
/// tests; swap for a durable backend (e.g. object storage) without changing
/// callers.
#[derive(Clone)]
pub struct InMemoryStorage {
    checkpoints: Arc<RwLock<HashMap<String, Checkpoint>>>,
    snapshots: Arc<RwLock<HashMap<String, Snapshot>>>,
    artifacts: Arc<RwLock<HashMap<String, Artifact>>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self {
            checkpoints: Arc::new(RwLock::new(HashMap::new())),
            snapshots: Arc::new(RwLock::new(HashMap::new())),
            artifacts: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl StorageEngine for InMemoryStorage {
    async fn save_checkpoint(&self, checkpoint: Checkpoint) -> Result<(), StorageError> {
        self.checkpoints
            .write()
            .await
            .insert(checkpoint.id.clone(), checkpoint);
        Ok(())
    }

    async fn load_checkpoint(&self, agent_id: &AgentId) -> Result<Option<Checkpoint>, StorageError> {
        let found = self
            .checkpoints
            .read()
            .await
            .values()
            .filter(|c| &c.agent_id == agent_id)
            .max_by_key(|c| c.created_at)
            .cloned();
        Ok(found)
    }

    async fn save_snapshot(&self, snapshot: Snapshot) -> Result<(), StorageError> {
        self.snapshots
            .write()
            .await
            .insert(snapshot.id.clone(), snapshot);
        Ok(())
    }

    async fn load_snapshot(&self, id: &str) -> Result<Option<Snapshot>, StorageError> {
        Ok(self.snapshots.read().await.get(id).cloned())
    }

    async fn store_artifact(&self, artifact: Artifact) -> Result<(), StorageError> {
        self.artifacts
            .write()
            .await
            .insert(artifact.id.clone(), artifact);
        Ok(())
    }

    async fn load_artifact(&self, id: &str) -> Result<Option<Artifact>, StorageError> {
        Ok(self.artifacts.read().await.get(id).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_checkpoint_roundtrip() {
        let store = InMemoryStorage::new();
        let cp = Checkpoint {
            id: "cp1".into(),
            agent_id: AgentId::new("agent-1"),
            state: serde_json::json!({ "step": 3 }),
            created_at: chrono::Utc::now(),
            state_hash: "abc".into(),
        };
        store.save_checkpoint(cp).await.unwrap();
        let loaded = store.load_checkpoint(&AgentId::new("agent-1")).await.unwrap();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().id, "cp1");
    }

    #[tokio::test]
    async fn test_artifact_roundtrip() {
        let store = InMemoryStorage::new();
        let art = Artifact {
            id: "a1".into(),
            owner: AgentId::new("agent-1"),
            content_type: "text/plain".into(),
            location: "mem://a1".into(),
            hash: "h".into(),
            provenance: vec![],
            created_at: chrono::Utc::now(),
        };
        store.store_artifact(art).await.unwrap();
        assert!(store.load_artifact("a1").await.unwrap().is_some());
        assert!(store.load_artifact("missing").await.unwrap().is_none());
    }
}
