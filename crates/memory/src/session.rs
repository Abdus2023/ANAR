use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

use anar_event::AgentId;

/// Session memory - conversation-scoped temporary memory
pub struct SessionMemory {
    pub(crate) sessions: Arc<RwLock<std::collections::HashMap<String, Session>>>,
    max_sessions: usize,
}

/// A conversation session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub agent_id: AgentId,
    pub messages: VecDeque<Message>,
    pub context: SessionContext,
    pub created_at: DateTime<Utc>,
    pub last_active: DateTime<Utc>,
    pub max_messages: usize,
}

/// A message in a session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: std::collections::HashMap<String, String>,
}

/// Message role
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Tool,
}

/// Session context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub topic: Option<String>,
    pub goals: Vec<String>,
    pub preferences: std::collections::HashMap<String, String>,
    pub custom: std::collections::HashMap<String, String>,
}

impl Session {
    pub fn new(id: String, agent_id: AgentId, max_messages: usize) -> Self {
        Self {
            id,
            agent_id,
            messages: VecDeque::new(),
            context: SessionContext {
                topic: None,
                goals: Vec::new(),
                preferences: std::collections::HashMap::new(),
                custom: std::collections::HashMap::new(),
            },
            created_at: Utc::now(),
            last_active: Utc::now(),
            max_messages,
        }
    }

    /// Add a message to the session
    pub fn add_message(&mut self, role: MessageRole, content: String) -> Message {
        let msg = Message {
            id: uuid::Uuid::new_v4().to_string(),
            role,
            content,
            timestamp: Utc::now(),
            metadata: std::collections::HashMap::new(),
        };

        self.messages.push_back(msg.clone());
        self.last_active = Utc::now();

        // Enforce max messages (FIFO)
        while self.messages.len() > self.max_messages {
            self.messages.pop_front();
        }

        msg
    }

    /// Get recent messages
    pub fn recent_messages(&self, count: usize) -> Vec<Message> {
        self.messages.iter().rev().take(count).cloned().collect()
    }

    /// Get conversation summary
    pub fn summary(&self) -> String {
        format!(
            "Session {} ({} messages, topic: {:?})",
            self.id,
            self.messages.len(),
            self.context.topic
        )
    }
}

impl SessionMemory {
    pub fn new(max_sessions: usize) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(std::collections::HashMap::new())),
            max_sessions,
        }
    }

    /// Create a new session
    pub async fn create_session(&self, agent_id: AgentId) -> String {
        let session_id = uuid::Uuid::new_v4().to_string();
        let session = Session::new(session_id.clone(), agent_id, 100);

        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.clone(), session);

        // Enforce max sessions (remove oldest)
        if sessions.len() > self.max_sessions {
            if let Some(oldest_id) = sessions.iter()
                .min_by_key(|(_, s)| s.last_active)
                .map(|(id, _)| id.clone())
            {
                sessions.remove(&oldest_id);
            }
        }

        session_id
    }

    /// Get a session
    pub async fn get_session(&self, session_id: &str) -> Option<Session> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).cloned()
    }

    /// Add message to session
    pub async fn add_message(&self, session_id: &str, role: MessageRole, content: String) -> Result<Message, SessionError> {
        let mut sessions = self.sessions.write().await;
        let session = sessions.get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound(session_id.to_string()))?;

        Ok(session.add_message(role, content))
    }

    /// Get recent messages from session
    pub async fn recent_messages(&self, session_id: &str, count: usize) -> Result<Vec<Message>, SessionError> {
        let sessions = self.sessions.read().await;
        let session = sessions.get(session_id)
            .ok_or_else(|| SessionError::NotFound(session_id.to_string()))?;

        Ok(session.recent_messages(count))
    }

    /// Delete a session
    pub async fn delete_session(&self, session_id: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.write().await;
        sessions.remove(session_id)
            .ok_or_else(|| SessionError::NotFound(session_id.to_string()))?;
        Ok(())
    }

    /// List all sessions for an agent
    pub async fn list_sessions(&self, agent_id: &AgentId) -> Vec<Session> {
        let sessions = self.sessions.read().await;
        sessions.values()
            .filter(|s| &s.agent_id == agent_id)
            .cloned()
            .collect()
    }
}

impl Default for SessionMemory {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("Session not found: {0}")]
    NotFound(String),
    #[error("Session is full")]
    Full,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_lifecycle() {
        let mem = SessionMemory::new(10);
        let agent_id = AgentId::new("test-agent");

        // Create session
        let session_id = mem.create_session(agent_id.clone()).await;

        // Add messages
        mem.add_message(&session_id, MessageRole::User, "Hello".to_string()).await.unwrap();
        mem.add_message(&session_id, MessageRole::Assistant, "Hi there!".to_string()).await.unwrap();

        // Get messages
        let messages = mem.recent_messages(&session_id, 10).await.unwrap();
        assert_eq!(messages.len(), 2);

        // Delete session
        mem.delete_session(&session_id).await.unwrap();
        assert!(mem.get_session(&session_id).await.is_none());
    }

    #[tokio::test]
    async fn test_message_limit() {
        let mem = SessionMemory::new(10);
        let agent_id = AgentId::new("test-agent");
        let session_id = mem.create_session(agent_id).await;

        // Add more messages than limit
        for i in 0..150 {
            mem.add_message(&session_id, MessageRole::User, format!("Message {}", i)).await.unwrap();
        }

        // Should only have max_messages
        let session = mem.get_session(&session_id).await.unwrap();
        assert_eq!(session.messages.len(), 100); // Default max_messages in Session::new
    }
}
