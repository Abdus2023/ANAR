//! Multi-Agent Example
//!
//! Demonstrates multiple agents running concurrently.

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
        println!("[{}] Initializing research agent", self.id.0);
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        Ok(Observation::new("Gathering data..."))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("Research task"))
    }
    
    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.iterations += 1;
        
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
        println!("[{}] Initializing analysis agent", self.id.0);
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
    
    println!("=== ANAR - Multi-Agent Example ===\n");
    
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Spawn multiple agents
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
    
    println!("\n3 agents spawned. Starting runtime...\n");
    
    runtime.start().expect("Failed to start");
    
    // Let agents run
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    
    println!("\nShutting down...");
    runtime.shutdown().await.expect("Failed to shutdown");
    
    println!("Done!");
}
