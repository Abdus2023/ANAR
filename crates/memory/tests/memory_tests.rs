//! Memory system tests

use anar_memory::*;
use anar_event::AgentId;

#[tokio::test]
async fn test_working_memory_store_retrieve() {
    let mem = WorkingMemory::new(100);
    let agent = AgentId::new("test-agent");
    
    let item = WorkingItem::new("key1".to_string(), serde_json::json!("value1"));
    mem.store(agent.clone(), item).await.unwrap();
    
    let items = mem.get_all(&agent).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, "key1");
}

#[tokio::test]
async fn test_working_memory_eviction() {
    let mem = WorkingMemory::new(3);
    let agent = AgentId::new("test-agent");
    
    for i in 0..5 {
        let item = WorkingItem::new(format!("key{}", i), serde_json::json!(i));
        mem.store(agent.clone(), item).await.unwrap();
    }
    
    let items = mem.get_all(&agent).await;
    assert_eq!(items.len(), 3);
    // Oldest items evicted, newest remain
    assert_eq!(items[0].id, "key2");
    assert_eq!(items[2].id, "key4");
}

#[tokio::test]
async fn test_episodic_memory() {
    let mem = EpisodicMemory::new(100);
    let agent = AgentId::new("test-agent");
    
    let episode = Episode::new("e1".to_string(), EventType::GoalAchieved, serde_json::json!({}))
        .with_agent(agent.clone())
        .with_description("Successfully completed analysis")
        .with_importance(0.9);
    
    mem.store(agent.clone(), episode).await.unwrap();
    
    let episodes = mem.get_all(&agent).await;
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].importance, 0.9);
}

#[tokio::test]
async fn test_semantic_memory_facts() {
    let mem = SemanticMemory::new();
    let agent = AgentId::new("test-agent");
    
    let fact = Fact {
        id: "f1".to_string(),
        agent_id: agent.clone(),
        subject: "Rust".to_string(),
        predicate: "has".to_string(),
        object: "ownership model".to_string(),
        confidence: 1.0,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        metadata: std::collections::HashMap::new(),
    };
    
    mem.store_fact(fact).await.unwrap();
    
    let results = mem.query_facts(Some("Rust"), None, None).await;
    assert_eq!(results.len(), 1);
}

#[tokio::test]
async fn test_session_memory() {
    let mem = SessionMemory::new(10);
    let agent = AgentId::new("test-agent");
    
    let session_id = mem.create_session(agent.clone()).await;
    
    mem.add_message(&session_id, MessageRole::User, "Hello".to_string()).await.unwrap();
    mem.add_message(&session_id, MessageRole::Assistant, "Hi!".to_string()).await.unwrap();
    
    let messages = mem.recent_messages(&session_id, 10).await.unwrap();
    assert_eq!(messages.len(), 2);
}

#[tokio::test]
async fn test_memory_system_stats() {
    let mem = MemorySystem::new();
    let agent = AgentId::new("test-agent");
    
    // Add items to each layer
    mem.working.store(agent.clone(), WorkingItem::new("w1".to_string(), serde_json::json!(1))).await.unwrap();
    mem.episodic.store(agent.clone(), Episode::new("e1".to_string(), EventType::Custom("test".to_string()), serde_json::json!({})).with_agent(agent.clone())).await.unwrap();
    
    let stats = mem.stats().await;
    assert_eq!(stats.working_items, 1);
    assert_eq!(stats.episodic_events, 1);
}
