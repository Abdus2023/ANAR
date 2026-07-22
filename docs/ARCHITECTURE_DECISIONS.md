# Architecture Decision Records (ADR)

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22

---

## ADR Index

| # | Title | Status | Date |
|---|-------|--------|------|
| ADR-001 | Microkernel Architecture | Accepted | — |
| ADR-002 | Tokio as Implementation Detail, Not Replacement | Accepted | — |
| ADR-003 | 15-Crate Workspace Decomposition | Accepted | — |
| ADR-004 | Agent Trait Design (Cognitive Loop) | Accepted | — |
| ADR-005 | Four-Layer Memory Hierarchy | Accepted | — |
| ADR-006 | Event Bus using tokio::broadcast | Accepted | — |
| ADR-007 | Scheduling Policy as Pluggable Trait | Accepted | — |
| ADR-008 | Policy Engine with Priority-Ordered Rules | Accepted | — |
| ADR-009 | Interface-Only Crates for Future Subsystems | Accepted | — |
| ADR-010 | Single-Threaded Kernel Loop | Accepted (interim) | — |
| ADR-011 | In-Memory Only Storage | Accepted (interim) | — |
| ADR-012 | `Arc<RwLock<Box<dyn Agent>>>` for Agent Storage | Accepted | — |

---

## ADR-001: Microkernel Architecture

### Status
Accepted

### Context
The ANAR runtime must coordinate multiple subsystems (scheduling, memory, policy, events, communication, tools) while maintaining clean boundaries, testability, and the ability to evolve each subsystem independently.

### Decision
Adopt a **microkernel architecture** where the kernel (`anar-kernel`) is a thin coordinator that delegates to subsystem managers. The kernel owns:
- Agent lifecycle (spawn, execute loop)
- Subsystem wiring (scheduler, event bus, memory)
- The main scheduling loop

Each subsystem is a standalone crate with minimal knowledge of others.

### Consequences

**Positive:**
- Clean separation of concerns — each crate can be tested independently
- Subsystems can evolve or be replaced without kernel changes
- Matches OS kernel design patterns (seL4, MINIX)

**Negative:**
- Integration gaps: subsystems exist but aren't wired (policy, tools, communication)
- Coordination overhead: kernel must manually bridge subsystems
- Testing complexity: end-to-end tests must wire all components

### Alternatives Considered
- **Monolithic runtime**: Simpler but harder to evolve; rejected in favor of microkernel
- **Actor-based**: Each subsystem as an actor; rejected as it adds message-passing overhead without clear benefit over direct calls

---

## ADR-002: Tokio as Implementation Detail, Not Replacement

### Status
Accepted

### Context
Existing agent frameworks (LangGraph, CrewAI, AutoGen) "compose" async runtimes. ANAR aims to be a runtime itself. This raises the question: should ANAR replace Tokio or sit on top?

### Decision
**Layer ANAR on top of Tokio, not replace it.** The decomposition is:

```
Agent Scheduler      ← Goal-aware, policy-aware (ANAR)
Workflow Scheduler   ← DAG execution (ANAR)
Tool Scheduler       ← Capability-aware (ANAR)
Future Executor      ← Tokio
OS Reactor           ← epoll/io_uring
```

### Rationale
1. Tokio is battle-tested for async I/O and task scheduling — reinventing it is wasteful
2. ANAR's innovation is cognitive scheduling, not I/O scheduling
3. The `Agent → Workflow → Tool Tasks → Async Futures → Tokio` decomposition cleanly separates concerns
4. Users can bring their own Tokio runtime configuration

### Consequences
- ANAR depends on Tokio as a core dependency
- The `#[tokio::main]` macro is required for examples
- `AgentRuntime::start()` spawns a Tokio task for the kernel loop
- Future: could support alternative executors (Monoio, Glommio) by abstracting the async layer

---

## ADR-003: 15-Crate Workspace Decomposition

### Status
Accepted

### Context
The RESEARCH.md specifies ~12 subsystems. How should they be organized in the Rust workspace?

### Decision
**One crate per subsystem**, totaling 15 crates:

| Crate | Responsibility |
|-------|---------------|
| `anar-runtime` | Entry point, builder, public API |
| `anar-kernel` | Core coordinator, event loop |
| `anar-agent` | Agent trait, lifecycle, registry |
| `anar-scheduler` | Agent scheduling, policies |
| `anar-memory` | 4-layer memory system |
| `anar-event` | Event types, pub/sub bus |
| `anar-policy` | Rule engine, governance |
| `anar-identity` | Persistent identity |
| `anar-tool` | Tool registry, interfaces |
| `anar-workflow` | Workflow graphs, FSMs |
| `anar-workflow-engine` | DAG execution |
| `anar-communication` | Agent messaging, mailboxes |
| `anar-security` | Sandboxing, capabilities |
| `anar-storage` | Checkpoints, snapshots |
| `anar-telemetry` | Traces, metrics, decisions |

### Rationale
- Compile-time isolation: changing one crate doesn't rebuild all
- Clear ownership: each crate has a single responsibility
- Dependency clarity: `Cargo.toml` explicitly shows which crates depend on which
- Matches the RESEARCH.md architecture diagram

### Consequences
- 15 `Cargo.toml` files to maintain
- Some crates are interface-only (`tool`, `communication`, `security`, `storage`, `telemetry`, `workflow`)
- Two workflow crates (`workflow` vs `workflow-engine`) have overlapping scope — potential future merge
- Cross-crate refactoring requires touching multiple files

---

## ADR-004: Agent Trait Design (Cognitive Loop)

### Status
Accepted

### Context
The Agent trait is the fundamental abstraction. It must encode the cognitive loop while remaining implementable by users.

### Decision
The `Agent` trait uses an **async cognitive loop**:

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    async fn initialize(&mut self, ctx: AgentContext);
    async fn observe(&mut self)       -> Observation;
    async fn plan(&mut self)          -> Plan;
    async fn execute(&mut self, plan) -> ActionResult;
    async fn reflect(&mut self, result);
    async fn checkpoint(&mut self);
    // + id(), goal(), set_goal(), is_completed(), state(), yield_point()
}
```

### Rationale
1. `Observe → Plan → Execute → Reflect → Checkpoint` maps to cognitive science models of agent reasoning
2. Each step is `async` to allow I/O (LLM calls, tool invocations, DB queries)
3. `&mut self` gives the agent exclusive access to its state during execution
4. The `AgentContext` provides access to runtime services (events, memory, tools)
5. `AgentYield` enum enables cooperative multitasking (future: NeedTool, Waiting, Blocked)
6. `is_completed()` and `state()` enable the kernel to manage lifecycle without knowing agent internals

### Consequences
- Agents are `Box<dyn Agent>` stored behind `Arc<RwLock<>>` — dynamic dispatch overhead
- The sequential nature of each step prevents intra-agent parallelism
- `#[async_trait]` adds boxing overhead for each method call
- `Send + Sync` requirement ensures agents work across threads

### Alternatives Considered
- **Pull-based polling** (like `Future::poll`): Rejected — agents are autonomous, not poll-driven
- **Actor model** (message-passing): Rejected — adds complexity without clear benefit for the cognitive loop
- **Generator-based** (coroutines): Rejected — unstable Rust feature; `async` is the stable alternative

---

## ADR-005: Four-Layer Memory Hierarchy

### Status
Accepted

### Context
The RESEARCH.md specifies up to 6 memory layers (Working, Session, Episodic, Semantic, Procedural, Archive). How many should be implemented in v0.1?

### Decision
Implement **four layers** with distinct access patterns:

| Layer | Latency Target | Persistence | Eviction |
|-------|---------------|-------------|----------|
| Working Memory | ~1 μs | Volatile | FIFO |
| Session Memory | ~100 μs | Session-scoped | FIFO (message limit) |
| Episodic Memory | ~1 ms | Persistent* | Importance-based |
| Semantic Memory | ~10 ms | Persistent* | Manual |

### Rationale
1. These four cover the key cognitive functions: reasoning context, conversation state, experience, and knowledge
2. Procedural memory (skills) requires a fundamentally different storage model (executable code) — deferred
3. Archive memory is a storage backend concern, not a distinct cognitive layer
4. Each layer has a distinct eviction policy matching its cognitive role

### Consequences
- All four layers are currently in-memory (*persistent only within process lifetime)
- `MemorySystem` unifies them but the kernel uses bare `WorkingMemory` and `EpisodicMemory` instead (inconsistency)
- No vector embeddings or semantic search — "search" is case-insensitive substring matching
- `EpisodicMemory::forget_below()` is O(n) per call
- Semantic consolidation is simple subject-grouping, not true cognitive consolidation

---

## ADR-006: Event Bus using tokio::broadcast

### Status
Accepted

### Context
The runtime needs a pub/sub event system for observability, cross-agent communication, and future event sourcing.

### Decision
Use **`tokio::sync::broadcast`** as the event bus transport, wrapped in `EventBus` with subscriber tracking via `DashMap`.

### Rationale
- `broadcast` provides efficient fan-out: one send reaches all receivers
- Bounded channel prevents unbounded memory growth
- `DashMap` for subscriber registry is lock-free for reads
- `EventFilter` provides per-subscriber filtering (by agent ID, event type)

### Consequences
- `broadcast::Sender::send()` returns `Err` when there are **zero active receivers** → **Bug B1**: publish fails before anyone subscribes
- Slow subscribers are dropped (lag policy), not backpressured — acceptable for observability
- Event-type filtering is broken (B3): uses `Discriminant` debug output instead of event type name
- No event persistence or replay — events are fire-and-forget

### Alternatives Considered
- **`tokio::sync::mpsc`**: Point-to-point only; rejected for pub/sub use case
- **Custom ring buffer**: Higher performance but more code; deferred to later optimization
- **NATS/Redis**: External dependency; rejected for embedded runtime

---

## ADR-007: Scheduling Policy as Pluggable Trait

### Status
Accepted (design) / Not Wired (implementation)

### Context
The RESEARCH.md specifies 10+ scheduling policies (Round Robin, Priority, Deadline, Cost-Aware, Token-Aware, etc.). How should they be implemented?

### Decision
Use a **`SchedulingPolicy` trait** with three methods:

```rust
#[async_trait]
pub trait SchedulingPolicy: Send + Sync {
    async fn should_schedule(&self, agent: &ScheduledAgent) -> bool;
    async fn compute_priority(&self, agent: &ScheduledAgent) -> i32;
    async fn check_budget(&self, agent: &ScheduledAgent) -> bool;
    fn name(&self) -> &str;
}
```

Seven concrete policies: Default, Priority, Fair, CostAware, TokenAware, Deadline, Composite.

### Rationale
- Trait-based design allows users to implement custom policies
- `CompositePolicy` enables combining policies (AND for `should_schedule`, average for priority)
- `Arc<dyn SchedulingPolicy>` stored in `AgentScheduler` enables runtime policy switching

### Consequences
- **Critical gap (B2): The trait is never called by `AgentScheduler`.** `submit()` and `yield_agent()` use hardcoded priority maps instead.
- Methods are `async` but implementations rarely need it — adds unnecessary boxing
- `compute_priority` returns `i32` but `ScheduledAgent.score` is `f64` — lossy conversion
- Priority scales are inconsistent across `submit()` (1000/500/100/10) vs `PriorityPolicy` (10000/1000/100/10)

---

## ADR-008: Policy Engine with Priority-Ordered Rules

### Status
Accepted (design) / Not Integrated (implementation)

### Context
Autonomous agents need governance: authorization, risk assessment, compliance. How should policies be expressed and evaluated?

### Decision
A **rule-based engine** with:
- Priority-ordered rules (higher priority evaluated first, first match wins)
- Compound conditions: `All`, `Any`, `Not`
- Effects: `Allow`, `Deny`, `RequireApproval`, `Modify`, `Log`
- Risk levels: `Low`, `Medium`, `High`, `Critical`
- Decision caching with configurable TTL

Default: `Allow` unless a rule matches. `Deny` overrides `Allow`.

### Rationale
- Priority ordering enables layered governance: organization policy > runtime policy > agent policy
- Compound conditions enable expressive rules without a DSL
- Caching prevents redundant policy evaluation on repeated actions
- Matches the RESEARCH.md policy hierarchy model

### Consequences
- PolicyEngine is fully implemented and tested in isolation
- **Not integrated into the kernel (P0 gap):** `execute_agent()` never calls `policy.evaluate()`
- Cache key uses debug format — doesn't include risk or context fields (collision risk)
- `chrono::Duration::from_std().unwrap()` can panic if TTL is out of range
- No policy-as-code compilation (deferred)

---

## ADR-009: Interface-Only Crates for Future Subsystems

### Status
Accepted

### Context
Six subsystems (tool, communication, security, storage, telemetry, workflow) are specified in RESEARCH.md but not essential for v0.1 core loop.

### Decision
**Define rich type systems and traits** but defer concrete implementations. These crates serve as:
1. **Specification**: The type definitions encode the intended architecture
2. **Stubs for integration**: Other crates can depend on these types without waiting for implementations
3. **Parallelizable work**: Different contributors can implement different subsystems

### Consequences
- 6 crates with 718 total LOC that define types but have no executable logic
- `AgentContext` has placeholder handles (`MemoryHandle`, `ToolHandle`) that are structs with only an `AgentId`
- Users who explore the codebase may expect functional tool/communication/security systems
- Future implementation is clearly scoped by the existing type definitions

---

## ADR-010: Single-Threaded Kernel Loop

### Status
Accepted (interim — will change)

### Context
The current kernel loop is sequential: dequeue one agent, execute one cognitive step, requeue.

### Decision
**Start with a single-threaded sequential loop** and defer concurrent execution.

```rust
loop {
    if let Some(scheduled) = self.scheduler.schedule_next().await {
        self.execute_agent(&scheduled.agent_id).await;
    }
}
```

### Rationale
1. Simplifies initial implementation and debugging
2. Avoids concurrency bugs while core abstractions are stabilizing
3. `AgentYield` and `max_concurrent` are designed but not yet wired

### Consequences
- **Bug B5**: No real concurrency — agents run one at a time
- `max_concurrent_agents` field is stored but unused
- `execute_agent` holds `agent.write().await` across the entire cognitive step, blocking other access
- Future: spawn a Tokio task per scheduled agent, bounded by a semaphore of `max_concurrent`

---

## ADR-011: In-Memory Only Storage

### Status
Accepted (interim — will change)

### Context
RESEARCH.md specifies multiple storage backends (SQLite, redb, RocksDB, LanceDB, PostgreSQL). The v0.1 prototype needs to demonstrate the architecture without storage complexity.

### Decision
**All state is in-process and volatile.** No persistence to disk.

### Consequences
- All memory layers use `HashMap`/`VecDeque` behind `Arc<RwLock<>>`
- Agent state is lost on process restart
- Event sourcing (`State_t = Replay(Events₀...ₜ)`) is not implemented
- Checkpoints and snapshots are defined as types but never saved
- `StorageEngine` trait exists but has no implementation
- Future: add SQLite backend for development; RocksDB/LanceDB for production

---

## ADR-012: `Arc<RwLock<Box<dyn Agent>>>` for Agent Storage

### Status
Accepted

### Context
Agents need to be stored in the registry, accessed by the kernel loop, and potentially accessed by other subsystems. They must be `Send + Sync`.

### Decision
Store agents as `Arc<RwLock<Box<dyn Agent>>>` in the `AgentRegistry`.

```rust
pub struct AgentHandle {
    pub id: AgentId,
    pub state: Arc<RwLock<AgentState>>,
    pub agent: Arc<RwLock<Box<dyn Agent>>>,
}
```

### Rationale
- `Arc` enables shared ownership between registry and kernel
- `RwLock` allows concurrent reads (e.g., status queries) with exclusive writes (execution)
- `Box<dyn Agent>` enables heterogeneous agent types in the same registry
- `tokio::sync::RwLock` is used for async lock acquisition (not blocking OS threads)

### Consequences
- Dynamic dispatch overhead on every Agent trait method call
- The write lock is held across the entire cognitive step — prevents concurrent access
- `AgentHandle.state` is a separate `Arc<RwLock<AgentState>>` that is never updated (B8)
- The manual `AgentHandle { ... }` reconstruction in `AgentRegistry::get()` is brittle

---

## Decision Log Summary

| Decision | Rationale | Risk | Mitigation |
|----------|-----------|------|------------|
| Microkernel | Clean boundaries, testability | Integration gaps | P2: wire all subsystems |
| Tokio layering | Don't reinvent I/O | Coupling to Tokio | Abstract async layer later |
| 15 crates | One per subsystem | Maintenance overhead | Merge overlapping crates (P3) |
| Cognitive loop trait | Maps to agent reasoning | Sequential execution | Concurrent execution (P1) |
| 4 memory layers | Covers core cognitive needs | No persistence | Add SQLite backend (P2) |
| broadcast event bus | Efficient fan-out | Zero-subscriber failure | Fix B1 (P0) |
| Pluggable policies | Extensibility | Never wired (B2) | Wire policies (P1) |
| Rule-based policy | Expressive governance | Not enforced | Integrate into kernel (P3) |
| Interface-only crates | Scope v0.1 | User confusion | Document status clearly |
| Sequential loop | Simplicity | No concurrency (B5) | Add semaphore (P1) |
| In-memory storage | Simplicity | No durability | Add backends (P2) |
| Arc<RwLock<Box<dyn Agent>> | Heterogeneous registry | Dynamic dispatch cost | Acceptable for v0.1 |

---

*Generated 2026-07-22 from source inspection and RESEARCH.md.*
