use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::{Agent, AgentError, AgentState};
use anar_event::AgentId;

/// Agent handle for managing a running agent
#[derive(Clone)]
pub struct AgentHandle {
    pub id: AgentId,
    pub state: Arc<RwLock<AgentState>>,
    pub agent: Arc<RwLock<Box<dyn Agent>>>,
}

impl AgentHandle {
    /// Create a new agent handle
    pub fn new(agent: Box<dyn Agent>) -> Self {
        let id = agent.id();
        let state = Arc::new(RwLock::new(AgentState::Created));
        let agent = Arc::new(RwLock::new(agent));
        
        Self { id, state, agent }
    }
    
    /// Get the agent ID
    pub fn id(&self) -> &AgentId {
        &self.id
    }
    
    /// Get the current state
    pub async fn state(&self) -> AgentState {
        *self.state.read().await
    }
    
    /// Set the state
    pub async fn set_state(&self, state: AgentState) {
        *self.state.write().await = state;
    }
}

/// Registry for managing agents
#[derive(Clone)]
pub struct AgentRegistry {
    agents: Arc<DashMap<AgentId, AgentHandle>>,
}

impl AgentRegistry {
    /// Create a new agent registry
    pub fn new() -> Self {
        Self {
            agents: Arc::new(DashMap::new()),
        }
    }
    
    /// Get a clone of this registry handle (cheap Arc clone)
    pub fn clone_handle(&self) -> Self {
        self.clone()
    }
    
    /// Register an agent
    pub fn register(&self, agent: Box<dyn Agent>) -> AgentId {
        let handle = AgentHandle::new(agent);
        let id = handle.id.clone();
        self.agents.insert(id.clone(), handle);
        id
    }
    
    /// Get an agent handle
    pub fn get(&self, id: &AgentId) -> Option<AgentHandle> {
        self.agents.get(id).map(|r| {
            // Clone the handle
            AgentHandle {
                id: r.id.clone(),
                state: r.state.clone(),
                agent: r.agent.clone(),
            }
        })
    }
    
    /// Remove an agent
    pub fn remove(&self, id: &AgentId) -> Option<AgentHandle> {
        self.agents.remove(id).map(|(_, handle)| handle)
    }
    
    /// Get all agent IDs
    pub fn agent_ids(&self) -> Vec<AgentId> {
        self.agents.iter().map(|r| r.key().clone()).collect()
    }
    
    /// Get the number of registered agents
    pub fn count(&self) -> usize {
        self.agents.len()
    }
    
    /// Get agents by state
    pub async fn agents_by_state(&self, state: AgentState) -> Vec<AgentId> {
        let mut result = vec![];
        
        for entry in self.agents.iter() {
            if entry.value().state().await == state {
                result.push(entry.key().clone());
            }
        }
        
        result
    }
}

impl Default for AgentRegistry {
    fn default() -> Self {
        Self::new()
    }
}
