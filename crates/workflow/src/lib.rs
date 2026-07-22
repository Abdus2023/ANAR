//! Workflow Engine
//!
//! Executes agent goals through workflow graphs with state machines,
//! retries, compensation, and checkpoint recovery.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Workflow definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    /// Unique identifier
    pub id: String,
    
    /// Workflow name
    pub name: String,
    
    /// Steps/nodes
    pub nodes: Vec<WorkflowNode>,
    
    /// Current state
    pub state: WorkflowState,
    
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

/// Workflow node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    /// Node ID
    pub id: String,
    
    /// Node type
    pub node_type: NodeType,
    
    /// Next nodes (for DAG)
    pub next: Vec<String>,
    
    /// Retry policy
    pub retry_policy: Option<RetryPolicy>,
}

/// Node types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeType {
    /// Execute an action
    Action(String),
    
    /// Invoke a tool
    Tool(String),
    
    /// Decision point
    Decision,
    
    /// Wait for approval
    HumanApproval,
    
    /// Parallel fork
    Fork(Vec<String>),
    
    /// Parallel join
    Join,
    
    /// End node
    End,
}

/// Workflow state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowState {
    Created,
    Planning,
    Running,
    Waiting,
    Failed,
    Completed,
    Cancelled,
}

/// Retry policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    /// Maximum retry attempts
    pub max_attempts: u32,
    
    /// Initial backoff
    pub initial_backoff_ms: u64,
    
    /// Backoff multiplier
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_backoff_ms: 1000,
            backoff_multiplier: 2.0,
        }
    }
}

/// Workflow engine trait
#[async_trait]
pub trait WorkflowEngine: Send + Sync {
    /// Create a new workflow
    async fn create(&self, workflow: Workflow) -> Result<String, WorkflowError>;
    
    /// Start a workflow
    async fn start(&self, id: &str) -> Result<(), WorkflowError>;
    
    /// Pause a workflow
    async fn pause(&self, id: &str) -> Result<(), WorkflowError>;
    
    /// Resume a workflow
    async fn resume(&self, id: &str) -> Result<(), WorkflowError>;
    
    /// Cancel a workflow
    async fn cancel(&self, id: &str) -> Result<(), WorkflowError>;
    
    /// Get workflow status
    async fn status(&self, id: &str) -> Result<WorkflowState, WorkflowError>;
}

/// Workflow errors
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Workflow not found: {0}")]
    NotFound(String),
    
    #[error("Invalid state transition: {0}")]
    InvalidTransition(String),
    
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Checkpoint failed: {0}")]
    CheckpointFailed(String),
}
