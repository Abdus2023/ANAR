use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ScheduledAgent;
use anar_event::AgentId;

/// Scheduling policy trait
///
/// Determines how agents are prioritized and scheduled.
#[async_trait]
pub trait SchedulingPolicy: Send + Sync {
    /// Evaluate if an agent should be scheduled
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool;
    
    /// Compute the scheduling priority
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32;
    
    /// Check if an agent has exceeded its budget
    async fn check_budget(&self, agent: &ScheduledAgent) -> bool;
    
    /// Policy name for identification
    fn name(&self) -> &str;
}

/// Default scheduling policy
pub struct DefaultPolicy;

#[async_trait]
impl SchedulingPolicy for DefaultPolicy {
    async fn should_schedule(&self, _agent: &ScheduledAgent) -> bool {
        true
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        agent.score as i32
    }
    
    async fn check_budget(&self, _agent: &ScheduledAgent) -> bool {
        true
    }

    fn name(&self) -> &str {
        "default"
    }
}

/// Priority-based scheduling policy
pub struct PriorityPolicy;

#[async_trait]
impl SchedulingPolicy for PriorityPolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        matches!(
            agent.priority,
            anar_event::Priority::Normal | anar_event::Priority::High | anar_event::Priority::Critical
        )
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        match agent.priority {
            anar_event::Priority::Critical => 10000,
            anar_event::Priority::High => 1000,
            anar_event::Priority::Normal => 100,
            anar_event::Priority::Low => 10,
        }
    }
    
    async fn check_budget(&self, _agent: &ScheduledAgent) -> bool {
        true
    }

    fn name(&self) -> &str {
        "priority"
    }
}

/// Fair scheduling policy (prevents starvation through aging)
pub struct FairPolicy {
    max_wait_time: std::time::Duration,
}

impl FairPolicy {
    pub fn new(max_wait_time: std::time::Duration) -> Self {
        Self { max_wait_time }
    }
}

#[async_trait]
impl SchedulingPolicy for FairPolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        if agent.wait_time > self.max_wait_time {
            return true;
        }
        true
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        let base_priority = match agent.priority {
            anar_event::Priority::Critical => 1000,
            anar_event::Priority::High => 500,
            anar_event::Priority::Normal => 100,
            anar_event::Priority::Low => 10,
        };
        
        let aging_bonus = (agent.wait_time.as_secs() * 10) as i32;
        base_priority + aging_bonus
    }
    
    async fn check_budget(&self, _agent: &ScheduledAgent) -> bool {
        true
    }

    fn name(&self) -> &str {
        "fair"
    }
}

/// Cost-aware scheduling policy
pub struct CostAwarePolicy {
    max_cost_per_agent: f64,
}

impl CostAwarePolicy {
    pub fn new(max_cost: f64) -> Self {
        Self {
            max_cost_per_agent: max_cost,
        }
    }
}

#[async_trait]
impl SchedulingPolicy for CostAwarePolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        agent.resource_budget.monetary_budget <= self.max_cost_per_agent
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        let base = match agent.priority {
            anar_event::Priority::Critical => 1000,
            anar_event::Priority::High => 500,
            anar_event::Priority::Normal => 100,
            anar_event::Priority::Low => 10,
        };
        
        // Penalize agents using more budget
        let cost_penalty = (agent.resource_budget.monetary_budget * 10.0) as i32;
        base.saturating_sub(cost_penalty)
    }
    
    async fn check_budget(&self, agent: &ScheduledAgent) -> bool {
        agent.resource_budget.monetary_budget < self.max_cost_per_agent
    }

    fn name(&self) -> &str {
        "cost-aware"
    }
}

/// Token-aware scheduling policy (for LLM-heavy workloads)
pub struct TokenAwarePolicy {
    max_tokens_per_agent: u64,
}

impl TokenAwarePolicy {
    pub fn new(max_tokens: u64) -> Self {
        Self { max_tokens_per_agent: max_tokens }
    }
}

#[async_trait]
impl SchedulingPolicy for TokenAwarePolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        agent.resource_budget.tokens < self.max_tokens_per_agent
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        let base = match agent.priority {
            anar_event::Priority::Critical => 1000,
            anar_event::Priority::High => 500,
            anar_event::Priority::Normal => 100,
            anar_event::Priority::Low => 10,
        };
        
        // Prioritize agents with remaining token budget
        let token_ratio = agent.resource_budget.tokens as f64 / self.max_tokens_per_agent as f64;
        let token_bonus = ((1.0 - token_ratio) * 100.0) as i32;
        
        base + token_bonus
    }
    
    async fn check_budget(&self, agent: &ScheduledAgent) -> bool {
        agent.resource_budget.tokens < self.max_tokens_per_agent
    }

    fn name(&self) -> &str {
        "token-aware"
    }
}

/// Deadline-aware scheduling policy (EDF - Earliest Deadline First)
pub struct DeadlinePolicy;

#[async_trait]
impl SchedulingPolicy for DeadlinePolicy {
    async fn should_schedule(&self, _agent: &ScheduledAgent) -> bool {
        true
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        if let Some(deadline) = agent.deadline {
            let now = Utc::now();
            if deadline > now {
                let remaining_secs = (deadline - now).num_seconds();
                // Closer deadline = higher priority
                (10000.0 / remaining_secs.max(1) as f64) as i32
            } else {
                // Overdue = maximum priority
                100000
            }
        } else {
            // No deadline = lowest priority
            10
        }
    }
    
    async fn check_budget(&self, _agent: &ScheduledAgent) -> bool {
        true
    }

    fn name(&self) -> &str {
        "deadline"
    }
}

/// Composite policy that combines multiple policies
pub struct CompositePolicy {
    policies: Vec<Box<dyn SchedulingPolicy>>,
}

impl CompositePolicy {
    pub fn new() -> Self {
        Self {
            policies: Vec::new(),
        }
    }
    
    pub fn add_policy(mut self, policy: Box<dyn SchedulingPolicy>) -> Self {
        self.policies.push(policy);
        self
    }
}

impl Default for CompositePolicy {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SchedulingPolicy for CompositePolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        for policy in &self.policies {
            if !policy.should_schedule(agent).await {
                return false;
            }
        }
        true
    }
    
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        let mut total = 0i32;
        for policy in &self.policies {
            total += policy.compute_priority(agent).await;
        }
        total / self.policies.len().max(1) as i32
    }
    
    async fn check_budget(&self, agent: &ScheduledAgent) -> bool {
        for policy in &self.policies {
            if !policy.check_budget(agent).await {
                return false;
            }
        }
        true
    }

    fn name(&self) -> &str {
        "composite"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anar_event::{AgentId, Priority};
    use crate::ResourceBudget;

    fn make_agent(priority: Priority) -> ScheduledAgent {
        ScheduledAgent::new(AgentId::new("test"), priority)
    }

    #[tokio::test]
    async fn test_priority_policy() {
        let policy = PriorityPolicy;
        
        let critical = make_agent(Priority::Critical);
        let normal = make_agent(Priority::Normal);
        
        let p1 = policy.compute_priority(&critical).await;
        let p2 = policy.compute_priority(&normal).await;
        
        assert!(p1 > p2);
    }

    #[tokio::test]
    async fn test_cost_aware_policy() {
        let policy = CostAwarePolicy::new(100.0);
        
        let mut cheap = make_agent(Priority::Normal);
        cheap.resource_budget.monetary_budget = 10.0;
        
        let mut expensive = make_agent(Priority::Normal);
        expensive.resource_budget.monetary_budget = 200.0;
        
        assert!(policy.should_schedule(&cheap).await);
        assert!(!policy.should_schedule(&expensive).await);
    }

    #[tokio::test]
    async fn test_deadline_policy() {
        let policy = DeadlinePolicy;
        
        let mut urgent = make_agent(Priority::Normal);
        urgent.deadline = Some(Utc::now() + chrono::Duration::seconds(10));
        
        let mut relaxed = make_agent(Priority::Normal);
        relaxed.deadline = Some(Utc::now() + chrono::Duration::hours(1));
        
        let p1 = policy.compute_priority(&urgent).await;
        let p2 = policy.compute_priority(&relaxed).await;
        
        assert!(p1 > p2); // More urgent = higher priority
    }
}
