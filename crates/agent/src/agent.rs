use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::{AgentContext, AgentState};
use anar_event::{AgentId, Goal};

/// Observation from the environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub content: String,
    pub metadata: serde_json::Value,
}

impl Observation {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            metadata: serde_json::Value::Null,
        }
    }
    
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }
}

/// Plan created by the agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub goal: String,
    pub steps: Vec<String>,
}

impl Plan {
    pub fn new(goal: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            goal: goal.into(),
            steps: vec![],
        }
    }
    
    pub fn with_steps(mut self, steps: Vec<String>) -> Self {
        self.steps = steps;
        self
    }
}

/// Result of executing an action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub success: bool,
    pub output: Option<serde_json::Value>,
    pub error: Option<String>,
}

impl ActionResult {
    pub fn success(output: impl Into<String>) -> Self {
        Self {
            success: true,
            output: Some(serde_json::Value::String(output.into())),
            error: None,
        }
    }
    
    pub fn failure(error: impl Into<String>) -> Self {
        Self {
            success: false,
            output: None,
            error: Some(error.into()),
        }
    }
}

/// Yield types for cooperative scheduling
#[derive(Debug, Clone)]
pub enum AgentYield {
    /// Agent wants to continue execution
    Continue,
    /// Agent needs a tool invocation
    NeedTool(String),
    /// Agent needs memory access
    NeedMemory(String),
    /// Agent is waiting for an event
    Waiting(String),
    /// Agent has completed its goal
    Completed,
    /// Agent is blocked on a dependency
    Blocked(String),
}

/// The core Agent trait
///
/// This is the fundamental abstraction of the Agent Runtime.
/// Unlike Tokio's Future, an Agent has:
/// - Persistent identity
/// - Goals and plans
/// - Memory and state
/// - Tools and capabilities
/// - Policy constraints
#[async_trait]
pub trait Agent: Send + Sync {
    /// Initialize the agent
    async fn initialize(&mut self, ctx: AgentContext) -> Result<(), AgentError>;
    
    /// Perceive the environment
    async fn observe(&mut self) -> Result<Observation, AgentError>;
    
    /// Create a plan to achieve the goal
    async fn plan(&mut self) -> Result<Plan, AgentError>;
    
    /// Execute the plan
    async fn execute(&mut self, plan: Plan) -> Result<ActionResult, AgentError>;
    
    /// Reflect on the results
    async fn reflect(&mut self, result: ActionResult) -> Result<(), AgentError>;
    
    /// Checkpoint the agent state
    async fn checkpoint(&mut self) -> Result<(), AgentError>;
    
    /// Get the agent's ID
    fn id(&self) -> AgentId;
    
    /// Get the current goal
    fn goal(&self) -> Option<&Goal>;
    
    /// Set the agent's goal
    fn set_goal(&mut self, goal: Goal);
    
    /// Check if the agent has completed
    fn is_completed(&self) -> bool;
    
    /// Get the current state
    fn state(&self) -> AgentState;
    
    /// Cooperative yield point
    async fn yield_point(&mut self) -> AgentYield {
        AgentYield::Continue
    }
}

/// Agent errors
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Agent initialization failed: {0}")]
    InitializationError(String),
    
    #[error("Agent execution failed: {0}")]
    ExecutionError(String),
    
    #[error("Agent planning failed: {0}")]
    PlanningError(String),
    
    #[error("Agent observation failed: {0}")]
    ObservationError(String),
    
    #[error("Agent checkpoint failed: {0}")]
    CheckpointError(String),
    
    #[error("Agent reflection failed: {0}")]
    ReflectionError(String),
    
    #[error("Invalid state transition: {from:?} -> {to:?}")]
    InvalidStateTransition {
        from: AgentState,
        to: AgentState,
    },
}
