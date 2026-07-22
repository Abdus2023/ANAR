use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for events
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EventId(Uuid);

impl EventId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for EventId {
    fn default() -> Self {
        Self::new()
    }
}

/// Agent identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentId(pub String);

impl AgentId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// Workflow identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowId(pub String);

/// Tool identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolId(pub String);

/// Goal representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub description: String,
    pub priority: Priority,
}

/// Priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Normal,
    High,
    Critical,
}

/// Runtime event types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum RuntimeEvent {
    // Agent lifecycle events
    AgentCreated {
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    AgentStarted {
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    AgentPaused {
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    AgentResumed {
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    AgentCompleted {
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    AgentFailed {
        agent_id: AgentId,
        error: String,
        timestamp: DateTime<Utc>,
    },
    
    // Goal events
    GoalAssigned {
        agent_id: AgentId,
        goal: Goal,
        timestamp: DateTime<Utc>,
    },
    GoalCompleted {
        agent_id: AgentId,
        goal_id: String,
        timestamp: DateTime<Utc>,
    },
    
    // Tool events
    ToolInvoked {
        agent_id: AgentId,
        tool_id: ToolId,
        timestamp: DateTime<Utc>,
    },
    ToolCompleted {
        agent_id: AgentId,
        tool_id: ToolId,
        success: bool,
        timestamp: DateTime<Utc>,
    },
    ToolFailed {
        agent_id: AgentId,
        tool_id: ToolId,
        error: String,
        timestamp: DateTime<Utc>,
    },
    
    // Memory events
    MemoryStored {
        agent_id: AgentId,
        memory_id: String,
        timestamp: DateTime<Utc>,
    },
    MemoryRetrieved {
        agent_id: AgentId,
        memory_id: String,
        timestamp: DateTime<Utc>,
    },
    
    // Workflow events
    WorkflowStarted {
        workflow_id: WorkflowId,
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    WorkflowCompleted {
        workflow_id: WorkflowId,
        agent_id: AgentId,
        timestamp: DateTime<Utc>,
    },
    WorkflowFailed {
        workflow_id: WorkflowId,
        agent_id: AgentId,
        error: String,
        timestamp: DateTime<Utc>,
    },
    
    // Policy events
    PolicyDecision {
        agent_id: AgentId,
        action: String,
        decision: PolicyDecisionType,
        timestamp: DateTime<Utc>,
    },
    PolicyViolation {
        agent_id: AgentId,
        action: String,
        reason: String,
        timestamp: DateTime<Utc>,
    },
    
    // System events
    RuntimeStarted {
        timestamp: DateTime<Utc>,
    },
    RuntimeStopping {
        timestamp: DateTime<Utc>,
    },
    
    // Custom events
    Custom {
        event_type: String,
        payload: serde_json::Value,
        timestamp: DateTime<Utc>,
    },
}

impl RuntimeEvent {
    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            RuntimeEvent::AgentCreated { timestamp, .. }
            | RuntimeEvent::AgentStarted { timestamp, .. }
            | RuntimeEvent::AgentPaused { timestamp, .. }
            | RuntimeEvent::AgentResumed { timestamp, .. }
            | RuntimeEvent::AgentCompleted { timestamp, .. }
            | RuntimeEvent::AgentFailed { timestamp, .. }
            | RuntimeEvent::GoalAssigned { timestamp, .. }
            | RuntimeEvent::GoalCompleted { timestamp, .. }
            | RuntimeEvent::ToolInvoked { timestamp, .. }
            | RuntimeEvent::ToolCompleted { timestamp, .. }
            | RuntimeEvent::ToolFailed { timestamp, .. }
            | RuntimeEvent::MemoryStored { timestamp, .. }
            | RuntimeEvent::MemoryRetrieved { timestamp, .. }
            | RuntimeEvent::WorkflowStarted { timestamp, .. }
            | RuntimeEvent::WorkflowCompleted { timestamp, .. }
            | RuntimeEvent::WorkflowFailed { timestamp, .. }
            | RuntimeEvent::PolicyDecision { timestamp, .. }
            | RuntimeEvent::PolicyViolation { timestamp, .. }
            | RuntimeEvent::RuntimeStarted { timestamp }
            | RuntimeEvent::RuntimeStopping { timestamp }
            | RuntimeEvent::Custom { timestamp, .. } => *timestamp,
        }
    }
}

/// Policy decision types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyDecisionType {
    Allow,
    Deny,
    RequireApproval,
    Modify,
}

/// Event with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub event: RuntimeEvent,
    pub source: AgentId,
}

impl Event {
    pub fn new(source: AgentId, event: RuntimeEvent) -> Self {
        Self {
            id: EventId::new(),
            event,
            source,
        }
    }
}
