use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::{Semaphore, RwLock};
use tracing::{debug, info, warn, error};

use anar_agent::{Agent, AgentContext, AgentRegistry, AgentState};
use anar_event::{EventBus, RuntimeEvent, AgentId, Goal, Priority};
use anar_identity::Identity;
use anar_memory::{
    WorkingMemory, WorkingItem,
    EpisodicMemory, Episode, EventType,
};
use anar_policy::{PolicyEngine, PolicyRequest, PolicyEffect, RiskLevel};
use anar_scheduler::{AgentScheduler, ScheduledAgent, DefaultPolicy};

/// Agent Runtime Kernel
///
/// The central coordinator for all runtime subsystems.
/// Integrates scheduler, memory, policy, events, and identity.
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
    
    /// Policy engine
    policy_engine: Arc<PolicyEngine>,
    
    /// Concurrency limiter
    concurrency_limiter: Arc<Semaphore>,
    
    /// Number of agents currently executing
    active_agents: Arc<AtomicUsize>,
    
    /// Total agents that have ever been spawned
    total_spawned: Arc<AtomicUsize>,
    
    /// Total agents that have completed
    total_completed: Arc<AtomicUsize>,
    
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
            policy_engine: Arc::new(PolicyEngine::new()),
            concurrency_limiter: Arc::new(Semaphore::new(config.max_concurrent_agents)),
            active_agents: Arc::new(AtomicUsize::new(0)),
            total_spawned: Arc::new(AtomicUsize::new(0)),
            total_completed: Arc::new(AtomicUsize::new(0)),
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
        self.total_spawned.fetch_add(1, Ordering::Relaxed);
        
        // Submit to scheduler
        let scheduled = ScheduledAgent::new(agent_id.clone(), Priority::Normal);
        self.scheduler.submit(scheduled).await
            .map_err(|e| KernelError::SchedulerError(e.to_string()))?;
        
        info!(agent_id = %agent_id.0, "Agent spawned");
        Ok(agent_id)
    }
    
    /// Run the kernel event loop
    ///
    /// Dispatches agents concurrently using tokio tasks, bounded by
    /// a semaphore that enforces `max_concurrent_agents`.
    /// Automatically exits when all agents have completed and none remain queued.
    pub async fn run(&self) -> Result<(), KernelError> {
        info!("Kernel starting...");
        
        self.event_bus.publish_runtime_event(
            AgentId::new("kernel"),
            RuntimeEvent::RuntimeStarted {
                timestamp: chrono::Utc::now(),
            },
        ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        
        let mut idle_ticks = 0u32;
        
        // Main scheduling loop — dispatches agents concurrently
        loop {
            if *self.shutdown.read().await {
                info!("Kernel shutting down...");
                break;
            }
            
            // Get next agent to schedule
            if let Some(scheduled) = self.scheduler.schedule_next().await {
                idle_ticks = 0;
                let agent_id = scheduled.agent_id.clone();
                debug!(agent_id = %agent_id.0, "Dispatching agent");
                
                // Policy check: verify the agent is allowed to execute
                let policy_request = PolicyRequest {
                    agent_id: agent_id.clone(),
                    action: "execute".to_string(),
                    resource: None,
                    risk: RiskLevel::Low,
                    context: std::collections::HashMap::new(),
                };
                
                let decision = self.policy_engine.evaluate(&policy_request).await;
                if decision.effect == PolicyEffect::Deny {
                    warn!(
                        agent_id = %agent_id.0,
                        reason = %decision.reason,
                        "Agent execution denied by policy"
                    );
                    
                    self.event_bus.publish_runtime_event(
                        agent_id.clone(),
                        RuntimeEvent::PolicyViolation {
                            agent_id: agent_id.clone(),
                            action: "execute".to_string(),
                            reason: decision.reason,
                            timestamp: chrono::Utc::now(),
                        },
                    ).await.ok();
                    
                    continue;
                }
                
                // Acquire a concurrency permit
                let permit = self.concurrency_limiter.clone().acquire_owned().await
                    .map_err(|e| KernelError::AgentError(e.to_string()))?;
                
                // Track active agents
                self.active_agents.fetch_add(1, Ordering::Relaxed);
                
                // Clone the shared state needed for execution
                let agents = self.agents.clone_handle();
                let scheduler = self.scheduler.clone();
                let event_bus = self.event_bus.clone();
                let working_memory = self.working_memory.clone();
                let episodic_memory = self.episodic_memory.clone();
                let active_agents = self.active_agents.clone();
                let total_completed = self.total_completed.clone();
                
                // Spawn a tokio task for concurrent execution
                tokio::spawn(async move {
                    let _permit = permit; // held until task completes
                    
                    if let Err(e) = Self::execute_agent_static(
                        &agents,
                        &scheduler,
                        &event_bus,
                        &working_memory,
                        &episodic_memory,
                        &agent_id,
                    ).await {
                        warn!(agent_id = %agent_id.0, error = %e, "Agent execution failed");
                        
                        // Publish failure event
                        let _ = event_bus.publish_runtime_event(
                            agent_id.clone(),
                            RuntimeEvent::AgentFailed {
                                agent_id: agent_id.clone(),
                                error: e.to_string(),
                                timestamp: chrono::Utc::now(),
                            },
                        ).await;
                    }
                    
                    // Decrement active count
                    active_agents.fetch_sub(1, Ordering::Relaxed);
                    total_completed.fetch_add(1, Ordering::Relaxed);
                });
            } else {
                // No agents ready — back off briefly
                idle_ticks += 1;
                
                // If nothing is active and nothing is queued, check if we should exit
                let active = self.active_agents.load(Ordering::Relaxed);
                if active == 0 && idle_ticks > 50 {
                    // All agents done — auto-exit
                    info!(
                        total_spawned = self.total_spawned.load(Ordering::Relaxed),
                        total_completed = self.total_completed.load(Ordering::Relaxed),
                        "All agents completed, kernel exiting"
                    );
                    break;
                }
                
                tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            }
        }
        
        Ok(())
    }
    
    /// Execute a single agent step (static version for use in spawned tasks)
    ///
    /// Integrates memory storage and event publishing into the agent lifecycle.
    async fn execute_agent_static(
        agents: &AgentRegistry,
        scheduler: &Arc<AgentScheduler>,
        event_bus: &EventBus,
        working_memory: &Arc<WorkingMemory>,
        episodic_memory: &Arc<EpisodicMemory>,
        agent_id: &AgentId,
    ) -> Result<(), KernelError> {
        let handle = agents.get(agent_id)
            .ok_or_else(|| KernelError::AgentNotFound(agent_id.0.clone()))?;
        
        let mut agent = handle.agent.write().await;
        
        // Check if already completed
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
        
        // Update state to Running
        handle.set_state(AgentState::Running).await;
        
        // Publish start event
        let _ = event_bus.publish_runtime_event(
            agent_id.clone(),
            RuntimeEvent::AgentStarted {
                agent_id: agent_id.clone(),
                timestamp: chrono::Utc::now(),
            },
        ).await;
        
        // ── Observe ──
        let observation = agent.observe().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Store observation in working memory
        let obs_item = WorkingItem::new(
            format!("obs-{}", uuid::Uuid::new_v4()),
            serde_json::json!({
                "content": observation.content,
                "metadata": observation.metadata,
            }),
        );
        let _ = working_memory.store(agent_id.clone(), obs_item).await;
        
        // ── Plan ──
        handle.set_state(AgentState::Planning).await;
        let plan = agent.plan().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // ── Execute ──
        handle.set_state(AgentState::Executing).await;
        let result = agent.execute(plan).await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // Store result in episodic memory
        let episode = Episode::new(
            format!("exec-{}", uuid::Uuid::new_v4()),
            if result.success { EventType::ToolExecuted } else { EventType::ToolFailed },
            serde_json::json!({
                "success": result.success,
                "output": result.output,
                "error": result.error,
            }),
        )
        .with_agent(agent_id.clone())
        .with_importance(if result.success { 0.5 } else { 0.8 });
        let _ = episodic_memory.store(agent_id.clone(), episode).await;
        
        // ── Reflect ──
        agent.reflect(result).await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // ── Checkpoint ──
        agent.checkpoint().await
            .map_err(|e| KernelError::AgentError(e.to_string()))?;
        
        // ── Re-schedule or complete ──
        if !agent.is_completed() {
            handle.set_state(AgentState::Running).await;
            let scheduled = ScheduledAgent::new(agent_id.clone(), Priority::Normal);
            scheduler.yield_agent(scheduled).await
                .map_err(|e| KernelError::SchedulerError(e.to_string()))?;
        } else {
            handle.set_state(AgentState::Completed).await;
            let _ = event_bus.publish_runtime_event(
                agent_id.clone(),
                RuntimeEvent::AgentCompleted {
                    agent_id: agent_id.clone(),
                    timestamp: chrono::Utc::now(),
                },
            ).await;
            
            info!(agent_id = %agent_id.0, "Agent completed its goal");
        }
        
        Ok(())
    }
    
    /// Shutdown the kernel
    pub async fn shutdown(&self) -> Result<(), KernelError> {
        info!("Initiating kernel shutdown...");
        
        *self.shutdown.write().await = true;
        
        // Wait for active agents to finish (with timeout)
        let start = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(10);
        
        loop {
            let active = self.active_agents.load(Ordering::Relaxed);
            if active == 0 || start.elapsed() > timeout {
                if active > 0 {
                    warn!(active, "Shutdown timeout: {} agents still running", active);
                }
                break;
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }
        
        self.event_bus.publish_runtime_event(
            AgentId::new("kernel"),
            RuntimeEvent::RuntimeStopping {
                timestamp: chrono::Utc::now(),
            },
        ).await.map_err(|e| KernelError::EventError(e.to_string()))?;
        
        info!(
            total_spawned = self.total_spawned.load(Ordering::Relaxed),
            total_completed = self.total_completed.load(Ordering::Relaxed),
            "Kernel shutdown complete"
        );
        
        Ok(())
    }
    
    // ── Accessors ──
    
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
    
    /// Get the policy engine
    pub fn policy_engine(&self) -> &PolicyEngine {
        &self.policy_engine
    }
    
    /// Get the number of currently active agents
    pub fn active_agents(&self) -> usize {
        self.active_agents.load(Ordering::Relaxed)
    }
    
    /// Get runtime statistics
    pub fn stats(&self) -> KernelStats {
        KernelStats {
            total_spawned: self.total_spawned.load(Ordering::Relaxed),
            total_completed: self.total_completed.load(Ordering::Relaxed),
            active_agents: self.active_agents.load(Ordering::Relaxed),
            queued_agents: 0, // updated asynchronously
        }
    }
}

/// Runtime statistics
#[derive(Debug, Clone)]
pub struct KernelStats {
    pub total_spawned: usize,
    pub total_completed: usize,
    pub active_agents: usize,
    pub queued_agents: usize,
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
    
    #[error("Policy error: {0}")]
    PolicyError(String),
    
    #[error("Lifecycle error: {0}")]
    LifecycleError(String),
}
