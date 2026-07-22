use anar_event::{AgentId, Goal};
use anar_identity::Identity;

/// Agent context provided during execution
///
/// Contains references to runtime services the agent can use.
#[derive(Clone)]
pub struct AgentContext {
    /// Agent's identity
    pub identity: Identity,
    
    /// Event sender for publishing events
    pub event_sender: tokio::sync::mpsc::Sender<anar_event::Event>,
    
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
    pub fn new(
        identity: Identity,
        event_sender: tokio::sync::mpsc::Sender<anar_event::Event>,
    ) -> Self {
        Self {
            identity,
            event_sender,
            memory_handle: None,
            tool_handle: None,
            policy_context: PolicyContext::default(),
        }
    }
    
    /// Get the agent ID
    pub fn agent_id(&self) -> &AgentId {
        &self.identity.agent_id
    }
    
    /// Publish an event
    pub async fn publish_event(&self, event: anar_event::RuntimeEvent) -> Result<(), String> {
        let event = anar_event::Event::new(self.identity.agent_id.clone(), event);
        self.event_sender
            .send(event)
            .await
            .map_err(|e| e.to_string())
    }
}
