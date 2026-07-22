# ANAR - Agentic-Native Async Runtime

A revolutionary async runtime for Rust that treats **agents** (not futures) as the primary scheduling unit.

## Overview

Traditional async runtimes (Tokio, async-std, smol) schedule **asynchronous computations**. ANAR schedules **autonomous entities** with:

- **Goals** - What the agent wants to achieve
- **Memory** - Persistent experience and knowledge
- **Planning** - Autonomous decision-making
- **Tools** - Controlled external capabilities
- **Policies** - Governance and safety constraints
- **Identity** - Persistent existence across time
- **Communication** - Multi-agent coordination

## Architecture

```
Agent Application
         |
Agent Runtime API
══════════════════════════════════════════
           Agent Kernel
══════════════════════════════════════════
    Agent Scheduler      ← Core Innovation
    Workflow Engine
    Memory Engine
    Tool Runtime
    Policy Engine
    Communication Fabric
    Identity System
    Security System
    Storage Engine
    Telemetry Engine
══════════════════════════════════════════
         Tokio Runtime
══════════════════════════════════════════
              OS
```

## Key Innovation

**Tokio schedules futures. ANAR schedules intentions.**

Instead of:
```rust
Future → Poll → Wake
```

ANAR executes:
```rust
Agent Goal → Observe → Plan → Execute → Reflect → Memory Update → Reschedule
```

## Quick Start

```rust
use anar_runtime::*;
use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult, AgentState, AgentError};
use anar_event::{AgentId, Goal, Priority};
use async_trait::async_trait;

/// A research agent that runs 3 iterations of observe → plan → execute → reflect
struct ResearchAgent {
    id: AgentId,
    goal: Option<Goal>,
    state: AgentState,
    steps: u32,
}

impl ResearchAgent {
    fn new(name: &str) -> Self {
        Self {
            id: AgentId::new(name),
            goal: None,
            state: AgentState::Created,
            steps: 0,
        }
    }
}

#[async_trait]
impl Agent for ResearchAgent {
    async fn initialize(&mut self, _ctx: AgentContext) -> Result<(), AgentError> {
        println!("[{}] Initialized", self.id.0);
        self.state = AgentState::Initialized;
        Ok(())
    }

    async fn observe(&mut self) -> Result<Observation, AgentError> {
        Ok(Observation::new(format!("Step {} observation", self.steps + 1)))
    }

    async fn plan(&mut self) -> Result<Plan, AgentError> {
        self.state = AgentState::Planning;
        Ok(Plan::new("Research and analyze").with_steps(vec![
            "Gather data".into(),
            "Analyze findings".into(),
            "Generate report".into(),
        ]))
    }

    async fn execute(&mut self, plan: Plan) -> Result<ActionResult, AgentError> {
        self.state = AgentState::Executing;
        self.steps += 1;
        // Simulate work (in real use: LLM call, tool invocation, etc.)
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        Ok(ActionResult::success(format!("Completed step {}", self.steps)))
    }

    async fn reflect(&mut self, result: ActionResult) -> Result<(), AgentError> {
        println!("[{}] Reflection: success={}", self.id.0, result.success);
        if self.steps >= 3 {
            self.state = AgentState::Completed;
        } else {
            self.state = AgentState::Running;
        }
        Ok(())
    }

    async fn checkpoint(&mut self) -> Result<(), AgentError> {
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
    let mut runtime = AgentRuntime::builder()
        .workers(4)
        .max_agents(100)
        .build()
        .await
        .expect("Failed to build runtime");

    let agent = ResearchAgent::new("researcher-1");
    let goal = Goal {
        id: "goal-1".into(),
        description: "Research async runtime design".into(),
        priority: Priority::Normal,
    };

    let agent_id = runtime
        .spawn(agent, Some(goal))
        .await
        .expect("Failed to spawn agent");

    println!("Agent spawned: {:?}", agent_id);
    runtime.start().expect("Failed to start runtime");

    // Let the agent run its 3-step research cycle
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

    runtime.shutdown().await.expect("Failed to shutdown");
    println!("Done!");
}
```

## Crate Structure

- **anar-runtime** — Runtime entry point, builder, and public API
- **anar-kernel** — Core kernel coordination and event loop
- **anar-agent** — Agent trait, lifecycle FSM, and registry
- **anar-scheduler** — Agent-level scheduling with 7 pluggable policies (the key differentiator)
- **anar-memory** — Multi-layer memory: working, episodic, semantic, session
- **anar-event** — Event taxonomy (21 types) and pub/sub event bus
- **anar-policy** — Rule-based governance engine with compound conditions
- **anar-identity** — Persistent agent identity with capability checks
- **anar-tool** — Tool trait, registry, and runtime types (interface)
- **anar-workflow** — Workflow graph types and FSM definitions (interface)
- **anar-workflow-engine** — Durable DAG workflow execution engine
- **anar-communication** — Agent messaging, mailboxes, and routing (interface)
- **anar-security** — Capability tokens, sandbox config (interface)
- **anar-storage** — Checkpoints, snapshots, artifact storage (interface)
- **anar-telemetry** — Spans, metrics, decision records (interface)

## Building

```bash
cargo build
```

## Running Examples

```bash
cargo run --example basic_agent
cargo run --example multi_agent
cargo run --example advanced_agent
```

## Testing

```bash
cargo test
```

## Documentation

- **[docs/README.md](docs/README.md)** — Full documentation index
- **[RESEARCH.md](RESEARCH.md)** — Research specification (1,257 lines)
- **[ARCHITECTURE.md](ARCHITECTURE.md)** — System diagrams and crate dependency graphs
- **[ANALYSIS.md](ANALYSIS.md)** — Deep implementation analysis with bug list and milestones
- **[docs/DEVELOPER_GUIDE.md](docs/DEVELOPER_GUIDE.md)** — Contributor onboarding
- **[docs/ROADMAP.md](docs/ROADMAP.md)** — Release plan (v0.1 through v1.0)

## License

MIT OR Apache-2.0

## Research

This project implements the Agent Operating System (AOS) concept detailed in [RESEARCH.md](./RESEARCH.md).

See also: [ARCHITECTURE.md](./ARCHITECTURE.md) for system diagrams and crate dependency graphs.

## Crate Overview

| Crate | Description | Status |
|-------|-------------|--------|
| `anar-runtime` | Entry point, builder, 3 examples | ✅ Working |
| `anar-kernel` | Core coordination, event loop | ✅ Working |
| `anar-agent` | Agent trait, lifecycle FSM | ✅ Working |
| `anar-scheduler` | Goal-aware scheduling, 7 policies | ⚠️ Policies defined; wiring in progress |
| `anar-memory` | Working, episodic, semantic, session | ✅ Working |
| `anar-event` | 21 event types, pub/sub bus | ✅ Working |
| `anar-identity` | Persistent agent identity | ✅ Working |
| `anar-policy` | Rule engine, risk levels, caching | ✅ Working (not yet enforced in kernel) |
| `anar-workflow-engine` | DAG workflow execution | ✅ Working (instance management) |
| `anar-tool` | Tool registry, discovery, runtime types | 🔲 Interface |
| `anar-workflow` | Workflow graphs and FSMs | 🔲 Interface |
| `anar-communication` | Agent messaging + mailboxes | 🔲 Interface |
| `anar-security` | Capabilities, sandbox config | 🔲 Interface |
| `anar-storage` | Checkpoints, snapshots, artifacts | 🔲 Interface |
| `anar-telemetry` | Traces, metrics, decision records | 🔲 Interface |

> **Legend:** ✅ Working — ⚠️ Wired but incomplete — 🔲 Interface only (types defined, no integration)

## Key Concepts

### The Scheduling Innovation

```
Tokio:     Future → Poll → Wake
ANAR:      Agent → Observe → Plan → Execute → Reflect → Memory → Reschedule
```

### Memory Hierarchy

```
Working Memory  →  ~1μs   →  Volatile       →  Current reasoning
Episodic Memory →  ~1ms   →  Persistent     →  Experiences
Semantic Memory →  ~10ms  →  Persistent     →  Facts & knowledge
Session Memory  →  ~100μs →  Session-scoped →  Conversation state
```

### Scheduling Policies

- **Default** — Score-based scheduling
- **Priority** — Priority levels (Critical/High/Normal/Low)
- **Fair** — Aging prevents starvation
- **CostAware** — Budget optimization
- **TokenAware** — LLM token budget management
- **Deadline** — EDF (Earliest Deadline First)
- **Composite** — Combine multiple policies
