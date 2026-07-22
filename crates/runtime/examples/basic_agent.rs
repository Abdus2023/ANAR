//! Basic Agent Example
//!
//! Demonstrates creating and running a simple agent.

use anar_runtime::{
    AgentRuntime, Agent, AgentContext, Observation, Plan, ActionResult,
    AgentId, Goal, Priority,
};
use anar_agent::AgentState;
use async_trait::async_trait;

/// A simple research agent
struct ResearchAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    steps_completed: u32,
}

impl ResearchAgent {
    fn new(name: &str) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            steps_completed: 0,
        }
    }
}

#[async_trait]
impl Agent for ResearchAgent {
    async fn initialize(&mut self, ctx: AgentContext) -> Result<(), anar_agent::AgentError> {
        println!("[{}] Initializing...", self.id.0);
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        println!("[{}] Observing environment...", self.id.0);
        Ok(Observation::new(format!("Step {} observation", self.steps_completed + 1)))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        println!("[{}] Creating plan...", self.id.0);
        self.state = AgentState::Planning;
        
        Ok(Plan::new("Research and analyze data")
            .with_steps(vec![
                "Gather information".to_string(),
                "Analyze findings".to_string(),
                "Generate report".to_string(),
            ]))
    }
    
    async fn execute(&mut self, plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        println!("[{}] Executing plan: {}", self.id.0, plan.goal);
        self.state = AgentState::Executing;
        
        self.steps_completed += 1;
        
        // Simulate work
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        Ok(ActionResult::success(format!(
            "Completed step {} of research",
            self.steps_completed
        )))
    }
    
    async fn reflect(&mut self, result: ActionResult) -> Result<(), anar_agent::AgentError> {
        println!("[{}] Reflecting on result: success={}", self.id.0, result.success);
        
        // Complete after 3 steps
        if self.steps_completed >= 3 {
            self.state = AgentState::Completed;
            println!("[{}] Goal completed!", self.id.0);
        } else {
            self.state = AgentState::Running;
        }
        
        Ok(())
    }
    
    async fn checkpoint(&mut self) -> Result<(), anar_agent::AgentError> {
        println!("[{}] Checkpointing state...", self.id.0);
        Ok(())
    }
    
    fn id(&self) -> AgentId {
        self.id.clone()
    }
    
    fn goal(&self) -> Option<&Goal> {
        self.goal.as_ref()
    }
    
    fn set_goal(&mut self, goal: Goal) {
        self.goal = Some(goal);
    }
    
    fn is_completed(&self) -> bool {
        self.state == AgentState::Completed
    }
    
    fn state(&self) -> AgentState {
        self.state
    }
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();
    
    println!("=== ANAR - Agentic-Native Async Runtime ===");
    println!("Basic Agent Example\n");
    
    // Build runtime
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .max_agents(100)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Create agent
    let agent = ResearchAgent::new("researcher-1");
    
    // Create a goal
    let goal = Goal {
        id: "goal-1".to_string(),
        description: "Research async runtime design".to_string(),
        priority: Priority::Normal,
    };
    
    // Spawn agent
    let agent_id = runtime
        .spawn(agent, Some(goal))
        .await
        .expect("Failed to spawn agent");
    
    println!("\nAgent spawned: {:?}", agent_id);
    println!("Starting runtime...\n");
    
    // Start runtime
    runtime.start().expect("Failed to start runtime");
    
    // Let it run for a bit
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    println!("\nShutting down...");
    runtime.shutdown().await.expect("Failed to shutdown");
    
    println!("Done!");
}
