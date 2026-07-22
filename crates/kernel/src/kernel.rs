use std::sync::Arc;
use tokio::sync::{Semaphore, RwLock};
use tracing::{debug, info, warn};

use anar_agent::{Agent, AgentContext, AgentRegistry};
use anar_event::{EventBus, RuntimeEvent, AgentId, Goal, Priority};
use anar_identity::Identity;
use anar_memory::{WorkingMemory, EpisodicMemory};
use anar_scheduler::{AgentScheduler, ScheduledAgent, DefaultPolicy};

/// Agent Runtime Kernel
///
/// The central coordinator for all runtime subsystems.
pub struct AgentKernel {
    /// Agent registry
    agents: AgentRegistry,
    
    /// Event bus
    event_bus: EventBus,
    
    /// Agent scheduler
    scheduler: Arc<AgentScheduler>,
    
    /// Working memory
    working_memory: Arc<WorkingMemory>,
    
    /// Episodic memory
    episodic_memory: Arc<EpisodicMemory>,
    
    /// Concurrency limiter
    concurrency_limiter: Arc<Semaphore>,
    
    /// Shutdown flag
    shutdown: Arc<RwLock<bool>>,
}

impl AgentKernel {
    /// Create a new kernel
    pub fn new(config: KernelConfig) -> Self {
        let scheduler = Arc::new(AgentScheduler::new(
            Arc::new(DefaultPolicy),
            config.max_concurrent_agents,
        ));
        
        Self {
            agents: AgentRegistry::new(),
            event_bus: EventBus::new(config.event_bus_capacity),
            scheduler,
            working_memory: Arc::new(WorkingMemory::new(100)),
            episodic_memory: Arc::new(EpisodicMemory::new(10_000)),
            concurrency_limiter: Arc::new(Semaphore::new(config.max_concurrent_agents)),
            shutdown: Arc::new(RwLock::new(false)),
        }
    }
    
    /// Spawn an agent
    pub async fn spawn_agent(
        &self,
        mut agent: Box<dyn Agent>,
        goal: Option<Goal>,
    ) -> Result<AgentId, KernelError> {
        let agent_id = agent.id();
        
        // Create identity
        let identity = Identity::new(format!("agent-{}", agent_id.0));
        
        // Create a throwaway event sender for the context (agents use the event bus)
        let (tx, _rx) = tokio::sync::mpsc::channel(1);
        let ctx = AgentContext::new(identity, tx);
        
        // Initialize agent
        agent.initialize(ctx).await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Publish creation event
        self.event_bus.publish_runtime_event(
            agent_id.clone(),
            RuntimeEvent::AgentCreated {
                agent_id: agent_id.clone(),
                timestamp: chrono::Utc::now(),
            },
        ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        
        // Set goal if provided
        if let Some(goal) = goal {
            agent.set_goal(goal.clone());
            
            self.event_bus.publish_runtime_event(
                agent_id.clone(),
                RuntimeEvent::GoalAssigned {
                    agent_id: agent_id.clone(),
                    goal,
                    timestamp: chrono::Utc::now(),
                },
            ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        }
        
        // Register agent
        self.agents.register(agent);
        
        // Submit to scheduler
        let scheduled = ScheduledAgent::new(agent_id.clone(), Priority::Normal);
        self.scheduler.submit(scheduled).await
            .map_err(|e| KernelError::SchedulerError(e.to_string()))?;
        
        info!("Agent spawned: {:?}", agent_id);
        Ok(agent_id)
    }
    
    /// Run the kernel event loop
    ///
    /// Dispatches agents concurrently using tokio tasks, bounded by
    /// a semaphore that enforces `max_concurrent_agents`.
    pub async fn run(&self) -> Result<(), KernelError> {
        info!("Kernel starting...");
        
        self.event_bus.publish_runtime_event(
            AgentId::new("kernel"),
            RuntimeEvent::RuntimeStarted {
                timestamp: chrono::Utc::now(),
            },
        ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        
        // Main scheduling loop — dispatches agents concurrently
        loop {
            if *self.shutdown.read().await {
                info!("Kernel shutting down...");
                break;
            }
            
            // Get next agent to schedule
            if let Some(scheduled) = self.scheduler.schedule_next().await {
                let agent_id = scheduled.agent_id.clone();
                debug!("Dispatching agent: {:?}", agent_id);
                
                // Acquire a concurrency permit
                let permit = self.concurrency_limiter.clone().acquire_owned().await
                    .map_err(|e| KernelError::AgentError(e.to_string()))?;
                
                // Clone the shared state needed for execution
                let agents = self.agents.clone_handle();
                let scheduler = self.scheduler.clone();
                let event_bus = self.event_bus.clone();
                
                // Spawn a tokio task for concurrent execution
                tokio::spawn(async move {
                    let _permit = permit; // held until task completes
                    
                    if let Err(e) = Self::execute_agent_static(
                        &agents, &scheduler, &event_bus, &agent_id,
                    ).await {
                        warn!("Agent {:?} execution failed: {:?}", agent_id, e);
                    }
                });
            } else {
                // No agents ready — back off briefly
                tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            }
        }
        
        Ok(())
    }
    
    /// Execute a single agent step (static version for use in spawned tasks)
    async fn execute_agent_static(
        agents: &AgentRegistry,
        scheduler: &Arc<AgentScheduler>,
        event_bus: &EventBus,
        agent_id: &AgentId,
    ) -> Result<(), KernelError> {
        let handle = agents.get(agent_id)
            .ok_or_else(|| KernelError::AgentNotFound(agent_id.0.clone()))?;
        
        let mut agent = handle.agent.write().await;
        
        // Check if completed
        if agent.is_completed() {
            let _ = event_bus.publish_runtime_event(
                agent_id.clone(),
                RuntimeEvent::AgentCompleted {
                    agent_id: agent_id.clone(),
                    timestamp: chrono::Utc::now(),
                },
            ).await;
            return Ok(());
        }
        
        // Publish start event
        let _ = event_bus.publish_runtime_event(
            agent_id.clone(),
            RuntimeEvent::AgentStarted {
                agent_id: agent_id.clone(),
                timestamp: chrono::Utc::now(),
            },
        ).await;
        
        // Observe
        let _observation = agent.observe().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Plan
        let plan = agent.plan().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Execute
        let result = agent.execute(plan).await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Reflect
        agent.reflect(result).await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Checkpoint
        agent.checkpoint().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Re-schedule if not completed
        if !agent.is_completed() {
            let scheduled = ScheduledAgent::new(agent_id.clone(), Priority::Normal);
            scheduler.yield_agent(scheduled).await
                .map_err(|e| KernelError::SchedulerError(e.to_string()))?;
        } else {
            let _ = event_bus.publish_runtime_event(
                agent_id.clone(),
                RuntimeEvent::AgentCompleted {
                    agent_id: agent_id.clone(),
                    timestamp: chrono::Utc::now(),
                },
            ).await;
        }
        
        Ok(())
    }
    
    /// Shutdown the kernel
    pub async fn shutdown(&self) -> Result<(), KernelError> {
        info!("Initiating kernel shutdown...");
        
        *self.shutdown.write().await = true;
        
        self.event_bus.publish_runtime_event(
            AgentId::new("kernel"),
            RuntimeEvent::RuntimeStopping {
                timestamp: chrono::Utc::now(),
            },
        ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        
        Ok(())
    }
    
    /// Get the event bus
    pub fn event_bus(&self) -> &EventBus {
        &self.event_bus
    }
    
    /// Get the scheduler
    pub fn scheduler(&self) -> &AgentScheduler {
        &self.scheduler
    }
    
    /// Get the agent registry
    pub fn agents(&self) -> &AgentRegistry {
        &self.agents
    }
    
    /// Get the working memory
    pub fn working_memory(&self) -> &WorkingMemory {
        &self.working_memory
    }
    
    /// Get the episodic memory
    pub fn episodic_memory(&self) -> &EpisodicMemory {
        &self.episodic_memory
    }
}

/// Kernel configuration
#[derive(Debug, Clone)]
pub struct KernelConfig {
    /// Maximum concurrent agents
    pub max_concurrent_agents: usize,
    
    /// Event bus capacity
    pub event_bus_capacity: usize,
    
    /// Worker threads
    pub workers: usize,
}

impl Default for KernelConfig {
    fn default() -> Self {
        Self {
            max_concurrent_agents: 1000,
            event_bus_capacity: 10000,
            workers: num_cpus(),
        }
    }
}

fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}

/// Kernel errors
#[derive(Debug, thiserror::Error)]
pub enum KernelError {
    #[error("Agent not found: {0}")]
    AgentNotFound(String),
    
    #[error("Agent error: {0}")]
    AgentError(String),
    
    #[error("Scheduler error: {0}")]
    SchedulerError(String),
    
    #[error("Event error: {0}")]
    EventError(String),
    
    #[error("Memory error: {0}")]
    MemoryError(String),
    
    #[error("Lifecycle error: {0}")]
    LifecycleError(String),
}
