use serde::{Deserialize, Serialize};

/// Agent lifecycle states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    /// Agent has been created but not initialized
    Created,
    
    /// Agent is initialized and ready to run
    Initialized,
    
    /// Agent is actively running
    Running,
    
    /// Agent is planning
    Planning,
    
    /// Agent is executing an action
    Executing,
    
    /// Agent is waiting for an event or resource
    Waiting,
    
    /// Agent is recovering from a failure
    Recovering,
    
    /// Agent has completed its goal
    Completed,
    
    /// Agent is paused
    Paused,
    
    /// Agent has been archived
    Archived,
}

impl AgentState {
    /// Check if a state transition is valid
    pub fn can_transition_to(&self, next: AgentState) -> bool {
        use AgentState::*;
        
        matches!(
            (self, next),
            (Created, Initialized)
            | (Initialized, Running)
            | (Initialized, Completed)
            | (Running, Planning)
            | (Running, Executing)
            | (Running, Waiting)
            | (Running, Paused)
            | (Running, Completed)
            | (Running, Recovering)
            | (Planning, Executing)
            | (Planning, Waiting)
            | (Executing, Planning)
            | (Executing, Waiting)
            | (Executing, Completed)
            | (Executing, Recovering)
            | (Waiting, Running)
            | (Waiting, Planning)
            | (Waiting, Completed)
            | (Recovering, Running)
            | (Recovering, Completed)
            | (Paused, Running)
            | (Paused, Completed)
            | (Completed, Archived)
        )
    }
    
    /// Check if the agent is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(self, AgentState::Completed | AgentState::Archived)
    }
    
    /// Check if the agent can execute
    pub fn can_execute(&self) -> bool {
        matches!(self, AgentState::Running | AgentState::Planning | AgentState::Executing)
    }
}

/// Lifecycle manager for agents
pub struct LifecycleManager {
    state: AgentState,
}

impl LifecycleManager {
    /// Create a new lifecycle manager
    pub fn new() -> Self {
        Self {
            state: AgentState::Created,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> AgentState {
        self.state
    }
    
    /// Transition to a new state
    pub fn transition(&mut self, next: AgentState) -> Result<AgentState, LifecycleError> {
        if self.state.can_transition_to(next) {
            let prev = self.state;
            self.state = next;
            Ok(prev)
        } else {
            Err(LifecycleError::InvalidTransition {
                from: self.state,
                to: next,
            })
        }
    }
    
    /// Force a state transition (for recovery)
    pub fn force_transition(&mut self, state: AgentState) {
        self.state = state;
    }
}

impl Default for LifecycleManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Lifecycle errors
#[derive(Debug, thiserror::Error)]
pub enum LifecycleError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: AgentState,
        to: AgentState,
    },
}
