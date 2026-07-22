use std::sync::Arc;
use priority_queue::PriorityQueue;
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

use crate::{ScheduledAgent, SchedulingPolicy};
use anar_event::AgentId;

/// Agent scheduler
///
/// This is the core innovation: instead of scheduling futures,
/// we schedule agents based on goals, priority, resources, and policies.
pub struct AgentScheduler {
    /// Ready queue
    ready_queue: Arc<Mutex<PriorityQueue<AgentId, i32>>>,
    
    /// Scheduled agents
    agents: Arc<Mutex<std::collections::HashMap<AgentId, ScheduledAgent>>>,
    
    /// Scheduling policy
    policy: Arc<dyn SchedulingPolicy>,
    
    /// Maximum concurrent agents
    max_concurrent: usize,
}

impl AgentScheduler {
    /// Create a new scheduler
    pub fn new(policy: Arc<dyn SchedulingPolicy>, max_concurrent: usize) -> Self {
        Self {
            ready_queue: Arc::new(Mutex::new(PriorityQueue::new())),
            agents: Arc::new(Mutex::new(std::collections::HashMap::new())),
            policy,
            max_concurrent,
        }
    }
    
    /// Submit an agent for scheduling
    pub async fn submit(&self, mut agent: ScheduledAgent) -> Result<(), SchedulerError> {
        debug!("Submitting agent: {:?}", agent.agent_id);
        
        // Compute scheduling score
        agent.compute_score();
        
        let agent_id = agent.agent_id.clone();
        let priority = match agent.priority {
            anar_event::Priority::Critical => 1000,
            anar_event::Priority::High => 500,
            anar_event::Priority::Normal => 100,
            anar_event::Priority::Low => 10,
        };
        
        // Store agent
        self.agents.lock().await.insert(agent_id.clone(), agent);
        
        // Add to ready queue
        self.ready_queue.lock().await.push(agent_id, priority);
        
        info!("Agent submitted to scheduler");
        Ok(())
    }
    
    /// Get the next agent to execute
    pub async fn schedule_next(&self) -> Option<ScheduledAgent> {
        let agent_id = self.ready_queue.lock().await.pop()?;
        let agent_id = agent_id.0;
        
        debug!("Scheduling next agent: {:?}", agent_id);
        
        // Get agent from storage
        let mut agents = self.agents.lock().await;
        if let Some(agent) = agents.get_mut(&agent_id) {
            agent.last_scheduled = Some(chrono::Utc::now());
            agent.wait_time = std::time::Duration::ZERO;
            Some(agent.clone())
        } else {
            None
        }
    }
    
    /// Yield an agent (requeue with updated priority)
    pub async fn yield_agent(&self, mut agent: ScheduledAgent) -> Result<(), SchedulerError> {
        debug!("Agent yielding: {:?}", agent.agent_id);
        
        // Recompute score
        agent.compute_score();
        
        let agent_id = agent.agent_id.clone();
        let priority = agent.score as i32;
        
        // Update stored agent
        self.agents.lock().await.insert(agent_id.clone(), agent);
        
        // Requeue
        self.ready_queue.lock().await.push(agent_id, priority);
        
        Ok(())
    }
    
    /// Suspend an agent
    pub async fn suspend(&self, agent_id: &AgentId) -> Result<(), SchedulerError> {
        debug!("Suspending agent: {:?}", agent_id);
        
        let mut agents = self.agents.lock().await;
        if let Some(agent) = agents.get_mut(agent_id) {
            agent.state = anar_agent::AgentState::Paused;
        }
        
        Ok(())
    }
    
    /// Resume a suspended agent
    pub async fn resume(&self, agent_id: &AgentId) -> Result<(), SchedulerError> {
        debug!("Resuming agent: {:?}", agent_id);
        
        let mut agents = self.agents.lock().await;
        if let Some(agent) = agents.get_mut(agent_id) {
            agent.state = anar_agent::AgentState::Running;
            
            let priority = agent.score as i32;
            self.ready_queue.lock().await.push(agent_id.clone(), priority);
        }
        
        Ok(())
    }
    
    /// Cancel an agent
    pub async fn cancel(&self, agent_id: &AgentId) -> Result<(), SchedulerError> {
        debug!("Canceling agent: {:?}", agent_id);
        
        self.agents.lock().await.remove(agent_id);
        self.ready_queue.lock().await.remove(agent_id);
        
        Ok(())
    }
    
    /// Get queue length
    pub async fn queue_length(&self) -> usize {
        self.ready_queue.lock().await.len()
    }
    
    /// Get all scheduled agents
    pub async fn all_agents(&self) -> Vec<ScheduledAgent> {
        self.agents.lock().await.values().cloned().collect()
    }
}

/// Scheduler errors
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    #[error("Agent not found: {0}")]
    NotFound(String),
    
    #[error("Scheduler is full")]
    Full,
    
    #[error("Scheduling policy violation: {0}")]
    PolicyViolation(String),
}
