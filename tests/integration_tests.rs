//! Integration tests for the ANAR runtime
//!
//! Tests the full lifecycle of agents through the runtime.

use anar_runtime::*;
use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult, AgentState};
use anar_event::{AgentId, Goal, Priority};
use async_trait::async_trait;

/// Test agent that counts iterations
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
        self.state = AgentState::Initialized;
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, anar_agent::AgentError> {
        Ok(Observation::new(format!("count={}", self.count)))
    }
    
    async fn plan(&mut self) -> Result<Plan, anar_agent::AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("increment counter"))
    }
    
    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.count += 1;
        Ok(ActionResult::success(format!("incremented to {}", self.count)))
    }
    
    async fn reflect(&mut self, _result: ActionResult) -> Result<(), anar_agent::AgentError> {
        if self.count >= self.target {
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

#[tokio::test]
async fn test_runtime_creation() {
    let runtime = AgentRuntime::builder()
        .workers(2)
        .max_agents(10)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Runtime should be created successfully
    assert!(runtime.kernel().agents().count() == 0);
}

#[tokio::test]
async fn test_agent_spawn() {
    let runtime = AgentRuntime::builder()
        .workers(2)
        .build()
        .await
        .expect("Failed to build runtime");
    
    let agent = CounterAgent::new("counter-1", 5);
    let agent_id = runtime.spawn_agent(agent).await.expect("Failed to spawn agent");
    
    assert_eq!(agent_id.0, "counter-1");
    assert_eq!(runtime.kernel().agents().count(), 1);
}

#[tokio::test]
async fn test_multiple_agents() {
    let runtime = AgentRuntime::builder()
        .workers(4)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Spawn multiple agents
    for i in 0..5 {
        let agent = CounterAgent::new(&format!("agent-{}", i), 3);
        runtime.spawn_agent(agent).await.expect("Failed to spawn agent");
    }
    
    assert_eq!(runtime.kernel().agents().count(), 5);
}

#[tokio::test]
async fn test_agent_with_goal() {
    let runtime = AgentRuntime::builder()
        .build()
        .await
        .expect("Failed to build runtime");
    
    let agent = CounterAgent::new("goal-agent", 10);
    let goal = Goal {
        id: "goal-1".to_string(),
        description: "Count to 10".to_string(),
        priority: Priority::High,
    };
    
    let agent_id = runtime.spawn(agent, Some(goal)).await.expect("Failed to spawn");
    assert_eq!(agent_id.0, "goal-agent");
}
