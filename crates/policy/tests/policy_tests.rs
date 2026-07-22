//! Policy engine tests

use anar_policy::*;
use anar_event::AgentId;
use std::collections::HashMap;

#[tokio::test]
async fn test_default_allow() {
    let engine = PolicyEngine::new();
    
    let request = PolicyRequest {
        agent_id: AgentId::new("agent-1"),
        action: "read_file".to_string(),
        resource: Some("data.txt".to_string()),
        risk: RiskLevel::Low,
        context: HashMap::new(),
    };
    
    let decision = engine.evaluate(&request).await;
    assert_eq!(decision.effect, PolicyEffect::Allow);
}

#[tokio::test]
async fn test_deny_rule() {
    let engine = PolicyEngine::new();
    
    engine.add_rule(rule(
        "r1",
        "no-delete",
        RuleCondition::ActionEquals("delete".to_string()),
        PolicyEffect::Deny,
        100,
    )).await;
    
    let request = PolicyRequest {
        agent_id: AgentId::new("agent-1"),
        action: "delete".to_string(),
        resource: None,
        risk: RiskLevel::High,
        context: HashMap::new(),
    };
    
    let decision = engine.evaluate(&request).await;
    assert_eq!(decision.effect, PolicyEffect::Deny);
}

#[tokio::test]
async fn test_compound_rules() {
    let engine = PolicyEngine::new();
    
    engine.add_rule(rule(
        "r1",
        "high-risk-approval",
        RuleCondition::RiskAtLeast(RiskLevel::High),
        PolicyEffect::RequireApproval,
        50,
    )).await;
    
    let request = PolicyRequest {
        agent_id: AgentId::new("agent-1"),
        action: "modify_config".to_string(),
        resource: None,
        risk: RiskLevel::Critical,
        context: HashMap::new(),
    };
    
    let decision = engine.evaluate(&request).await;
    assert_eq!(decision.effect, PolicyEffect::RequireApproval);
}

#[tokio::test]
async fn test_rule_priority() {
    let engine = PolicyEngine::new();
    
    // Lower priority rule
    engine.add_rule(rule(
        "r1",
        "allow-all",
        RuleCondition::Always,
        PolicyEffect::Allow,
        10,
    )).await;
    
    // Higher priority rule
    engine.add_rule(rule(
        "r2",
        "deny-dangerous",
        RuleCondition::ActionEquals("dangerous_op".to_string()),
        PolicyEffect::Deny,
        100,
    )).await;
    
    let request = PolicyRequest {
        agent_id: AgentId::new("agent-1"),
        action: "dangerous_op".to_string(),
        resource: None,
        risk: RiskLevel::Low,
        context: HashMap::new(),
    };
    
    let decision = engine.evaluate(&request).await;
    assert_eq!(decision.effect, PolicyEffect::Deny); // Higher priority rule wins
}

#[tokio::test]
async fn test_remove_rule() {
    let engine = PolicyEngine::new();
    
    engine.add_rule(rule(
        "r1",
        "test-rule",
        RuleCondition::Always,
        PolicyEffect::Deny,
        100,
    )).await;
    
    assert_eq!(engine.rule_count().await, 1);
    
    engine.remove_rule("r1").await;
    assert_eq!(engine.rule_count().await, 0);
}
