//! Memory System Demo
//!
//! Demonstrates the unified ANAR memory system: working, episodic, semantic,
//! session memory, and the new local vector index for semantic search.

use anar_event::AgentId;
use anar_memory::{Episode, EventType, Fact, MemorySystem, MessageRole, WorkingItem};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();
    println!("=== ANAR - Memory System Demo ===\n");

    let mem = MemorySystem::new();
    let agent_id = AgentId::new("demo-agent");

    // Working memory
    mem.working
        .store(
            agent_id.clone(),
            WorkingItem::new("w1".to_string(), serde_json::json!({ "task": "summarize" })),
        )
        .await
        .unwrap();
    println!("[MEM] working items: {}", mem.working.items_count().await);

    // Episodic memory
    let ep = Episode::new(
        "e1".to_string(),
        EventType::ToolExecuted,
        serde_json::json!({ "tool": "search" }),
    )
    .with_agent(agent_id.clone())
    .with_importance(0.9);
    mem.episodic.store(agent_id.clone(), ep).await.unwrap();
    println!("[MEM] episodes: {}", mem.episodic.events_count().await);

    // Semantic memory
    let fact = Fact {
        id: "f1".to_string(),
        agent_id: agent_id.clone(),
        subject: "ANAR".to_string(),
        predicate: "is".to_string(),
        object: "agentic runtime".to_string(),
        confidence: 1.0,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        metadata: std::collections::HashMap::new(),
    };
    mem.semantic.store_fact(fact).await.unwrap();

    // Session memory
    let sid = mem.session.create_session(agent_id.clone()).await;
    mem.session
        .add_message(&sid, MessageRole::User, "Hello".to_string())
        .await
        .unwrap();
    println!(
        "[MEM] session messages: {}",
        mem.session.get_session(&sid).await.unwrap().messages.len()
    );

    // Vector memory (local, dependency-free cosine search)
    mem.vector
        .add_text(
            agent_id.clone(),
            "v1".to_string(),
            "rust async scheduler for autonomous agents",
            serde_json::Value::Null,
        )
        .await;
    mem.vector
        .add_text(
            agent_id.clone(),
            "v2".to_string(),
            "python data science and pandas",
            serde_json::Value::Null,
        )
        .await;
    let results = mem.vector.search_text(agent_id.clone(), "rust runtime", 3).await;
    println!(
        "[MEM] top vector match: {} (score {:.3})",
        results[0].0.id, results[0].1
    );

    // Unified stats
    let stats = mem.stats().await;
    println!("[MEM] system stats: {:?}", stats);

    println!("\nDone!");
}
