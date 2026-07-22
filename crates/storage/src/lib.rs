//! Storage Engine
//!
//! Persistence layer for checkpoints, event sourcing, snapshots,
//! and artifact storage.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;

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
