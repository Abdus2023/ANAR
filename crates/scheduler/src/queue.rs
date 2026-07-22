use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use anar_event::{AgentId, Priority};
use anar_agent::AgentState;

/// Scheduled agent work item
#[derive(Debug, Clone)]
pub struct ScheduledAgent {
    /// Agent identifier
    pub agent_id: AgentId,
    
    /// Goal priority
    pub priority: Priority,
    
    /// Current state
    pub state: AgentState,
    
    /// Deadline (optional)
    pub deadline: Option<DateTime<Utc>>,
    
    /// Resource budget
    pub resource_budget: ResourceBudget,
    
    /// Scheduling score (computed)
    pub score: f64,
    
    /// Last scheduled time
    pub last_scheduled: Option<DateTime<Utc>>,
    
    /// Wait time in queue
    pub wait_time: std::time::Duration,
}

impl ScheduledAgent {
    /// Create a new scheduled agent
    pub fn new(agent_id: AgentId, priority: Priority) -> Self {
        Self {
            agent_id,
            priority,
            state: AgentState::Initialized,
            deadline: None,
            resource_budget: ResourceBudget::default(),
            score: 0.0,
            last_scheduled: None,
            wait_time: std::time::Duration::ZERO,
        }
    }
    
    /// Set deadline
    pub fn with_deadline(mut self, deadline: DateTime<Utc>) -> Self {
        self.deadline = Some(deadline);
        self
    }
    
    /// Set resource budget
    pub fn with_budget(mut self, budget: ResourceBudget) -> Self {
        self.resource_budget = budget;
        self
    }
    
    /// Compute scheduling score
    pub fn compute_score(&mut self) {
        let priority_score = match self.priority {
            Priority::Critical => 1000.0,
            Priority::High => 500.0,
            Priority::Normal => 100.0,
            Priority::Low => 10.0,
        };
        
        // Aging: agents waiting longer get higher priority
        let aging_score = self.wait_time.as_secs_f64() * 10.0;
        
        // Deadline urgency
        let deadline_score = if let Some(deadline) = self.deadline {
            let now = Utc::now();
            if deadline > now {
                let remaining = (deadline - now).num_seconds() as f64;
                // More urgent = higher score
                (1.0 / remaining.max(1.0)) * 100.0
            } else {
                // Overdue = very high priority
                10000.0
            }
        } else {
            0.0
        };
        
        self.score = priority_score + aging_score + deadline_score;
    }
}

impl PartialEq for ScheduledAgent {
    fn eq(&self, other: &Self) -> bool {
        self.agent_id == other.agent_id
    }
}

impl Eq for ScheduledAgent {}

impl std::hash::Hash for ScheduledAgent {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.agent_id.hash(state);
    }
}

impl Ord for ScheduledAgent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.score.partial_cmp(&other.score).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl PartialOrd for ScheduledAgent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Resource budget for an agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceBudget {
    /// Maximum CPU time in milliseconds
    pub cpu_ms: u64,
    
    /// Maximum memory in bytes
    pub memory_bytes: u64,
    
    /// Maximum tokens for LLM calls
    pub tokens: u64,
    
    /// Maximum monetary cost
    pub monetary_budget: f64,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            cpu_ms: 60_000, // 1 minute
            memory_bytes: 256 * 1024 * 1024, // 256 MB
            tokens: 100_000,
            monetary_budget: 10.0, // $10
        }
    }
}
