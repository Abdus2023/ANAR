use std::sync::Arc;
use dashmap::DashMap;
use tokio::sync::broadcast;
use tracing::{debug, warn};

use crate::{Event, EventId, RuntimeEvent, AgentId};

/// Error type for event bus operations
#[derive(Debug, thiserror::Error)]
pub enum EventBusError {
    #[error("Failed to send event: {0}")]
    SendError(String),
    
    #[error("Failed to receive event: {0}")]
    ReceiveError(String),
    
    #[error("Event bus is closed")]
    Closed,
}

/// Event bus for publish-subscribe communication
pub struct EventBus {
    sender: broadcast::Sender<Event>,
    subscribers: Arc<DashMap<String, EventFilter>>,
}

/// Event filter for selective subscription
#[derive(Debug, Clone)]
pub struct EventFilter {
    pub agent_id: Option<AgentId>,
    pub event_types: Vec<String>,
}

impl EventBus {
    /// Create a new event bus
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self {
            sender,
            subscribers: Arc::new(DashMap::new()),
        }
    }
    
    /// Publish an event to all subscribers
    pub async fn publish(&self, event: Event) -> Result<(), EventBusError> {
        debug!("Publishing event: {:?}", event.event);

        // The event bus is an observability best-effort channel. If no
        // subscriber has attached yet (e.g. the kernel publishes lifecycle
        // events before any listener subscribes), a `broadcast` send would
        // return an error. We treat "nobody is listening" as a successful
        // no-op rather than failing the caller, otherwise core operations
        // like spawning an agent would break whenever no subscriber exists.
        if self.sender.receiver_count() == 0 {
            return Ok(());
        }

        self.sender.send(event).map_err(|e| {
            EventBusError::SendError(e.to_string())
        })?;

        Ok(())
    }
    
    /// Publish a runtime event from an agent
    pub async fn publish_runtime_event(
        &self,
        source: AgentId,
        event: RuntimeEvent,
    ) -> Result<(), EventBusError> {
        let event = Event::new(source, event);
        self.publish(event).await
    }
    
    /// Subscribe to all events
    pub fn subscribe(&self, subscriber_id: String) -> EventReceiver {
        let receiver = self.sender.subscribe();
        
        self.subscribers.insert(
            subscriber_id.clone(),
            EventFilter {
                agent_id: None,
                event_types: vec![],
            },
        );
        
        EventReceiver {
            id: subscriber_id,
            receiver,
            filter: None,
        }
    }
    
    /// Subscribe to events with a filter
    pub fn subscribe_filtered(
        &self,
        subscriber_id: String,
        filter: EventFilter,
    ) -> EventReceiver {
        let receiver = self.sender.subscribe();
        
        self.subscribers.insert(subscriber_id.clone(), filter.clone());
        
        EventReceiver {
            id: subscriber_id,
            receiver,
            filter: Some(filter),
        }
    }
    
    /// Unsubscribe from events
    pub fn unsubscribe(&self, subscriber_id: &str) {
        self.subscribers.remove(subscriber_id);
        debug!("Unsubscribed: {}", subscriber_id);
    }
    
    /// Get the number of active subscribers
    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }
}

impl Clone for EventBus {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
            subscribers: self.subscribers.clone(),
        }
    }
}

/// Receiver for events
pub struct EventReceiver {
    id: String,
    receiver: broadcast::Receiver<Event>,
    filter: Option<EventFilter>,
}

impl EventReceiver {
    /// Receive the next event
    pub async fn recv(&mut self) -> Result<Event, EventBusError> {
        loop {
            match self.receiver.recv().await {
                Ok(event) => {
                    // Apply filter if present
                    if let Some(filter) = &self.filter {
                        if !self.matches_filter(&event, filter) {
                            continue;
                        }
                    }
                    return Ok(event);
                }
                Err(e) => {
                    return Err(EventBusError::ReceiveError(e.to_string()));
                }
            }
        }
    }
    
    /// Check if an event matches the filter
    fn matches_filter(&self, event: &Event, filter: &EventFilter) -> bool {
        // Filter by agent ID if specified
        if let Some(agent_id) = &filter.agent_id {
            if &event.source != agent_id {
                return false;
            }
        }
        
        // Filter by event type if specified
        if !filter.event_types.is_empty() {
            let event_type = std::mem::discriminant(&event.event);
            let type_name = format!("{:?}", event_type);
            if !filter.event_types.iter().any(|t| type_name.contains(t)) {
                return false;
            }
        }
        
        true
    }
    
    /// Get the subscriber ID
    pub fn id(&self) -> &str {
        &self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    
    #[tokio::test]
    async fn test_event_bus_publish_subscribe() {
        let bus = EventBus::new(100);
        let mut receiver = bus.subscribe("test-subscriber".to_string());
        
        let event = Event::new(
            AgentId::new("agent-1"),
            RuntimeEvent::AgentCreated {
                agent_id: AgentId::new("agent-1"),
                timestamp: Utc::now(),
            },
        );
        
        bus.publish(event.clone()).await.unwrap();
        
        let received = receiver.recv().await.unwrap();
        assert_eq!(received.id, event.id);
    }
    
    #[tokio::test]
    async fn test_filtered_subscription() {
        let bus = EventBus::new(100);
        
        let filter = EventFilter {
            agent_id: Some(AgentId::new("agent-1")),
            event_types: vec![],
        };
        
        let mut receiver = bus.subscribe_filtered("filtered-sub".to_string(), filter);
        
        // Publish event from agent-1
        let event1 = Event::new(
            AgentId::new("agent-1"),
            RuntimeEvent::AgentStarted {
                agent_id: AgentId::new("agent-1"),
                timestamp: Utc::now(),
            },
        );
        bus.publish(event1).await.unwrap();
        
        // Publish event from agent-2 (should be filtered)
        let event2 = Event::new(
            AgentId::new("agent-2"),
            RuntimeEvent::AgentStarted {
                agent_id: AgentId::new("agent-2"),
                timestamp: Utc::now(),
            },
        );
        bus.publish(event2).await.unwrap();
        
        // Should only receive event from agent-1
        let received = receiver.recv().await.unwrap();
        assert_eq!(received.source, AgentId::new("agent-1"));
    }
}
