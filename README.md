# ANAR - Agentic-Native Async Runtime

**v0.1.0-alpha** — A revolutionary async runtime for Rust that treats **agents** (not futures) as the primary scheduling unit.

> ⚠️ **Alpha Release**: Core architecture is complete with concurrent agent execution. See [CHANGELOG.md](./CHANGELOG.md) for details.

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
use anar_runtime::AgentRuntime;
use anar_agent::{Agent, AgentContext};

struct ResearchAgent;

#[async_trait]
impl Agent for ResearchAgent {
    async fn initialize(&mut self, ctx: AgentContext) {
        println!("Agent initialized");
    }
    
    async fn observe(&mut self) -> Observation {
        Observation::new("gathering information")
    }
    
    async fn plan(&mut self) -> Plan {
        Plan::new("analyze data")
    }
    
    async fn execute(&mut self, plan: Plan) -> ActionResult {
        ActionResult::success("analysis complete")
    }
    
    async fn reflect(&mut self, result: ActionResult) {
        println!("Reflection: {:?}", result);
    }
}

#[tokio::main]
async fn main() {
    let runtime = AgentRuntime::builder()
        .workers(8)
        .build()
        .await
        .unwrap();
    
    runtime.spawn(ResearchAgent).await;
}
```

## Crate Structure

- **anar-runtime** - Runtime entry point and builder
- **anar-kernel** - Core kernel coordination
- **anar-agent** - Agent trait and lifecycle
- **anar-scheduler** - Agent-level scheduling (the key differentiator)
- **anar-workflow** - Workflow execution engine
- **anar-memory** - Multi-layer memory system
- **anar-tool** - Tool runtime and sandboxing
- **anar-policy** - Governance and authorization
- **anar-storage** - Persistence and checkpointing
- **anar-telemetry** - Observability and tracing
- **anar-identity** - Persistent agent identity
- **anar-security** - Sandboxing and isolation
- **anar-communication** - Multi-agent messaging
- **anar-event** - Event bus system
- **anar-workflow-engine** - DAG execution engine

## Building

```bash
cargo build
```

## Running Examples

```bash
# Simple agent with full lifecycle
cargo run --example basic_agent

# Multiple agents running concurrently
cargo run --example multi_agent

# Multi-phase research agent with memory and events
cargo run --example advanced_agent
```

## Testing

```bash
cargo test
```

## License

MIT OR Apache-2.0

## Research

This project implements the Agent Operating System (AOS) concept detailed in [RESEARCH.md](./RESEARCH.md).

See also: [ARCHITECTURE.md](./ARCHITECTURE.md) for system diagrams and crate dependency graphs.

## Crate Overview

| Crate | Description | Status |
|-------|-------------|--------|
| `anar-runtime` | Entry point, builder, examples | ✅ Working |
| `anar-kernel` | Core coordination, event loop | ✅ Working |
| `anar-agent` | Agent trait, lifecycle FSM | ✅ Working |
| `anar-scheduler` | Goal-aware agent scheduling | ✅ Working |
| `anar-memory` | Working, episodic, semantic, session memory | ✅ Working |
| `anar-event` | Event bus with pub/sub | ✅ Working |
| `anar-identity` | Persistent agent identity | ✅ Working |
| `anar-policy` | Governance and authorization | ✅ Working |
| `anar-tool` | Tool registry, discovery, sandboxing | ✅ Interfaces |
| `anar-workflow` | Workflow graphs and FSMs | ✅ Interfaces |
| `anar-workflow-engine` | Durable workflow execution | ✅ Working |
| `anar-communication` | Agent messaging + mailboxes | ✅ Interfaces |
| `anar-security` | Sandboxing, capabilities | ✅ Interfaces |
| `anar-storage` | Checkpoints, snapshots | ✅ Interfaces |
| `anar-telemetry` | Traces, metrics, decisions | ✅ Interfaces |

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
