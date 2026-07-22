use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use anar_event::AgentId;

/// Policy engine for governance and authorization
pub struct PolicyEngine {
    rules: Arc<tokio::sync::RwLock<Vec<PolicyRule>>>,
    cache: Arc<tokio::sync::RwLock<HashMap<String, CachedDecision>>>,
    cache_ttl: std::time::Duration,
}

/// A policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub id: String,
    pub name: String,
    pub condition: RuleCondition,
    pub effect: PolicyEffect,
    pub priority: i32,
    pub created_at: DateTime<Utc>,
}

/// Rule condition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleCondition {
    Always,
    ActionEquals(String),
    AgentEquals(String),
    ResourceEquals(String),
    RiskAtLeast(RiskLevel),
    All(Vec<RuleCondition>),
    Any(Vec<RuleCondition>),
    Not(Box<RuleCondition>),
}

/// Policy effect
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyEffect {
    Allow,
    Deny,
    RequireApproval,
    Modify(String),
    Log,
}

/// Risk level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

/// Policy request
#[derive(Debug, Clone)]
pub struct PolicyRequest {
    pub agent_id: AgentId,
    pub action: String,
    pub resource: Option<String>,
    pub risk: RiskLevel,
    pub context: HashMap<String, String>,
}

/// Policy decision
#[derive(Debug, Clone)]
pub struct PolicyDecision {
    pub effect: PolicyEffect,
    pub rule_id: Option<String>,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
}

/// Cached decision
struct CachedDecision {
    decision: PolicyDecision,
    expires_at: DateTime<Utc>,
}

impl PolicyEngine {
    pub fn new() -> Self {
        Self {
            rules: Arc::new(tokio::sync::RwLock::new(Vec::new())),
            cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            cache_ttl: std::time::Duration::from_secs(60),
        }
    }

    /// Add a policy rule
    pub async fn add_rule(&self, rule: PolicyRule) {
        let mut rules = self.rules.write().await;
        rules.push(rule);
        rules.sort_by(|a, b| b.priority.cmp(&a.priority));
    }

    /// Remove a policy rule
    pub async fn remove_rule(&self, rule_id: &str) {
        let mut rules = self.rules.write().await;
        rules.retain(|r| r.id != rule_id);
    }

    /// Evaluate a policy request
    pub async fn evaluate(&self, request: &PolicyRequest) -> PolicyDecision {
        let cache_key = format!("{:?}:{}:{:?}", request.agent_id, request.action, request.resource);

        // Check cache
        {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.get(&cache_key) {
                if cached.expires_at > Utc::now() {
                    return cached.decision.clone();
                }
            }
        }

        // Evaluate rules
        let rules = self.rules.read().await;
        let mut decision = PolicyDecision {
            effect: PolicyEffect::Allow, // Default
            rule_id: None,
            reason: "Default: allow".to_string(),
            timestamp: Utc::now(),
        };

        for rule in rules.iter() {
            if self.evaluate_condition(&rule.condition, request).await {
                decision = PolicyDecision {
                    effect: rule.effect.clone(),
                    rule_id: Some(rule.id.clone()),
                    reason: format!("Matched rule: {}", rule.name),
                    timestamp: Utc::now(),
                };
                break; // First matching rule wins (sorted by priority)
            }
        }

        // Cache the decision
        {
            let mut cache = self.cache.write().await;
            cache.insert(cache_key, CachedDecision {
                decision: decision.clone(),
                expires_at: Utc::now() + chrono::Duration::from_std(self.cache_ttl).unwrap(),
            });
        }

        decision
    }

    /// Evaluate a condition against a request
    async fn evaluate_condition(&self, condition: &RuleCondition, request: &PolicyRequest) -> bool {
        match condition {
            RuleCondition::Always => true,
            RuleCondition::ActionEquals(action) => request.action == *action,
            RuleCondition::AgentEquals(agent) => request.agent_id.0 == *agent,
            RuleCondition::ResourceEquals(resource) => {
                request.resource.as_ref().map_or(false, |r| r == resource)
            }
            RuleCondition::RiskAtLeast(level) => request.risk >= *level,
            RuleCondition::All(conditions) => {
                for cond in conditions {
                    if !self.evaluate_condition(cond, request).await {
                        return false;
                    }
                }
                true
            }
            RuleCondition::Any(conditions) => {
                for cond in conditions {
                    if self.evaluate_condition(cond, request).await {
                        return true;
                    }
                }
                false
            }
            RuleCondition::Not(cond) => !self.evaluate_condition(cond, request).await,
        }
    }

    /// Clear the decision cache
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Get rule count
    pub async fn rule_count(&self) -> usize {
        let rules = self.rules.read().await;
        rules.len()
    }
}

impl Default for PolicyEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper to create a policy rule
pub fn rule(id: &str, name: &str, condition: RuleCondition, effect: PolicyEffect, priority: i32) -> PolicyRule {
    PolicyRule {
        id: id.to_string(),
        name: name.to_string(),
        condition,
        effect,
        priority,
        created_at: Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_basic_policy() {
        let engine = PolicyEngine::new();

        // Add deny rule for dangerous action
        engine.add_rule(rule(
            "r1",
            "deny-dangerous",
            RuleCondition::ActionEquals("delete_database".to_string()),
            PolicyEffect::Deny,
            100,
        )).await;

        // Test dangerous action
        let req = PolicyRequest {
            agent_id: AgentId::new("test-agent"),
            action: "delete_database".to_string(),
            resource: None,
            risk: RiskLevel::High,
            context: HashMap::new(),
        };

        let decision = engine.evaluate(&req).await;
        assert_eq!(decision.effect, PolicyEffect::Deny);
    }

    #[tokio::test]
    async fn test_compound_condition() {
        let engine = PolicyEngine::new();

        engine.add_rule(rule(
            "r1",
            "require-approval-high-risk",
            RuleCondition::All(vec![
                RuleCondition::RiskAtLeast(RiskLevel::High),
                RuleCondition::Not(Box::new(RuleCondition::ActionEquals("read".to_string()))),
            ]),
            PolicyEffect::RequireApproval,
            50,
        )).await;

        let req = PolicyRequest {
            agent_id: AgentId::new("test-agent"),
            action: "write".to_string(),
            resource: None,
            risk: RiskLevel::High,
            context: HashMap::new(),
        };

        let decision = engine.evaluate(&req).await;
        assert_eq!(decision.effect, PolicyEffect::RequireApproval);
    }

    #[tokio::test]
    async fn test_cache() {
        let engine = PolicyEngine::new();

        let req = PolicyRequest {
            agent_id: AgentId::new("test-agent"),
            action: "test".to_string(),
            resource: None,
            risk: RiskLevel::Low,
            context: HashMap::new(),
        };

        // First evaluation
        let d1 = engine.evaluate(&req).await;
        // Second evaluation (should use cache)
        let d2 = engine.evaluate(&req).await;

        assert_eq!(d1.effect, d2.effect);
    }
}
