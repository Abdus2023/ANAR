//! Basic Agent Example
//!
//! Demonstrates the simplest possible ANAR agent with:
//! - Basic lifecycle (initialize, observe, plan, execute, reflect, checkpoint)
//! - Goal assignment
//! - Automatic completion detection

use anar_runtime::{
    AgentRuntime, Agent, AgentContext, Observation, Plan, ActionResult,
    AgentId, Goal, Priority,
};
use anar_agent::AgentState;
use async_trait::async_trait;

/// A simple counter agent that increments until it reaches a target
struct CounterAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    count: u32,
    target: u32,
}

impl CounterAgent {
    fn new(name: &str, target: u32) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            count: 0,
            target,
        }
    }
}

#[async_trait]
impl Agent for CounterAgent {
    async fn initialize(&mut self, _ctx: AgentContext) -> Result<(), anar_agent::AgentError> {
        println!("[{}] 🔧 Initializing (target: {})", self.id.0, self.target);
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        Ok(Observation::new(format!("Current count: {}", self.count)))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("Increment counter"))
    }
    
    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.count += 1;
        
        println!("[{}] ⚡ Count: {}/{}", self.id.0, self.count, self.target);
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        Ok(ActionResult::success(format!("Incremented to {}", self.count)))
    }
    
    async fn reflect(&mut self, _result: ActionResult) -> Result<(), anar_agent::AgentError> {
        if self.count >= self.target {
            println!("[{}] ✅ Target reached!", self.id.0);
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
    println!("║  ANAR v0.1.0-alpha — Basic Agent Example     ║");
    println!("╚══════════════════════════════════════════════╝\n");
    
    // Build runtime
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .max_agents(10)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Create agent that counts to 5
    let agent = CounterAgent::new("counter-1", 5);
    
    // Assign a goal
    let goal = Goal {
        id: "count-goal".to_string(),
        description: "Count to 5".to_string(),
        priority: Priority::Normal,
    };
    
    // Spawn the agent
    let agent_id = runtime.spawn(agent, Some(goal)).await
        .expect("Failed to spawn agent");
    
    println!("\n🚀 Agent {} spawned, starting runtime...\n", agent_id.0);
    
    // Start the runtime
    runtime.start().expect("Failed to start runtime");
    
    // Wait for completion (kernel auto-exits when all agents done)
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    
    // Print final statistics
    let stats = runtime.kernel().stats();
    println!("\n📊 Final Statistics:");
    println!("   Total spawned:   {}", stats.total_spawned);
    println!("   Total completed: {}", stats.total_completed);
    
    println!("\n🛑 Shutting down...");
    runtime.shutdown().await.expect("Failed to shutdown");
    
    println!("✅ Done!");
}
