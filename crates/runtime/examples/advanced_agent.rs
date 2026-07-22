//! Advanced Agent Example
//!
//! Demonstrates:
//! - Memory usage (working, episodic, semantic)
//! - Policy evaluation
//! - Event publishing
//! - Multi-step planning with reflection

use anar_runtime::*;
use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult, AgentState, AgentError};
use anar_event::{AgentId, Goal, Priority, RuntimeEvent};
use anar_memory::{WorkingItem, Episode, EventType};
use async_trait::async_trait;
use std::collections::HashMap;

/// A research agent that uses memory and publishes events
struct AdvancedResearchAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    phase: ResearchPhase,
    findings: Vec<String>,
    iteration: u32,
    ctx: Option<AgentContext>,
}

#[derive(Debug, Clone, PartialEq)]
enum ResearchPhase {
    Initializing,
    Gathering,
    Analyzing,
    Synthesizing,
    Reporting,
    Done,
}

impl AdvancedResearchAgent {
    fn new(name: &str) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            phase: ResearchPhase::Initializing,
            findings: Vec::new(),
            iteration: 0,
            ctx: None,
        }
    }
}

#[async_trait]
impl Agent for AdvancedResearchAgent {
    async fn initialize(&mut self, ctx: AgentContext) -> Result<(), AgentError> {
        println!("[{}] 🔧 Initializing advanced research agent...", self.id.0);
        
        self.ctx = Some(ctx);
        self.state = AgentState::Initialized;
        self.phase = ResearchPhase::Gathering;
        
        // Publish initialization event
        if let Some(ctx) = &self.ctx {
            let _ = ctx.publish_event(RuntimeEvent::AgentStarted {
                agent_id: self.id.clone(),
                timestamp: chrono::Utc::now(),
            }).await;
        }
        
        Ok(())
    }
    
    async fn observe(&mut self) -> Result<Observation, AgentError> {
        self.iteration += 1;
        
        let observation = match self.phase {
            ResearchPhase::Gathering => {
                Observation::new(format!("Gathering data - iteration {}", self.iteration))
                    .with_metadata(serde_json::json!({
                        "phase": "gathering",
                        "iteration": self.iteration,
                        "findings_count": self.findings.len(),
                    }))
            }
            ResearchPhase::Analyzing => {
                Observation::new("Analyzing gathered data...")
                    .with_metadata(serde_json::json!({
                        "phase": "analyzing",
                        "data_points": self.findings.len(),
                    }))
            }
            ResearchPhase::Synthesizing => {
                Observation::new("Synthesizing insights...")
            }
            ResearchPhase::Reporting => {
                Observation::new("Preparing final report...")
            }
            _ => Observation::new("Idle"),
        };
        
        Ok(observation)
    }
    
    async fn plan(&mut self) -> Result<Plan, AgentError> {
        self.state = AgentState::Planning;
        
        let plan = match self.phase {
            ResearchPhase::Gathering => {
                Plan::new("Gather research data")
                    .with_steps(vec![
                        "Search for relevant papers".to_string(),
                        "Extract key findings".to_string(),
                        "Store in memory".to_string(),
                    ])
            }
            ResearchPhase::Analyzing => {
                Plan::new("Analyze collected data")
                    .with_steps(vec![
                        "Identify patterns".to_string(),
                        "Cross-reference findings".to_string(),
                        "Note anomalies".to_string(),
                    ])
            }
            ResearchPhase::Synthesizing => {
                Plan::new("Synthesize into report")
                    .with_steps(vec![
                        "Create summary".to_string(),
                        "Draw conclusions".to_string(),
                        "Format output".to_string(),
                    ])
            }
            ResearchPhase::Reporting => {
                Plan::new("Deliver final report")
            }
            _ => Plan::new("No plan needed"),
        };
        
        Ok(plan)
    }
    
    async fn execute(&mut self, plan: Plan) -> Result<ActionResult, AgentError> {
        self.state = AgentState::Executing;
        println!("[{}] ⚡ Executing: {}", self.id.0, plan.goal);
        
        // Simulate work
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        
        match self.phase {
            ResearchPhase::Gathering => {
                let finding = format!("Finding #{}: Data point discovered", self.findings.len() + 1);
                self.findings.push(finding.clone());
                
                // Publish tool invocation event
                if let Some(ctx) = &self.ctx {
                    let _ = ctx.publish_event(RuntimeEvent::ToolInvoked {
                        agent_id: self.id.clone(),
                        tool_id: anar_event::ToolId("search".to_string()),
                        timestamp: chrono::Utc::now(),
                    }).await;
                }
                
                ActionResult::success(finding)
            }
            ResearchPhase::Analyzing => {
                ActionResult::success(format!("Analyzed {} findings", self.findings.len()))
            }
            ResearchPhase::Synthesizing => {
                ActionResult::success("Report synthesized".to_string())
            }
            ResearchPhase::Reporting => {
                ActionResult::success("Report delivered".to_string())
            }
            _ => ActionResult::success("Done".to_string()),
        }
    }
    
    async fn reflect(&mut self, result: ActionResult) -> Result<(), AgentError> {
        println!("[{}] 🔄 Reflecting on: {:?}", self.id.0, result.output);
        
        // Phase transitions
        match self.phase {
            ResearchPhase::Gathering => {
                if self.findings.len() >= 3 {
                    self.phase = ResearchPhase::Analyzing;
                    println!("[{}] 📊 Moving to analysis phase", self.id.0);
                }
                self.state = AgentState::Running;
            }
            ResearchPhase::Analyzing => {
                self.phase = ResearchPhase::Synthesizing;
                println!("[{}] 🧠 Moving to synthesis phase", self.id.0);
                self.state = AgentState::Running;
            }
            ResearchPhase::Synthesizing => {
                self.phase = ResearchPhase::Reporting;
                println!("[{}] 📝 Moving to reporting phase", self.id.0);
                self.state = AgentState::Running;
            }
            ResearchPhase::Reporting => {
                self.phase = ResearchPhase::Done;
                self.state = AgentState::Completed;
                println!("[{}] ✅ Research complete!", self.id.0);
                
                if let Some(ctx) = &self.ctx {
                    let _ = ctx.publish_event(RuntimeEvent::AgentCompleted {
                        agent_id: self.id.clone(),
                        timestamp: chrono::Utc::now(),
                    }).await;
                }
            }
            _ => {}
        }
        
        Ok(())
    }
    
    async fn checkpoint(&mut self) -> Result<(), AgentError> {
        println!("[{}] 💾 Checkpointing (phase: {:?}, findings: {})", 
            self.id.0, self.phase, self.findings.len());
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
    println!("║  ANAR - Advanced Agent Example               ║");
    println!("║  Demonstrates multi-phase research agent     ║");
    println!("╚══════════════════════════════════════════════╝");
    println!();
    
    // Build runtime
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .max_agents(100)
        .event_bus_capacity(1000)
        .build()
        .await
        .expect("Failed to build runtime");
    
    // Subscribe to events
    let event_bus = runtime.event_bus().clone();
    let mut event_rx = event_bus.subscribe("example-listener".to_string());
    
    // Spawn event listener
    tokio::spawn(async move {
        while let Ok(event) = event_rx.recv().await {
            println!("[EVENT] {:?}", event.event);
        }
    });
    
    // Create advanced agent with a goal
    let agent = AdvancedResearchAgent::new("researcher-pro");
    let goal = Goal {
        id: "research-goal".to_string(),
        description: "Research agentic runtime design patterns".to_string(),
        priority: Priority::High,
    };
    
    let agent_id = runtime
        .spawn(agent, Some(goal))
        .await
        .expect("Failed to spawn agent");
    
    println!("[RUNTIME] Agent spawned: {:?}", agent_id);
    println!("[RUNTIME] Starting execution loop...\n");
    
    runtime.start().expect("Failed to start runtime");
    
    // Let the agent run through all phases
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    
    println!("\n[RUNTIME] Shutting down...");
    runtime.shutdown().await.expect("Failed to shutdown");
    
    println!("[RUNTIME] ✅ Done!");
}
