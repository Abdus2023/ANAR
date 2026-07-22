//! Agent Identity System
//!
//! Provides persistent identity for agents across executions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use anar_event::AgentId;

/// Agent identity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    /// Unique agent identifier
    pub agent_id: AgentId,
    
    /// Human-readable name
    pub name: String,
    
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    
    /// Owner/creator
    pub owner: Option<String>,
    
    /// Capabilities granted to this agent
    pub capabilities: Vec<String>,
    
    /// Trust score (0.0 to 1.0)
    pub trust_score: f64,
    
    /// Identity status
    pub status: IdentityStatus,
}

impl Identity {
    /// Create a new identity
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            agent_id: AgentId::new(uuid::Uuid::new_v4().to_string()),
            name: name.into(),
            created_at: Utc::now(),
            owner: None,
            capabilities: vec![],
            trust_score: 0.5,
            status: IdentityStatus::Active,
        }
    }
    
    /// Set the owner
    pub fn with_owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }
    
    /// Add a capability
    pub fn with_capability(mut self, capability: impl Into<String>) -> Self {
        self.capabilities.push(capability.into());
        self
    }
    
    /// Check if the agent has a capability
    pub fn has_capability(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c == capability)
    }
    
    /// Update trust score
    pub fn update_trust(&mut self, delta: f64) {
        self.trust_score = (self.trust_score + delta).clamp(0.0, 1.0);
    }
}

/// Identity status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentityStatus {
    /// Identity is active and usable
    Active,
    
    /// Identity is suspended
    Suspended,
    
    /// Identity has been revoked
    Revoked,
    
    /// Identity has been archived
    Archived,
}

/// Identity errors
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("Identity not found: {0}")]
    NotFound(String),
    
    #[error("Identity is suspended: {0}")]
    Suspended(String),
    
    #[error("Identity is revoked: {0}")]
    Revoked(String),
    
    #[error("Capability not granted: {capability}")]
    CapabilityNotGranted { capability: String },
}
