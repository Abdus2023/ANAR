use anar_event::{AgentId, Goal, EventBus};
use anar_identity::Identity;

/// Agent context provided during execution
///
/// Contains references to runtime services the agent can use.
#[derive(Clone)]
pub struct AgentContext {
    /// Agent's identity
    pub identity: Identity,
    
    /// Event bus for publishing runtime events
    pub event_bus: EventBus,
    
    /// Memory handle (placeholder for full memory system)
    pub memory_handle: Option<MemoryHandle>,
    
    /// Tool registry handle (placeholder)
    pub tool_handle: Option<ToolHandle>,
    
    /// Policy context
    pub policy_context: PolicyContext,
}

/// Placeholder for memory handle
#[derive(Clone)]
pub struct MemoryHandle {
    pub agent_id: AgentId,
}

/// Placeholder for tool handle
#[derive(Clone)]
pub struct ToolHandle {
    pub agent_id: AgentId,
}

/// Policy context for authorization decisions
#[derive(Clone, Debug, Default)]
pub struct PolicyContext {
    pub capabilities: Vec<String>,
    pub restrictions: Vec<String>,
}

impl AgentContext {
    /// Create a new agent context
    pub fn new(identity: Identity, event_bus: EventBus) -> Self {
        Self {
            identity,
            event_bus,
            memory_handle: None,
            tool_handle: None,
            policy_context: PolicyContext::default(),
        }
    }
    
    /// Get the agent ID
    pub fn agent_id(&self) -> &AgentId {
        &self.identity.agent_id
    }
    
    /// Publish an event to the runtime event bus
    pub async fn publish_event(&self, event: anar_event::RuntimeEvent) -> Result<(), String> {
        self.event_bus
            .publish_runtime_event(self.identity.agent_id.clone(), event)
            .await
            .map_err(|e| e.to_string())
    }
}
