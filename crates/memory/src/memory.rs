use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use anar_event::AgentId;

/// Memory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    /// Unique identifier
    pub id: String,
    
    /// Agent that owns this memory
    pub agent_id: AgentId,
    
    /// Memory type
    pub memory_type: MemoryType,
    
    /// Content
    pub content: String,
    
    /// Metadata
    pub metadata: serde_json::Value,
    
    /// Importance score (0.0 to 1.0)
    pub importance: f64,
    
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    
    /// Last accessed timestamp
    pub last_accessed: DateTime<Utc>,
    
    /// Access count
    pub access_count: u64,
}

impl MemoryEntry {
    /// Create a new memory entry
    pub fn new(agent_id: AgentId, content: impl Into<String>, memory_type: MemoryType) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            agent_id,
            memory_type,
            content: content.into(),
            metadata: serde_json::Value::Null,
            importance: 0.5,
            created_at: now,
            last_accessed: now,
            access_count: 0,
        }
    }
    
    /// Set importance
    pub fn with_importance(mut self, importance: f64) -> Self {
        self.importance = importance.clamp(0.0, 1.0);
        self
    }
    
    /// Set metadata
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }
    
    /// Record access
    pub fn record_access(&mut self) {
        self.last_accessed = Utc::now();
        self.access_count += 1;
    }
}

/// Memory types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryType {
    /// Short-term volatile memory
    Working,
    
    /// Conversation/session context
    Session,
    
    /// Experiences and events
    Episodic,
    
    /// Facts and knowledge
    Semantic,
    
    /// Long-term archive
    Archive,
}

/// Memory trait
#[async_trait]
pub trait Memory: Send + Sync {
    /// Store a memory
    async fn store(&self, entry: MemoryEntry) -> Result<(), MemoryError>;
    
    /// Retrieve memories matching a query
    async fn retrieve(&self, agent_id: &AgentId, query: &str) -> Result<Vec<MemoryEntry>, MemoryError>;
    
    /// Get a specific memory by ID
    async fn get(&self, id: &str) -> Result<Option<MemoryEntry>, MemoryError>;
    
    /// Delete a memory
    async fn delete(&self, id: &str) -> Result<(), MemoryError>;
    
    /// Clear all memories for an agent
    async fn clear(&self, agent_id: &AgentId) -> Result<(), MemoryError>;
}

/// Memory errors
#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Memory not found: {0}")]
    NotFound(String),

    #[error("Memory access denied: {0}")]
    AccessDenied(String),

    #[error("Memory storage error: {0}")]
    StorageError(String),

    #[error("Memory capacity exceeded")]
    CapacityExceeded,

    #[error("Serialization error: {0}")]
    SerializationError(String),
}
