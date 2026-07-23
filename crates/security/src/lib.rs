//! Security Runtime
//!
//! Provides sandboxing, capability enforcement, secret management,
//! and threat detection for autonomous agent execution.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use anar_event::AgentId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Capability token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityToken {
    /// Token ID
    pub id: String,
    
    /// Owner agent
    pub owner: AgentId,
    
    /// Granted permissions
    pub permissions: Vec<Permission>,
    
    /// Expiration
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Permission
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    /// Resource
    pub resource: String,
    
    /// Action
    pub action: String,
}

/// Sandbox configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    /// Memory limit in bytes
    pub memory_limit: usize,
    
    /// CPU time limit in milliseconds
    pub cpu_limit_ms: u64,
    
    /// Network access allowed
    pub network_access: bool,
    
    /// Filesystem access
    pub filesystem_access: FilesystemAccess,
    
    /// Allowed hosts
    pub allowed_hosts: Vec<String>,
}

/// Filesystem access level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilesystemAccess {
    /// No access
    None,
    /// Read-only access to specific paths
    ReadOnly(Vec<String>),
    /// Read-write access to specific paths
    ReadWrite(Vec<String>),
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            memory_limit: 256 * 1024 * 1024, // 256 MB
            cpu_limit_ms: 30_000,              // 30 seconds
            network_access: false,
            filesystem_access: FilesystemAccess::None,
            allowed_hosts: vec![],
        }
    }
}

/// Security decision
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityDecision {
    Allow,
    Deny(String),
    Quarantine,
}

/// Security event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityEvent {
    AuthenticationFailure { agent_id: AgentId, reason: String },
    CapabilityViolation { agent_id: AgentId, capability: String },
    SandboxViolation { agent_id: AgentId, violation: String },
    SuspiciousBehavior { agent_id: AgentId, signal: String },
    AgentSuspended { agent_id: AgentId, reason: String },
}

/// Security kernel trait
#[async_trait]
pub trait SecurityKernel: Send + Sync {
    /// Check if an agent has a capability
    async fn check_capability(
        &self,
        agent_id: &AgentId,
        permission: &Permission,
    ) -> SecurityDecision;
    
    /// Create a sandbox for execution
    async fn create_sandbox(
        &self,
        agent_id: &AgentId,
        config: SandboxConfig,
    ) -> Result<SandboxHandle, SecurityError>;
    
    /// Record a security event
    async fn record_event(&self, event: SecurityEvent);
    
    /// Suspend an agent
    async fn suspend_agent(&self, agent_id: &AgentId, reason: &str) -> Result<(), SecurityError>;
}

/// Sandbox handle
pub struct SandboxHandle {
    pub id: String,
    pub agent_id: AgentId,
}

/// Security errors
#[derive(Debug, thiserror::Error)]
pub enum SecurityError {
    #[error("Access denied: {0}")]
    AccessDenied(String),
    
    #[error("Sandbox error: {0}")]
    SandboxError(String),
    
    #[error("Agent suspended: {0}")]
    AgentSuspended(String),
}

/// In-memory implementation of [`SecurityKernel`]: a capability store, a
/// suspension set, and an event log.
#[derive(Clone)]
pub struct InMemorySecurity {
    capabilities: Arc<RwLock<HashMap<AgentId, Vec<Permission>>>>,
    suspended: Arc<RwLock<HashMap<AgentId, String>>>,
    events: Arc<RwLock<Vec<SecurityEvent>>>,
}

impl InMemorySecurity {
    pub fn new() -> Self {
        Self {
            capabilities: Arc::new(RwLock::new(HashMap::new())),
            suspended: Arc::new(RwLock::new(HashMap::new())),
            events: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn suspended_agents(&self) -> Vec<AgentId> {
        self.suspended.read().await.keys().cloned().collect()
    }
}

#[async_trait]
impl SecurityKernel for InMemorySecurity {
    async fn check_capability(
        &self,
        agent_id: &AgentId,
        permission: &Permission,
    ) -> SecurityDecision {
        let caps = self.capabilities.read().await;
        match caps.get(agent_id) {
            Some(c)
                if c.iter().any(|p| {
                    p.resource == permission.resource && p.action == permission.action
                }) =>
            {
                SecurityDecision::Allow
            }
            _ => SecurityDecision::Deny(format!(
                "agent {} lacks {}/{}",
                agent_id.0, permission.resource, permission.action
            )),
        }
    }

    async fn create_sandbox(
        &self,
        agent_id: &AgentId,
        _config: SandboxConfig,
    ) -> Result<SandboxHandle, SecurityError> {
        let now = chrono::Utc::now();
        let id = format!("sbx-{}-{}", now.timestamp(), now.timestamp_subsec_nanos());
        Ok(SandboxHandle {
            id,
            agent_id: agent_id.clone(),
        })
    }

    async fn record_event(&self, event: SecurityEvent) {
        self.events.write().await.push(event);
    }

    async fn suspend_agent(&self, agent_id: &AgentId, reason: &str) -> Result<(), SecurityError> {
        self.suspended
            .write()
            .await
            .insert(agent_id.clone(), reason.to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_capability_check() {
        let sec = InMemorySecurity::new();
        sec.capabilities.write().await.insert(
            AgentId::new("a1"),
            vec![Permission {
                resource: "fs".into(),
                action: "read".into(),
            }],
        );

        let allowed = sec
            .check_capability(
                &AgentId::new("a1"),
                &Permission {
                    resource: "fs".into(),
                    action: "read".into(),
                },
            )
            .await;
        assert_eq!(allowed, SecurityDecision::Allow);

        let denied = sec
            .check_capability(
                &AgentId::new("a1"),
                &Permission {
                    resource: "fs".into(),
                    action: "write".into(),
                },
            )
            .await;
        assert!(matches!(denied, SecurityDecision::Deny(_)));
    }

    #[tokio::test]
    async fn test_suspend() {
        let sec = InMemorySecurity::new();
        sec.suspend_agent(&AgentId::new("a1"), "misbehaving")
            .await
            .unwrap();
        assert_eq!(sec.suspended_agents().await, vec![AgentId::new("a1")]);
    }
}
