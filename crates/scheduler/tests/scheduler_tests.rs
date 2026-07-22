//! Scheduler tests

use anar_scheduler::*;
use anar_event::{AgentId, Priority};
use std::sync::Arc;

#[tokio::test]
async fn test_scheduler_submit_and_schedule() {
    let policy = Arc::new(DefaultPolicy);
    let scheduler = AgentScheduler::new(policy, 10);
    
    let agent = ScheduledAgent::new(AgentId::new("agent-1"), Priority::Normal);
    scheduler.submit(agent).await.unwrap();
    
    assert_eq!(scheduler.queue_length().await, 1);
    
    let scheduled = scheduler.schedule_next().await;
    assert!(scheduled.is_some());
    assert_eq!(scheduled.unwrap().agent_id, AgentId::new("agent-1"));
}

#[tokio::test]
async fn test_priority_ordering() {
    let policy = Arc::new(DefaultPolicy);
    let scheduler = AgentScheduler::new(policy, 10);
    
    // Submit low priority first
    let low = ScheduledAgent::new(AgentId::new("low"), Priority::Low);
    scheduler.submit(low).await.unwrap();
    
    // Submit high priority second
    let high = ScheduledAgent::new(AgentId::new("high"), Priority::High);
    scheduler.submit(high).await.unwrap();
    
    // High should come first
    let first = scheduler.schedule_next().await.unwrap();
    assert_eq!(first.agent_id, AgentId::new("high"));
}

#[tokio::test]
async fn test_scheduler_cancel() {
    let policy = Arc::new(DefaultPolicy);
    let scheduler = AgentScheduler::new(policy, 10);
    
    let agent = ScheduledAgent::new(AgentId::new("cancel-me"), Priority::Normal);
    scheduler.submit(agent).await.unwrap();
    
    assert_eq!(scheduler.queue_length().await, 1);
    
    scheduler.cancel(&AgentId::new("cancel-me")).await.unwrap();
    
    // Queue should be empty now (but agent still in map)
    let next = scheduler.schedule_next().await;
    assert!(next.is_none());
}

#[tokio::test]
async fn test_resource_budget() {
    let budget = ResourceBudget {
        cpu_ms: 5000,
        memory_bytes: 128 * 1024 * 1024,
        tokens: 50_000,
        monetary_budget: 5.0,
    };
    
    let agent = ScheduledAgent::new(AgentId::new("budgeted"), Priority::Normal)
        .with_budget(budget);
    
    assert_eq!(agent.resource_budget.tokens, 50_000);
    assert_eq!(agent.resource_budget.monetary_budget, 5.0);
}
