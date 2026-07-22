//! Communication Fabric
//!
//! Agent-to-agent messaging, mailboxes, routing, and protocol support.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;

/// Agent message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMessage {
    /// Message ID
    pub id: String,
    
    /// Sender
    pub sender: AgentId,
    
    /// Receiver
    pub receiver: MessageDestination,
    
    /// Intent
    pub intent: MessageIntent,
    
    /// Payload
    pub payload: serde_json::Value,
    
    /// Priority
    pub priority: MessagePriority,
    
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    
    /// Correlation ID (for request/reply)
    pub correlation_id: Option<String>,
    
    /// TTL
    pub ttl: Option<std::time::Duration>,
}

/// Message destination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageDestination {
    /// Specific agent
    Agent(AgentId),
    /// All agents (broadcast)
    Broadcast,
    /// Agents with specific capability
    Capability(String),
    /// Topic-based
    Topic(String),
}

/// Message intent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageIntent {
    /// Informational
    Inform,
    /// Request action
    Request,
    /// Delegate task
    Delegate,
    /// Negotiate
    Negotiate,
    /// Approval request
    Approve,
    /// Rejection
    Reject,
    /// Synchronization
    Sync,
    /// Response to request
    Reply,
}

/// Message priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessagePriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Agent mailbox
pub struct Mailbox {
    agent_id: AgentId,
    messages: tokio::sync::Mutex<Vec<AgentMessage>>,
    capacity: usize,
}

impl Mailbox {
    pub fn new(agent_id: AgentId, capacity: usize) -> Self {
        Self {
            agent_id,
            messages: tokio::sync::Mutex::new(Vec::new()),
            capacity,
        }
    }
    
    /// Send a message to this mailbox
    pub async fn send(&self, message: AgentMessage) -> Result<(), CommunicationError> {
        let mut messages = self.messages.lock().await;
        
        if messages.len() >= self.capacity {
            return Err(CommunicationError::MailboxFull(self.agent_id.0.clone()));
        }
        
        messages.push(message);
        Ok(())
    }
    
    /// Receive the next message
    pub async fn receive(&self) -> Option<AgentMessage> {
        let mut messages = self.messages.lock().await;
        if messages.is_empty() {
            None
        } else {
            Some(messages.remove(0))
        }
    }
    
    /// Peek at messages without removing
    pub async fn peek(&self, count: usize) -> Vec<AgentMessage> {
        let messages = self.messages.lock().await;
        messages.iter().take(count).cloned().collect()
    }
    
    /// Get message count
    pub async fn len(&self) -> usize {
        self.messages.lock().await.len()
    }
}

/// Communication kernel trait
#[async_trait]
pub trait CommunicationKernel: Send + Sync {
    /// Send a message
    async fn send(&self, message: AgentMessage) -> Result<(), CommunicationError>;
    
    /// Receive a message for an agent
    async fn receive(&self, agent_id: &AgentId) -> Option<AgentMessage>;
    
    /// Discover agents by capability
    async fn discover(&self, capability: &str) -> Vec<AgentId>;
}

/// Communication errors
#[derive(Debug, thiserror::Error)]
pub enum CommunicationError {
    #[error("Agent not found: {0}")]
    AgentNotFound(String),
    
    #[error("Mailbox full: {0}")]
    MailboxFull(String),
    
    #[error("Message expired")]
    MessageExpired,
    
    #[error("Delivery failed: {0}")]
    DeliveryFailed(String),
}
