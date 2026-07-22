//! Multi-Agent Example
//!
//! Demonstrates multiple agents running concurrently with:
//! - Memory integration (observations stored in working memory)
//! - Policy enforcement (agents checked before execution)
//! - Event publishing (lifecycle events on the event bus)
//! - Graceful shutdown with statistics

use anar_runtime::{
    AgentRuntime, Agent, AgentContext, Observation, Plan, ActionResult,
    AgentId, Goal, Priority,
};
use anar_agent::AgentState;
use async_trait::async_trait;

/// Research agent
struct ResearchAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    iterations: u32,
}

impl ResearchAgent {
    fn new(name: &str) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            iterations: 0,
        }
    }
}

#[async_trait]
impl Agent for ResearchAgent {
    async fn initialize(&mut self, _ctx: AgentContext) -> Result<(), anar_agent::AgentError> {
        println!("  [{}] 🔧 Initializing research agent", self.id.0);
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        Ok(Observation::new(format!("Gathering data — iteration {}", self.iterations + 1)))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("Research task"))
    }
    
    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.iterations += 1;
        
        println!("  [{}] ⚡ Research iteration {}", self.id.0, self.iterations);
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        
        Ok(ActionResult::success(format!("Research iteration {}", self.iterations)))
    }
    
    async fn reflect(&mut self, _result: ActionResult) -> Result<(), anar_agent::AgentError> {
        if self.iterations >= 2 {
            self.state = AgentState::Completed;
        } else {
            self.state = AgentState::Running;
        }
        Ok(())
    }
    
    async fn checkpoint(&mut self) -> Result<(), anar_agent::AgentError> {
        Ok(())
    }
    
    fn id(&self) -> AgentId { self.id.clone() }
    fn goal(&self) -> Option<&Goal> { self.goal.as_ref() }
    fn set_goal(&mut self, goal: Goal) { self.goal = Some(goal); }
    fn is_completed(&self) -> bool { self.state == AgentState::Completed }
    fn state(&self) -> AgentState { self.state }
}

/// Analysis agent
struct AnalysisAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    iterations: u32,
}

impl AnalysisAgent {
    fn new(name: &str) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            iterations: 0,
        }
    }
}

#[async_trait]
impl Agent for AnalysisAgent {
    async fn initialize(&mut self, _ctx: AgentContext) -> Result<(), anar_agent::AgentError> {
        println!("  [{}] 🔧 Initializing analysis agent", self.id.0);
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        Ok(Observation::new("Analyzing patterns..."))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("Analysis task"))
    }
    
    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.iterations += 1;
        
        println!("  [{}] ⚡ Analysis iteration {}", self.id.0, self.iterations);
        tokio::time::sleep(tokio::time::Duration::from_millis(75)).await;
        
        Ok(ActionResult::success(format!("Analysis iteration {}", self.iterations)))
    }
    
    async fn reflect(&mut self, _result: ActionResult) -> Result<(), anar_agent::AgentError> {
        if self.iterations >= 3 {
            self.state = AgentState::Completed;
        } else {
            self.state = AgentState::Running;
        }
        Ok(())
    }
    
    async fn checkpoint(&mut self) -> Result<(), anar_agent::AgentError> {
        Ok(())
    }
    
    fn id(&self) -> AgentId { self.id.clone() }
    fn goal(&self) -> Option<&Goal> { self.goal.as_ref() }
    fn set_goal(&mut self, goal: Goal) { self.goal = Some(goal); }
    fn is_completed(&self) -> bool { self.state == AgentState::Completed }
    fn state(&self) -> AgentState { self.state }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();
    
    println!("╔══════════════════════════════════════════════╗");
    println!("║  ANAR v0.1.0-alpha — Multi-Agent Example     ║");
    println!("╚══════════════════════════════════════════════╝\n");
    
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .max_agents(10)
        .event_bus_capacity(1000)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Subscribe to events
    let event_bus = runtime.event_bus().clone();
    let mut event_rx = event_bus.subscribe("monitor".to_string());
    
    // Spawn event monitor
    tokio::spawn(async move {
        while let Ok(event) = event_rx.recv().await {
            match &event.event {
                anar_event::RuntimeEvent::AgentStarted { agent_id, .. } => {
                    println!("  [EVENT] ▶  {} started", agent_id.0);
                }
                anar_event::RuntimeEvent::AgentCompleted { agent_id, .. } => {
                    println!("  [EVENT] ✅ {} completed", agent_id.0);
                }
                anar_event::RuntimeEvent::AgentFailed { agent_id, error, .. } => {
                    println!("  [EVENT] ❌ {} failed: {}", agent_id.0, error);
                }
                _ => {}
            }
        }
    });
    
    // Spawn agents with different priorities
    let researcher = ResearchAgent::new("researcher-1");
    runtime.spawn(researcher, Some(Goal {
        id: "research-1".to_string(),
        description: "Gather market data".to_string(),
        priority: Priority::High,
    })).await.expect("Failed to spawn researcher");
    
    let analyst = AnalysisAgent::new("analyst-1");
    runtime.spawn(analyst, Some(Goal {
        id: "analysis-1".to_string(),
        description: "Analyze market trends".to_string(),
        priority: Priority::Normal,
    })).await.expect("Failed to spawn analyst");
    
    let researcher2 = ResearchAgent::new("researcher-2");
    runtime.spawn(researcher2, Some(Goal {
        id: "research-2".to_string(),
        description: "Gather competitor data".to_string(),
        priority: Priority::Low,
    })).await.expect("Failed to spawn researcher 2");
    
    println!("\n📊 3 agents spawned. Starting runtime...\n");
    
    runtime.start().expect("Failed to start");
    
    // Let agents run — kernel auto-exits when all complete
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    
    // Print statistics
    let stats = runtime.kernel().stats();
    println!("\n📊 Runtime Statistics:");
    println!("   Total spawned:   {}", stats.total_spawned);
    println!("   Total completed: {}", stats.total_completed);
    println!("   Active agents:   {}", stats.active_agents);
    
    // Check memory
    let mem_stats_working = runtime.kernel().working_memory().items_count().await;
    let mem_stats_episodic = runtime.kernel().episodic_memory().events_count().await;
    println!("\n🧠 Memory Statistics:");
    println!("   Working memory items:  {}", mem_stats_working);
    println!("   Episodic memory items: {}", mem_stats_episodic);
    
    println!("\n🛑 Shutting down...");
    runtime.shutdown().await.expect("Failed to shutdown");
    
    println!("✅ Done!");
}
