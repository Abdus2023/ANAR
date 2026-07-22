# Developer Guide

**Repository:** `Abdus2023/ANAR`
**Date:** 2026-07-22
**Purpose:** Everything a contributor needs to understand, build, extend, and test ANAR.

---

## 1. Getting Started

### Prerequisites

- Rust 1.75+ (stable)
- `cargo` — Rust's build tool
- Familiarity with `async` Rust and Tokio

### First Build

```bash
git clone https://github.com/Abdus2023/ANAR
cd ANAR
cargo build
cargo test
cargo run --example basic_agent
```

### Workspace Layout

```
ANAR/
├── Cargo.toml              # Workspace root: shared deps, member list
├── crates/
│   ├── runtime/            # Entry point: AgentRuntime, RuntimeBuilder
│   ├── kernel/             # Core coordinator: AgentKernel, event loop
│   ├── agent/              # Agent trait, lifecycle FSM, registry
│   ├── scheduler/          # AgentScheduler + 7 scheduling policies
│   ├── memory/             # 4-layer memory system
│   ├── event/              # RuntimeEvent taxonomy + pub/sub EventBus
│   ├── policy/             # Rule-based governance engine
│   ├── identity/           # Persistent agent identity
│   ├── tool/               # Tool trait, registry, runtime types
│   ├── workflow/           # Workflow graph & FSM types
│   ├── workflow-engine/    # DAG execution engine
│   ├── communication/      # Agent messaging, mailboxes
│   ├── security/           # Capabilities, sandbox config
│   ├── storage/            # Checkpoints, snapshots, artifacts
│   └── telemetry/          # Spans, metrics, decision records
├── tests/                  # Integration tests
├── docs/                   # Architecture & traceability docs
├── RESEARCH.md             # Full research specification
├── ARCHITECTURE.md         # Architecture overview & diagrams
└── ANALYSIS.md             # Deep analysis report
```

### Key Files to Read First

| Order | File | Why |
|-------|------|-----|
| 1 | `RESEARCH.md` | Understand the vision |
| 2 | `ARCHITECTURE.md` | System diagrams, crate graph |
| 3 | `ANALYSIS.md` | Current state, known bugs, roadmap |
| 4 | `crates/agent/src/agent.rs` | The `Agent` trait — the core abstraction |
| 5 | `crates/kernel/src/kernel.rs` | The runtime loop |
| 6 | `docs/ROADMAP.md` | What to work on next |

---

## 2. Core Concepts

### The Agent Trait

The fundamental abstraction. Every agent implements:

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    async fn initialize(&mut self, ctx: AgentContext);
    async fn observe(&mut self)       -> Observation;
    async fn plan(&mut self)          -> Plan;
    async fn execute(&mut self, plan) -> ActionResult;
    async fn reflect(&mut self, result);
    async fn checkpoint(&mut self);
    fn id(&self)            -> AgentId;
    fn goal(&self)          -> Option<&Goal>;
    fn set_goal(&mut self, goal: Goal);
    fn is_completed(&self)  -> bool;
    fn state(&self)         -> AgentState;
    async fn yield_point(&mut self) -> AgentYield;
}
```

The kernel drives the cognitive loop: `observe → plan → execute → reflect → checkpoint`.

### The Kernel Loop

```
loop {
    agent = scheduler.schedule_next()
    if agent.is_completed() { continue }
    agent.observe()
    agent.plan()
    agent.execute(plan)
    agent.reflect(result)
    agent.checkpoint()
    if !agent.is_completed() { scheduler.yield_agent(agent) }
}
```

### Memory Hierarchy

| Layer | Latency | Persistence | Use When |
|-------|---------|-------------|----------|
| Working | ~1 μs | Volatile | Current reasoning context |
| Session | ~100 μs | Session | Conversation state |
| Episodic | ~1 ms | Persistent | Experiences, events |
| Semantic | ~10 ms | Persistent | Facts, knowledge |

### Scheduling Policies

7 policies implement `SchedulingPolicy` trait:

- `DefaultPolicy` — score-based
- `PriorityPolicy` — Critical > High > Normal > Low
- `FairPolicy` — aging prevents starvation
- `CostAwarePolicy` — budget optimization
- `TokenAwarePolicy` — LLM token management
- `DeadlinePolicy` — Earliest Deadline First
- `CompositePolicy` — combine multiple policies

### Agent Lifecycle FSM

```
Created → Initialized → Running → Planning → Executing
                                         ↓           ↓
                                      Waiting    Completed → Archived
                                         ↓
                                      Recovering
```

Paused is reachable from Running; Recovering from Running or Executing.

---

## 3. Adding a New Scheduling Policy

1. Create your policy struct in `crates/scheduler/src/policy.rs`:

```rust
pub struct MyPolicy {
    // configuration fields
}

impl MyPolicy {
    pub fn new(/* params */) -> Self {
        Self { /* ... */ }
    }
}

#[async_trait]
impl SchedulingPolicy for MyPolicy {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool {
        // Return true if the agent should be considered for scheduling
        true
    }

    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32 {
        // Return the priority score (higher = more urgent)
        // Base: 1000=Critical, 500=High, 100=Normal, 10=Low
        match agent.priority {
            Priority::Critical => 1000,
            Priority::High     => 500,
            Priority::Normal   => 100,
            Priority::Low      => 10,
        }
    }

    async fn check_budget(&self, agent: &ScheduledAgent) -> bool {
        // Return true if within budget
        true
    }

    fn name(&self) -> &str {
        "my-policy"
    }
}
```

2. Add unit tests in the `#[cfg(test)] mod tests` block at the bottom of `policy.rs`.

3. To use it, pass it to the scheduler:

```rust
let policy = Arc::new(MyPolicy::new(/* params */));
let scheduler = AgentScheduler::new(policy, max_concurrent);
```

4. Update `docs/ARCHITECTURE_DECISIONS.md` if the policy introduces a new scheduling principle.

---

## 4. Adding a New Subsystem Crate

1. Create the crate directory:

```bash
mkdir -p crates/my-subsystem/src
```

2. Create `crates/my-subsystem/Cargo.toml`:

```toml
[package]
name = "anar-my-subsystem"
version.workspace = true
edition.workspace = true

[dependencies]
anar-event = { workspace = true }
tokio = { workspace = true }
serde = { workspace = true }
thiserror = { workspace = true }
```

3. Add to workspace `Cargo.toml`:

```toml
[workspace]
members = [
    # ... existing members ...
    "crates/my-subsystem",
]

[workspace.dependencies]
anar-my-subsystem = { path = "crates/my-subsystem" }
```

4. Define your types and traits in `crates/my-subsystem/src/lib.rs`.

5. Wire it into `crates/kernel/src/kernel.rs`:
   - Add as a field on `AgentKernel`
   - Initialize in `AgentKernel::new()`
   - Call from `execute_agent()` or the main loop

6. Add tests, update dependency graph, and document.

---

## 5. Writing Tests

### Test File Conventions

| Test Type | Location | Example |
|-----------|----------|---------|
| Unit tests (inline) | `crates/<name>/src/<file>.rs` bottom | `policy.rs` `#[cfg(test)]` |
| Unit tests (external) | `crates/<name>/tests/<name>_tests.rs` | `crates/scheduler/tests/scheduler_tests.rs` |
| Integration tests | `tests/integration_tests.rs` | Multi-crate end-to-end |

### Test Agent Fixture

Use this reusable fixture for tests that need a simple agent:

```rust
use anar_runtime::*;
use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult, AgentState};
use anar_event::{AgentId, Goal, Priority};

struct CounterAgent {
    id: AgentId,
    state: AgentState,
    count: u32,
    target: u32,
}

impl CounterAgent {
    fn new(name: &str, target: u32) -> Self {
        Self {
            id: AgentId::new(name),
            state: AgentState::Created,
            count: 0,
            target,
        }
    }
}

#[async_trait::async_trait]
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
        Ok(Plan::new("increment"))
    }

    async fn execute(&mut self, _plan: Plan) -> Result<ActionResult, anar_agent::AgentError> {
        self.state = AgentState::Executing;
        self.count += 1;
        Ok(ActionResult::success(format!("{}", self.count)))
    }

    async fn reflect(&mut self, _result: ActionResult) -> Result<(), anar_agent::AgentError> {
        if self.count >= self.target {
            self.state = AgentState::Completed;
        } else {
            self.state = AgentState::Running;
        }
        Ok(())
    }

    async fn checkpoint(&mut self) -> Result<(), anar_agent::AgentError> { Ok(()) }

    fn id(&self) -> AgentId { self.id.clone() }
    fn goal(&self) -> Option<&Goal> { None }
    fn set_goal(&mut self, _goal: Goal) {}
    fn is_completed(&self) -> bool { self.state == AgentState::Completed }
    fn state(&self) -> AgentState { self.state }
}
```

### End-to-End Test Pattern

```rust
#[tokio::test]
async fn test_agent_runs_to_completion() {
    // Build runtime
    let mut runtime = AgentRuntime::builder()
        .workers(2)
        .max_agents(10)
        .build()
        .await
        .expect("build");

    // Spawn agent
    let agent = CounterAgent::new("test-agent", 3);
    let agent_id = runtime.spawn_agent(agent).await.expect("spawn");
    assert_eq!(runtime.kernel().agents().count(), 1);

    // Start the runtime loop in background
    runtime.start().expect("start");
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Verify agent completed
    let handle = runtime.kernel().agents().get(&agent_id).unwrap();
    let agent = handle.agent.read().await;
    assert!(agent.is_completed());

    runtime.shutdown().await.expect("shutdown");
}
```

---

## 6. Coding Conventions

### Error Handling

- Use `thiserror` for library error types
- Every crate defines its own error enum
- Kernel errors wrap subsystem errors via `KernelError` variants

```rust
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    #[error("Agent not found: {0}")]
    NotFound(String),
}
```

### Async Conventions

- Use `#[async_trait]` for trait methods that need to be async
- Prefer `tokio::sync::RwLock` over `std::sync::RwLock` in async contexts
- Use `DashMap` for concurrent read-heavy maps
- Use `Arc<RwLock<T>>` for shared mutable state

### Naming Conventions

- Crate names: `anar-<subsystem>` (kebab-case)
- Module names: `<subsystem>.rs` (snake_case)
- Struct names: PascalCase (`AgentScheduler`, `WorkingMemory`)
- Trait names: PascalCase, noun or adjective (`Agent`, `SchedulingPolicy`)
- Enum variants: PascalCase (`AgentState::Running`, `Priority::Critical`)

### Documentation

- Every public item must have a doc comment (`///` or `//!`)
- Module-level docs explain the subsystem's role in the runtime
- Architecture changes must update the relevant doc in `docs/`

---

## 7. Common Tasks

### Running Tests

```bash
# All tests
cargo test

# Specific crate
cargo test -p anar-scheduler

# With output
cargo test -- --nocapture

# Specific test
cargo test test_priority_ordering
```

### Running Examples

```bash
cargo run --example basic_agent
cargo run --example multi_agent
cargo run --example advanced_agent
```

### Checking for Warnings

```bash
cargo clippy -- -D warnings
cargo fmt --check
```

### Viewing Crate Dependency Tree

```bash
cargo tree --prefix depth
cargo tree -p anar-kernel
```

---

## 8. Contribution Workflow

1. Pick an issue from [ROADMAP.md](ROADMAP.md) or the bug list in [ANALYSIS.md](../ANALYSIS.md)
2. Create a feature branch
3. Implement the change
4. Add tests (unit + integration as appropriate)
5. Update documentation if the change affects architecture or public API
6. Run `cargo test && cargo clippy && cargo fmt`
7. Submit a PR with a description referencing the relevant bug/task

### PR Checklist

- [ ] Code compiles (`cargo build`)
- [ ] Tests pass (`cargo test`)
- [ ] No warnings (`cargo clippy`)
- [ ] Formatted (`cargo fmt`)
- [ ] Public API documented
- [ ] Architecture docs updated if applicable
- [ ] Example works if API changed

---

## 9. Debugging Tips

### Enable Tracing

```rust
tracing_subscriber::fmt()
    .with_env_filter("anar=debug")
    .init();
```

Set `RUST_LOG=anar=trace` for maximum detail.

### Inspect Agent State

```rust
let kernel = runtime.kernel();
println!("Agents: {:?}", kernel.agents().agent_ids());
println!("Scheduler queue: {}", kernel.scheduler().queue_length().await);
```

### Trace Event Flow

```rust
let bus = runtime.event_bus();
let mut rx = bus.subscribe("debug".to_string());
tokio::spawn(async move {
    while let Ok(event) = rx.recv().await {
        eprintln!("EVENT: {:?}", event.event);
    }
});
```

---

## 10. Reference: Crate Responsibilities

| Crate | Responsibility | Key Type |
|-------|---------------|----------|
| `anar-runtime` | Public API, builder | `AgentRuntime`, `RuntimeBuilder` |
| `anar-kernel` | Event loop, coordination | `AgentKernel`, `KernelConfig` |
| `anar-agent` | Agent trait, lifecycle | `Agent`, `AgentState`, `LifecycleManager` |
| `anar-scheduler` | Agent scheduling | `AgentScheduler`, `SchedulingPolicy` |
| `anar-memory` | 4-layer memory | `MemorySystem`, `WorkingMemory` |
| `anar-event` | Events + pub/sub | `RuntimeEvent`, `EventBus` |
| `anar-policy` | Rule engine | `PolicyEngine`, `PolicyRule` |
| `anar-identity` | Agent identity | `Identity`, `IdentityStatus` |
| `anar-tool` | Tool interfaces | `Tool`, `ToolRegistry` |
| `anar-workflow` | Graph types | `Workflow`, `WorkflowNode` |
| `anar-workflow-engine` | DAG execution | `WorkflowEngine`, `WorkflowInstance` |
| `anar-communication` | Messaging | `AgentMessage`, `Mailbox` |
| `anar-security` | Sandboxing | `CapabilityToken`, `SandboxConfig` |
| `anar-storage` | Persistence | `Checkpoint`, `Snapshot`, `StorageEngine` |
| `anar-telemetry` | Observability | `AgentSpan`, `DecisionRecord` |

---

*Generated 2026-07-22.*
