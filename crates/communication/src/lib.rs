//! Communication Fabric
//!
//! Agent-to-agent messaging, mailboxes, routing, and protocol support.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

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

/// In-memory implementation of [`CommunicationKernel`]: each agent gets a
/// [`Mailbox`], plus a capability directory used for discovery and
/// capability-scoped routing.
#[derive(Clone)]
pub struct InMemoryCommunication {
    mailboxes: Arc<RwLock<HashMap<AgentId, Mailbox>>>,
    capabilities: Arc<RwLock<HashMap<AgentId, Vec<String>>>>,
}

impl InMemoryCommunication {
    pub fn new() -> Self {
        Self {
            mailboxes: Arc::new(RwLock::new(HashMap::new())),
            capabilities: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register an agent and its capabilities (used for discovery/routing).
    pub async fn register(&self, agent_id: AgentId, capabilities: Vec<String>) {
        self.capabilities
            .write()
            .await
            .insert(agent_id.clone(), capabilities);
        self.mailboxes
            .write()
            .await
            .entry(agent_id)
            .or_insert_with(|| Mailbox::new(agent_id, 1024));
    }
}

#[async_trait]
impl CommunicationKernel for InMemoryCommunication {
    async fn send(&self, message: AgentMessage) -> Result<(), CommunicationError> {
        match &message.receiver {
            MessageDestination::Agent(agent_id) => {
                let mut boxes = self.mailboxes.write().await;
                let mb = boxes
                    .entry(agent_id.clone())
                    .or_insert_with(|| Mailbox::new(agent_id.clone(), 1024));
                mb.send(message).await
            }
            MessageDestination::Broadcast => {
                let boxes = self.mailboxes.read().await;
                for mb in boxes.values() {
                    let _ = mb.send(message.clone()).await;
                }
                Ok(())
            }
            MessageDestination::Capability(cap) => {
                let targets: Vec<AgentId> = {
                    let caps = self.capabilities.read().await;
                    caps.iter()
                        .filter(|(_, c)| c.iter().any(|x| x == cap))
                        .map(|(a, _)| a.clone())
                        .collect()
                };
                let mut boxes = self.mailboxes.write().await;
                for t in targets {
                    let mb = boxes
                        .entry(t.clone())
                        .or_insert_with(|| Mailbox::new(t.clone(), 1024));
                    let _ = mb.send(message.clone()).await;
                }
                Ok(())
            }
            MessageDestination::Topic(_) => Err(CommunicationError::DeliveryFailed(
                "topic routing not implemented".into(),
            )),
        }
    }

    async fn receive(&self, agent_id: &AgentId) -> Option<AgentMessage> {
        let boxes = self.mailboxes.read().await;
        match boxes.get(agent_id) {
            Some(mb) => mb.receive().await,
            None => None,
        }
    }

    async fn discover(&self, capability: &str) -> Vec<AgentId> {
        let caps = self.capabilities.read().await;
        caps.iter()
            .filter(|(_, c)| c.iter().any(|x| x.as_str() == capability))
            .map(|(a, _)| a.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_point_to_point_delivery() {
        let comm = InMemoryCommunication::new();
        let alice = AgentId::new("alice");
        let bob = AgentId::new("bob");
        comm.register(alice.clone(), vec![]).await;
        comm.register(bob.clone(), vec![]).await;

        let msg = AgentMessage {
            id: "m1".into(),
            sender: alice.clone(),
            receiver: MessageDestination::Agent(bob.clone()),
            intent: MessageIntent::Inform,
            payload: serde_json::json!({ "hi": true }),
            priority: MessagePriority::Normal,
            timestamp: chrono::Utc::now(),
            correlation_id: None,
            ttl: None,
        };
        comm.send(msg).await.unwrap();
        let received = comm.receive(&bob).await.unwrap();
        assert_eq!(received.sender, alice);
    }

    #[tokio::test]
    async fn test_capability_discovery() {
        let comm = InMemoryCommunication::new();
        let bob = AgentId::new("bob");
        comm.register(bob.clone(), vec!["search".into()]).await;
        let found = comm.discover("search").await;
        assert_eq!(found, vec![bob]);
    }
}
