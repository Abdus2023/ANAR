//! Event bus tests

use anar_event::*;
use chrono::Utc;

#[tokio::test]
async fn test_event_creation() {
    let event = RuntimeEvent::AgentCreated {
        agent_id: AgentId::new("test-agent"),
        timestamp: Utc::now(),
    };
    
    let wrapped = Event::new(AgentId::new("source"), event);
    assert_eq!(wrapped.source, AgentId::new("source"));
}

#[tokio::test]
async fn test_event_bus_pub_sub() {
    let bus = EventBus::new(100);
    let mut receiver = bus.subscribe("sub1".to_string());
    
    let event = Event::new(
        AgentId::new("agent-1"),
        RuntimeEvent::AgentStarted {
            agent_id: AgentId::new("agent-1"),
            timestamp: Utc::now(),
        },
    );
    
    bus.publish(event).await.unwrap();
    
    let received = receiver.recv().await.unwrap();
    assert_eq!(received.source, AgentId::new("agent-1"));
}

#[tokio::test]
async fn test_multiple_subscribers() {
    let bus = EventBus::new(100);
    let mut rx1 = bus.subscribe("sub1".to_string());
    let mut rx2 = bus.subscribe("sub2".to_string());
    
    let event = Event::new(
        AgentId::new("agent-1"),
        RuntimeEvent::AgentCompleted {
            agent_id: AgentId::new("agent-1"),
            timestamp: Utc::now(),
        },
    );
    
    bus.publish(event).await.unwrap();
    
    // Both should receive the event
    let r1 = rx1.recv().await.unwrap();
    let r2 = rx2.recv().await.unwrap();
    
    assert_eq!(r1.source, r2.source);
}

#[tokio::test]
async fn test_subscriber_count() {
    let bus = EventBus::new(100);
    
    assert_eq!(bus.subscriber_count(), 0);
    
    let _rx1 = bus.subscribe("sub1".to_string());
    assert_eq!(bus.subscriber_count(), 1);
    
    let _rx2 = bus.subscribe("sub2".to_string());
    assert_eq!(bus.subscriber_count(), 2);
    
    bus.unsubscribe("sub1");
    assert_eq!(bus.subscriber_count(), 1);
}
