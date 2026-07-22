//! Workflow Engine
//!
//! Executes workflow graphs with durable execution, retries,
//! compensation, and checkpoint recovery.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Workflow definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
}

/// Workflow node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    pub id: String,
    pub name: String,
    pub node_type: WorkflowNodeType,
    pub retry_policy: Option<RetryPolicy>,
    pub timeout: Option<std::time::Duration>,
}

/// Node types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkflowNodeType {
    /// Start node
    Start,
    /// Execute an action
    Action(String),
    /// Invoke a tool
    Tool(String),
    /// Decision point
    Decision,
    /// Wait for human approval
    HumanApproval,
    /// Parallel fork
    Fork(Vec<String>),
    /// Parallel join
    Join,
    /// End node
    End,
}

/// Workflow edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub from: String,
    pub to: String,
    pub condition: Option<String>,
}

/// Retry policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_backoff_ms: u64,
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

/// Workflow instance (running workflow)
#[derive(Debug, Clone)]
pub struct WorkflowInstance {
    pub id: String,
    pub definition_id: String,
    pub state: WorkflowInstanceState,
    pub current_node: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub variables: HashMap<String, serde_json::Value>,
    pub history: Vec<WorkflowEvent>,
}

/// Workflow instance state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowInstanceState {
    Created,
    Running,
    Waiting,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// Workflow event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkflowEvent {
    Started { timestamp: DateTime<Utc> },
    NodeEntered { node_id: String, timestamp: DateTime<Utc> },
    NodeCompleted { node_id: String, timestamp: DateTime<Utc> },
    NodeFailed { node_id: String, error: String, timestamp: DateTime<Utc> },
    RetryAttempt { node_id: String, attempt: u32, timestamp: DateTime<Utc> },
    WaitingForApproval { node_id: String, timestamp: DateTime<Utc> },
    Completed { timestamp: DateTime<Utc> },
    Failed { error: String, timestamp: DateTime<Utc> },
    Cancelled { timestamp: DateTime<Utc> },
}

/// Workflow engine
pub struct WorkflowEngine {
    definitions: Arc<RwLock<HashMap<String, WorkflowDefinition>>>,
    instances: Arc<RwLock<HashMap<String, WorkflowInstance>>>,
}

impl WorkflowEngine {
    /// Create a new workflow engine
    pub fn new() -> Self {
        Self {
            definitions: Arc::new(RwLock::new(HashMap::new())),
            instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Register a workflow definition
    pub async fn register_definition(&self, definition: WorkflowDefinition) {
        self.definitions.write().await.insert(definition.id.clone(), definition);
    }
    
    /// Create a workflow instance
    pub async fn create_instance(
        &self,
        definition_id: &str,
    ) -> Result<String, WorkflowEngineError> {
        let definitions = self.definitions.read().await;
        let definition = definitions.get(definition_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(definition_id.to_string()))?;
        
        let instance_id = uuid::Uuid::new_v4().to_string();
        let instance = WorkflowInstance {
            id: instance_id.clone(),
            definition_id: definition_id.to_string(),
            state: WorkflowInstanceState::Created,
            current_node: None,
            started_at: Utc::now(),
            completed_at: None,
            variables: HashMap::new(),
            history: vec![WorkflowEvent::Started { timestamp: Utc::now() }],
        };
        
        self.instances.write().await.insert(instance_id.clone(), instance);
        Ok(instance_id)
    }
    
    /// Get workflow instance status
    pub async fn get_instance(
        &self,
        instance_id: &str,
    ) -> Option<WorkflowInstance> {
        self.instances.read().await.get(instance_id).cloned()
    }
    
    /// Pause a workflow
    pub async fn pause(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        if instance.state != WorkflowInstanceState::Running {
            return Err(WorkflowEngineError::InvalidState(
                format!("Cannot pause workflow in state {:?}", instance.state)
            ));
        }
        
        instance.state = WorkflowInstanceState::Paused;
        Ok(())
    }
    
    /// Resume a paused workflow
    pub async fn resume(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        if instance.state != WorkflowInstanceState::Paused {
            return Err(WorkflowEngineError::InvalidState(
                format!("Cannot resume workflow in state {:?}", instance.state)
            ));
        }
        
        instance.state = WorkflowInstanceState::Running;
        Ok(())
    }
    
    /// Cancel a workflow
    pub async fn cancel(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        instance.state = WorkflowInstanceState::Cancelled;
        instance.completed_at = Some(Utc::now());
        instance.history.push(WorkflowEvent::Cancelled { timestamp: Utc::now() });
        Ok(())
    }
    
    /// Get all running instances
    pub async fn running_instances(&self) -> Vec<WorkflowInstance> {
        self.instances.read().await.values()
            .filter(|i| i.state == WorkflowInstanceState::Running)
            .cloned()
            .collect()
    }
}

impl Default for WorkflowEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Workflow engine errors
#[derive(Debug, thiserror::Error)]
pub enum WorkflowEngineError {
    #[error("Workflow not found: {0}")]
    NotFound(String),
    
    #[error("Invalid state: {0}")]
    InvalidState(String),
    
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}
