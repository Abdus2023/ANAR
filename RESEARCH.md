# ANAR: An Agentic-Native Async Runtime in Rust

## Formal and Technical Specification: Architecture, Sub-Systems, and Components

---

## Abstract

This document specifies **ANAR (Agentic-Native Async Runtime)** — a new class of execution environment for Rust in which the **agent** (a stateful, goal-directed, persistent, communicating, governed entity) is the primary scheduling unit. Unlike existing async runtimes (Tokio, async-std, smol, Glommio, Monoio, Embassy) which schedule **futures** (asynchronous computations), ANAR schedules **cognitive processes** — autonomous entities with memory, planning capabilities, tool access, policy constraints, and persistent identity.

ANAR does not replace Tokio. It **extends** it into an **Agent Operating Environment** where scheduling decisions incorporate goals, resource budgets, policy constraints, and long-lived state alongside traditional concerns such as I/O readiness and cooperative task execution.

**The fundamental abstraction changes from `Future` to `Agent = Stateful + Goal-directed + Persistent + Communicating + Governed`.**

---

## Table of Contents

- [Part I — Foundations](#part-i--foundations)
- [Part II — Runtime Architecture](#part-ii--runtime-architecture)
- [Part III — Kernel](#part-iii--kernel)
- [Part IV — Runtime Components](#part-iv--runtime-components)
- [Part V — Agent Structure](#part-v--agent-structure)
- [Part VI — Scheduling](#part-vi--scheduling)
- [Part VII — Memory Subsystem](#part-vii--memory-subsystem)
- [Part VIII — Tool Runtime](#part-viii--tool-runtime)
- [Part IX — Workflow Engine](#part-ix--workflow-engine)
- [Part X — Event Bus](#part-x--event-bus)
- [Part XI — Communication](#part-xi--communication)
- [Part XII — Policy Engine](#part-xii--policy-engine)
- [Part XIII — Observability](#part-xiii--observability)
- [Part XIV — Storage](#part-xiv--storage)
- [Part XV–XVI — Finite State Machines](#part-xvxvi--finite-state-machines)
- [Part XVII — Rust Workspace](#part-xvii--rust-workspace)
- [Part XVIII — Async Core](#part-xviii--async-core)
- [Part XIX — Code Walkthrough](#part-xix--code-walkthrough)
- [Part XX — Formal Verification](#part-xx--formal-verification)
- [Part XXI — Theoretical Foundation](#part-xxi--theoretical-foundation)
- [Part XXII — Agent Execution Model](#part-xxii--agent-execution-model-aem)
- [Part XXIII — Agentic Computing Model](#part-xxiii--agentic-computing-model-acm)
- [Part XXIV — Cognitive Process](#part-xxiv--cognitive-process-cp)
- [Part XXV — Agent Kernel Architecture](#part-xxv--agent-kernel-architecture-aka)
- [Part XXVI–XL — Distributed and OS-Level Subsystems](#part-xxvixl--distributed-and-os-level-subsystems)
- [Part XLI–LXV — Implementation Specification](#part-xlixlv--implementation-specification)

---

## Part I — Foundations

### 1. Motivation

#### Why Async Runtimes Are Task-Centric

Existing Rust async runtimes schedule **computations**:

| Runtime   | Scheduling Unit | Primary Concern         |
|-----------|----------------|------------------------|
| Tokio     | `Future`       | I/O throughput          |
| async-std | `Future`       | API ergonomics          |
| smol      | `Future`       | Minimalism              |
| Glommio   | `Future`       | Thread-per-core         |
| Monoio    | `Future`       | io_uring optimization   |
| Embassy   | `Future`       | Embedded no-std         |

All share the same model: `Executor → spawn(Future) → poll() → wake()`.

#### Why AI Agents Require Additional Runtime Primitives

AI agents are not computations. They are **autonomous entities** that require:

1. **Agent Lifecycle** — Creation, initialization, execution, suspension, recovery, termination
2. **Long-Lived State** — Existence spanning hours, days, or months
3. **Persistent Memory** — Experience, knowledge, skills that survive restarts
4. **Tool Execution** — Governed access to external capabilities
5. **Multi-Agent Communication** — Coordination, delegation, negotiation
6. **Goal-Directed Behavior** — Planning, reasoning, reflection loops
7. **Policy Governance** — Authorization, risk assessment, compliance
8. **Identity Continuity** — Persistent self across executions and migrations

#### The Execution Model Gap

```
Today's async runtimes:
  Executor : Future → Completion

Today's agent frameworks:
  Framework : WorkflowNode → Output

What's needed:
  Runtime : Agent → GoalState
```

Current frameworks (LangGraph, CrewAI, AutoGen, OpenAI Agents, Mastra) **compose** runtimes. They are **not** runtimes themselves. ANAR fills this gap.

### 2. Formal Definitions

| Term          | Definition                                                                 |
|---------------|---------------------------------------------------------------------------|
| **Agent**     | Autonomous computational entity with identity, goals, memory, and tools   |
| **Skill**     | Learned capability acquired through experience                             |
| **Capability**| Declared ability to perform specific actions                              |
| **Tool**      | Governed external capability managed by the runtime                       |
| **Workflow**  | Directed graph of execution steps toward a goal                           |
| **Plan**      | Generated sequence of actions to achieve a goal                           |
| **Goal**      | Desired state or outcome an agent pursues                                 |
| **Context**   | Current reasoning state including working memory and environment          |
| **Session**   | Bounded interaction period with associated state                          |
| **Observation**| Information gathered from the environment                                |
| **Action**    | Effectful operation performed by an agent                                 |
| **Event**     | Immutable record of a state transition                                    |
| **Memory**    | Persistent cognitive state across execution time                          |
| **Policy**    | Governance rule constraining agent behavior                               |
| **Runtime**   | Execution environment managing agent lifecycle and resources              |

---

## Part II — Runtime Architecture

### Overall Architecture

```
                        User / API
                            │
                  HTTP / CLI / MCP / A2A
                            │
                ┌───────────▼───────────┐
                │    Gateway Layer       │
                └───────────┬───────────┘
                            │
                ┌───────────▼───────────┐
                │  Agent Runtime Kernel  │
                └───────────┬───────────┘
                            │
            ┌───────────────┼───────────────┐
            │               │               │
        Scheduler     Memory Engine   Policy Engine
            │               │               │
            ├───────────────┼───────────────┤
            │               │               │
       Tool Runtime    Event Bus     Communication
            │               │               │
            └───────────────┼───────────────┘
                            │
               Async Runtime Core (Tokio)
                            │
              epoll / io_uring / kqueue
                            │
                            OS
```

### Five-Layer Architecture

```
User API
──────────────────────────────────────
          Gateway Layer
──────────────────────────────────────
        Agent Runtime API
──────────────────────────────────────
          Agent Kernel
──────────────────────────────────────
  Agent Scheduler    Workflow Scheduler
  Tool Scheduler     Memory Manager
  Policy Engine      Event Bus
  Identity           Networking
──────────────────────────────────────
     Async Execution Layer
──────────────────────────────────────
   Tokio / Monoio / Glommio
──────────────────────────────────────
   epoll / io_uring / kqueue
──────────────────────────────────────
          Linux
```

**Key Insight**: The runtime does **not replace Tokio**. Tokio becomes an implementation detail.

---

## Part III — Kernel

### Kernel Responsibilities

| Traditional Runtime | Agent Runtime                    |
|--------------------|----------------------------------|
| `spawn()`          | Create Agent                     |
| `wake()`           | Assign Goal                      |
| `park()`           | Schedule Planning                |
| `poll()`           | Execute Tools                    |
| `join()`           | Persist Memory                   |
| —                  | Checkpoint                       |
| —                  | Policy Validation                |
| —                  | Communication                    |
| —                  | Recovery                         |
| —                  | Reflection                       |
| —                  | Termination                      |

### Core Modules

```
kernel/
├── runtime.rs          # Runtime coordinator
├── builder.rs          # Builder pattern
├── agent/              # Agent lifecycle
├── scheduler/          # Agent scheduling
├── memory/             # Memory management
├── tools/              # Tool coordination
├── workflow/           # Workflow orchestration
├── event/              # Event processing
├── telemetry/          # Observability
├── policy/             # Policy enforcement
├── identity/           # Identity management
├── config/             # Configuration
├── storage/            # Persistence
├── network/            # Networking
└── security/           # Security enforcement
```

---

## Part IV — Runtime Components

Instead of scheduling only `Future`:

```rust
// Traditional
Future { Ready, Pending }
```

We schedule:

```rust
// Agent Runtime
Agent {
    Goal,
    Plan,
    Memory,
    Tools,
    Model,
    Policy,
    Workflow,
    Context,
    Mailbox,
    EventQueue,
}
```

---

## Part V — Agent Structure

```
Agent
├── Identity            # Persistent identification
├── Metadata            # Name, version, owner
├── Goal                # Current objective
├── Context             # Reasoning state
├── Planner             # Plan generation
├── Executor            # Action execution
├── Tool Manager        # Tool access
├── Memory Manager      # Memory operations
├── Skill Registry      # Learned capabilities
├── Workflow Engine     # Execution graphs
├── Event Queue         # Pending events
├── Mailbox             # Incoming messages
├── Telemetry           # Observability state
└── Policy              # Governance constraints
```

### Agent Trait

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    async fn initialize(&mut self, ctx: AgentContext);
    async fn observe(&mut self) -> Observation;
    async fn plan(&mut self) -> Plan;
    async fn execute(&mut self, plan: Plan) -> ActionResult;
    async fn reflect(&mut self, result: ActionResult);
    async fn checkpoint(&mut self);
    fn id(&self) -> AgentId;
    fn goal(&self) -> Option<&Goal>;
    fn set_goal(&mut self, goal: Goal);
    fn is_completed(&self) -> bool;
    fn state(&self) -> AgentState;
}
```

---

## Part VI — Scheduling

### The Core Innovation

Instead of a `Task Scheduler`, we have an `Agent Scheduler`.

#### Scheduling Units (Hierarchical)

```
Level 0: Future
Level 1: Task
Level 2: Tool Invocation
Level 3: Workflow Node
Level 4: Agent           ← Primary unit
Level 5: Agent Population
```

#### Scheduling Policies

| Policy          | Description                           |
|-----------------|---------------------------------------|
| Round Robin     | Fair execution                        |
| Priority        | Urgent agents first                   |
| Deadline (EDF)  | Real-time workflows                   |
| Cost-aware      | Minimize API spend                    |
| Token-aware     | Respect LLM budgets                   |
| Memory-aware    | Favor locality (cognitive NUMA)       |
| Context-aware   | Minimize context reconstruction       |
| Goal-aware      | Prioritize high-value goals           |
| SLA-aware       | Meet latency objectives               |
| Fair (Aging)    | Prevent starvation                    |

### Scheduling Score

```
Score(A) = W_p·Priority + W_u·Urgency + W_d·DeadlinePressure
         - W_c·Cost - W_r·Risk + W_a·Aging
```

### Cognitive Scheduling

Traditional schedulers ask: *"Which task should run?"*

Agent schedulers ask: *"Which agent should think next?"*

Factors include:
- Goal urgency
- Recent observations
- Pending messages
- Available tools
- Remaining budget
- Policy constraints
- Expected information gain
- Model availability
- Checkpoint age

---

## Part VII — Memory Subsystem

### Memory Hierarchy (Cognitive Cache)

```
Layer        Latency     Persistence    Eviction
─────────────────────────────────────────────────
Working      ~1 μs       Volatile       LRU
Session      ~100 μs     Session        Importance decay
Episodic     ~1 ms       Persistent     Consolidation
Semantic     ~10 ms      Persistent     Relevance
Knowledge    ~100 ms     Persistent     Versioning
Archive      ~1 s        Immutable      Never
```

### Memory Types

| Type         | Purpose                    | Analogy          |
|-------------|---------------------------|------------------|
| Working     | Active reasoning context   | CPU registers    |
| Session     | Conversation state         | L2 cache         |
| Episodic    | Experiences and events     | Autobiographical |
| Semantic    | Facts and knowledge        | Encyclopedia     |
| Procedural  | Skills and procedures      | Muscle memory    |
| Archive     | Immutable history          | Database backup  |

### Storage Backends

- **SQLite** — Development, single-node
- **redb** — Embedded, high-performance
- **RocksDB** — Production, large-scale
- **LanceDB/pgvector** — Vector search
- **PostgreSQL** — Enterprise deployments

### Memory Operations

```rust
trait MemoryEngine: Send + Sync {
    async fn store(&self, memory: MemoryEntry) -> Result<()>;
    async fn recall(&self, query: Query) -> Vec<MemoryEntry>;
    async fn consolidate(&self) -> Result<()>;
    async fn forget(&self, policy: RetentionPolicy) -> Result<()>;
    async fn snapshot(&self) -> MemorySnapshot;
    async fn restore(&self, snapshot: MemorySnapshot) -> Result<()>;
}
```

### Memory Invariants

1. Working memory is agent-local (never directly shared)
2. Episodic memory is append-only
3. Semantic memory is derived, not authoritative
4. Checkpoints provide atomic recovery boundaries
5. Memory has provenance (source, time, confidence)
6. Memory growth remains bounded through forgetting

---

## Part VIII — Tool Runtime

### Tool Lifecycle

```
Discover → Register → Validate → Authorize → Load →
Sandbox → Execute → Observe → Update → Unload → Archive
```

### Execution Domains

| Domain          | Isolation        | Performance   |
|----------------|-----------------|---------------|
| Native Rust    | Process         | Maximum       |
| WASM           | Memory sandbox  | High          |
| Python         | Container       | Medium        |
| JavaScript     | Container       | Medium        |
| MCP (Remote)   | Network         | Network-bound |
| HTTP (Remote)  | Network         | Network-bound |

### Tool Security Model

```
Allow = Identity + Capability + Policy + Context + Risk
```

### Tool Composition Graphs

```
Search Tool → Parser Tool → Analyzer Tool → Report Tool
```

Represented as `T = (V, E)` where V = tools, E = data flow.

---

## Part IX — Workflow Engine

### Workflow FSM

```
Created → Planning → Reasoning → Tool Selection →
Tool Execution → Observation → Memory Update →
Reflection → Decision → Completed
```

### Workflow as Directed Graph

```
W = (V, E)
```

Supports:
- FSMs (finite state machines)
- DAGs (directed acyclic graphs)
- Loops (iterative refinement)
- Conditional branches
- Parallel execution
- Hierarchical workflows

### Durable Execution

Key property: workflow state survives process failure.

```
Day 1: Research Started
Day 2: Runtime Restarted
Day 3: Continue From Checkpoint
```

---

## Part X — Event Bus

### Event Types

```rust
enum RuntimeEvent {
    AgentCreated, AgentStarted, AgentCompleted, AgentFailed,
    GoalAssigned, GoalCompleted,
    ToolInvoked, ToolCompleted, ToolFailed,
    MemoryStored, MemoryRetrieved,
    WorkflowStarted, WorkflowCompleted,
    PolicyDecision, PolicyViolation,
    RuntimeStarted, RuntimeStopping,
    Custom { event_type, payload },
}
```

### Architecture

```
Publisher → Event Bus → Subscribers
```

### Guarantees

- Events are immutable once published
- Ordered delivery within a workflow
- Observable by telemetry subsystem
- Replayable for debugging

---

## Part XI — Communication

### Protocol Stack

```
Application Layer    → Agent Intent Protocol
Conversation Layer   → Session Management
Protocol Layer       → MCP / A2A / JSON-RPC
Transport Layer      → QUIC / HTTP/3 / gRPC / WebSocket
Network Layer        → TCP/IP
```

### Message Envelope

```rust
struct AgentMessage {
    id: MessageId,
    sender: AgentId,
    receiver: MessageDestination,
    intent: MessageIntent,
    payload: Value,
    priority: Priority,
    policy: PolicyContext,
    timestamp: Timestamp,
}
```

### Communication Patterns

- Request/Response
- Publish/Subscribe
- Delegation
- Negotiation
- Collaboration
- Broadcast

---

## Part XII — Policy Engine

### Policy Decision

```
Decision = f(Identity, Capability, Context, Intent, Risk, Policy)
Output: {Allow, Deny, Delegate, RequireApproval, Modify}
```

### Policy Layers

```
Organization Policy
    ↓
Runtime Policy
    ↓
Agent Policy
    ↓
Workflow Policy
    ↓
Tool Policy
    ↓
Action Policy
```

### Conflict Resolution

```
EffectivePolicy = Intersection(P₁, P₂, ..., Pₙ)
DENY overrides ALLOW
```

### Risk Engine

```
Risk = Impact × Probability × Exposure
```

---

## Part XIII — Observability

### Four Pillars

```
Logs + Metrics + Traces + Decision History
```

### Agent Trace Model

```
Goal Received → Context Loaded → Memory Retrieved →
Plan Generated → Tool Selected → Policy Checked →
Tool Executed → Observation Received → Reflection →
Decision → Completion
```

### Decision Tracing

Every decision records:
- Goal context
- Available options
- Selected action
- Policy constraints
- Confidence level
- Outcome and feedback

### Cost Telemetry

```
Cost = Tokens + Compute + Tools + Storage + Communication
```

---

## Part XIV — Storage

### Storage Objects

| Object       | Purpose                  | Consistency    |
|-------------|--------------------------|----------------|
| Checkpoint  | Executable state         | Strong         |
| Event Store | History/replay           | Append-only    |
| Memory      | Knowledge persistence    | Eventual       |
| Artifact    | Generated outputs        | Immutable      |
| Snapshot    | Recovery acceleration    | Strong         |

### Event Sourcing

```
State_t = Replay(Events₀...ₜ)
```

### Recovery

```
Checkpoint → Restore Memory → Restore Workflow →
Replay Events → Resume Scheduler
```

---

## Part XV–XVI — Finite State Machines

### Runtime FSM

```
Boot → Initialize → Discover Services → Load Configuration →
Initialize Storage → Initialize Scheduler → Accept Agents →
Running → Graceful Shutdown → Stopped
```

### Agent FSM

```
Created → Initialized → Idle → Goal Assigned →
Planning → Executing → Waiting → Recovering →
Reflecting → Completed → Archived
```

### Workflow FSM

```
Created → Planning → Running → Waiting →
Suspended → Recovering → Completed → Archived
```

---

## Part XVII — Rust Workspace

```
agent-runtime/
├── Cargo.toml
├── crates/
│   ├── runtime/        # Entry point and builder
│   ├── kernel/         # Core kernel coordination
│   ├── agent/          # Agent trait and lifecycle
│   ├── scheduler/      # Agent-level scheduling
│   ├── workflow/       # Workflow DAGs and FSMs
│   ├── workflow-engine/ # Execution engine
│   ├── memory/         # Multi-layer memory
│   ├── tool/           # Tool runtime and sandboxing
│   ├── policy/         # Governance engine
│   ├── storage/        # Persistence layer
│   ├── telemetry/      # Observability
│   ├── identity/       # Agent identity
│   ├── security/       # Sandboxing and isolation
│   ├── communication/  # Agent messaging
│   ├── event/          # Event bus
│   ├── gateway/        # API gateway
│   ├── sdk/            # User SDK
│   └── macros/         # Procedural macros
├── examples/
├── tests/
├── benches/
├── fuzz/
├── docs/
└── specs/
```

---

## Part XVIII — Async Core

### Reused Rust Primitives

- `Future` — Async computation
- `Poll` — Readiness checking
- `Context` — Task context
- `Waker` — Wake notification
- `Pin` — Pinning guarantees
- `JoinHandle` — Task handles

### Agent-Specific Primitives

```rust
trait Agent {
    async fn initialize(&mut self);
    async fn observe(&mut self) -> Observation;
    async fn plan(&mut self) -> Plan;
    async fn execute(&mut self, plan: Plan) -> ActionResult;
    async fn reflect(&mut self, result: ActionResult);
    async fn checkpoint(&mut self);
}
```

### Execution Hierarchy

```
Agent → Workflow → Tool Tasks → Async Futures → Tokio Executor
```

---

## Part XIX — Code Walkthrough

### Incremental Build Order

1. **Minimal executor** — Event loop with agent polling
2. **Runtime** — Builder pattern, configuration
3. **Agent abstraction** — Trait with lifecycle methods
4. **Agent scheduler** — Priority queue with aging
5. **Event bus** — Broadcast channels with filtering
6. **Tool runtime** — Registry, discovery, execution
7. **Memory engine** — Working, episodic, semantic layers
8. **Workflow engine** — DAG execution with retries
9. **Policy engine** — Rule evaluation with risk
10. **Multi-agent runtime** — Communication and coordination
11. **Distributed runtime** — Placement and migration
12. **Cluster runtime** — Consensus and federation

---

## Part XX — Formal Verification

### Tools and Techniques

| Tool       | Purpose                                    |
|-----------|--------------------------------------------|
| Loom      | Concurrency interleavings, scheduler       |
| Miri      | Undefined behavior detection               |
| Proptest  | State-machine and API invariants            |
| cargo-fuzz| Parser, protocol, event-bus robustness     |
| TLA+      | Scheduling, checkpoint recovery            |
| PlusCal   | Distributed coordination specifications    |

### Properties to Verify

1. **Safety**: No agent executes without policy authorization
2. **Liveness**: Every submitted agent eventually executes
3. **Fairness**: No agent permanently starves
4. **Recovery**: Checkpoint + replay = deterministic restoration
5. **Isolation**: Agent working memory is never shared without permission

---

## Part XXI — Theoretical Foundation

### Agent Execution Model (AEM)

```
Executor : Future → Completion     (Traditional)
Runtime  : Agent  → GoalState      (Agent-native)
```

Where:

```
Agent = ⟨Identity, Goal, Memory, Policy, Planner, Executor, Communication, Observability⟩
```

### Runtime Semantics

```
loop {
    observe()
    plan()
    schedule()
    execute()
    reflect()
    checkpoint()
}
```

`poll()` still exists — but only inside the async execution layer.

---

## Part XXII — Agent Execution Model (AEM)

| Runtime     | Execution Unit |
|------------|----------------|
| Linux      | Process        |
| JVM        | Thread         |
| Erlang BEAM| Process        |
| Tokio      | Future         |
| Kubernetes | Pod            |
| **ANAR**   | **Agent**      |

### Execution Hierarchy

```
Goal
  ↓
Plan
  ↓
Workflow
  ↓
Action
  ↓
Tool Invocation
  ↓
Async Future
  ↓
OS Event
```

### Multi-Layer Execution Stack

```
Application Layer
──────────────────────────────────────
  Business Logic
──────────────────────────────────────
Agent Layer          (Goal, Planner, Memory, Reflection)
──────────────────────────────────────
Workflow Layer       (FSM, DAG, Execution Graph)
──────────────────────────────────────
Action Layer         (Tool, Message, Computation)
──────────────────────────────────────
Async Layer          (Future, Task, JoinHandle)
──────────────────────────────────────
Reactor Layer        (epoll, kqueue, io_uring)
──────────────────────────────────────
Kernel
```

---

## Part XXIII — Agentic Computing Model (ACM)

### Historical Progression

| Era      | Primary Unit | Runtime              |
|---------|-------------|----------------------|
| 1960s   | Batch Job   | Batch Monitor        |
| 1970s   | Process     | Unix                 |
| 1980s   | Thread      | Mach, Solaris        |
| 1990s   | Object      | JVM, CLR             |
| 2000s   | Actor       | Erlang BEAM          |
| 2010s   | Future      | Tokio, async-std     |
| 2020s   | Container   | Kubernetes           |
| **2030s** | **Agent** | **ANAR**             |

### Agent Transition Function

```
A_{t+1} = δ(A_t, O_t, R_t, P_t)
```

Where O = observations, R = resources, P = policies.

### Runtime as Labeled Transition System

```
RT = (S, Σ, δ, s₀)
```

---

## Part XXIV — Cognitive Process (CP)

From Process to Cognitive Process:

```
Process = {Executable, Address Space, Threads, Heap, Stack, Registers}
Cognitive Process = {Identity, Goal, Working Memory, Planner, Reasoner,
                     Workflow, Tools, Policy, Knowledge, Communication}
```

A process is **instruction-centric**. A cognitive process is **goal-centric**.

---

## Part XXV — Agent Kernel Architecture (AKA)

```
User SDK
──────────────────────────────────────
Runtime API / ABI
══════════════════════════════════════
            Agent Kernel
══════════════════════════════════════
Lifecycle Manager | Scheduler | Capability Manager
Memory Manager    | Checkpoint Manager | Recovery Manager
IPC Manager       | Identity Manager   | Resource Manager
Namespace Manager | Telemetry Manager
══════════════════════════════════════
      Runtime Services (User Space)
══════════════════════════════════════
Planner Service  | Tool Service     | Model Runtime
Storage Runtime  | Communication    | Workflow Service
══════════════════════════════════════
Tokio / Monoio / Glommio
══════════════════════════════════════
OS
```

**Key Principle**: Planners and LLMs are **user-space services**. The kernel owns only deterministic behavior.

### Kernel Design Principles

1. **Deterministic** — Reproducible behavior
2. **Observable** — Every state change emits events
3. **Recoverable** — Checkpoint + replay
4. **Composable** — Clean interfaces between managers
5. **Formally Specifiable** — State machine model

### Kernel Invariants

1. Every Agent ID is globally unique within its namespace
2. Working memory is isolated between agents
3. Checkpoints are immutable once committed
4. No side effect occurs before policy evaluation
5. Every policy decision is auditable
6. Recovery either completes or rolls back completely
7. Messages are immutable after publication

---

## Part XXVI–XL — Distributed and OS-Level Subsystems

### Agent Memory Operating System (AMOS)

Memory as a runtime resource with allocation, lifecycle, consistency, indexing, retrieval, consolidation, forgetting, replication, and governance.

### Agent Tool Operating System (ATOS)

Tools as governed runtime capabilities (not mere function calls):
- Discovery, registration, validation
- Sandbox execution (WASM, containers, microVMs)
- Capability binding and enforcement
- Tool composition graphs
- Supply chain security

### Agent Communication Operating System (ACOS)

Communication of intent, context, capability, and commitments:
- Agent mailboxes with persistence
- Protocol stack (intent → context → identity → policy → routing → transport)
- Agent discovery service
- Negotiation and delegation protocols
- Federation between runtimes

### Agent Policy Operating System (APOS)

Governance as a kernel-enforced primitive:
- Capability-based security
- Risk engine: `Risk = Impact × Probability × Exposure`
- Human-in-the-loop approval
- Policy-as-code with compilation to bytecode
- Quota management and budget enforcement

### Agent Storage Operating System (ASOS)

Persistence as identity preservation:
- Event sourcing: `State_t = Replay(Events₀...ₜ)`
- Incremental checkpointing with copy-on-write
- Content-addressed artifact storage
- Write-ahead logging for crash consistency
- Distributed replication with configurable consistency

### Agent Workflow Operating System (AWOS)

Temporal structure of agent intention:
- Workflow graphs (FSMs + DAGs + loops)
- Durable execution across crashes
- Compensation transactions (Saga pattern)
- Human checkpoint gates
- Adaptive workflow mutation under policy control

### Agent Identity Operating System (AIOS)

Persistent identity for autonomous entities:
- Cryptographic identity (key pairs, certificates)
- Lineage tracking (parent → child agents)
- Trust scoring: `T = Success + Reliability + Compliance - Violations`
- Delegation with bounded authority: `C_child ⊆ C_parent`
- Agent retirement with historical preservation

### Agent Telemetry Operating System (ATOOS)

Understanding behavior, not just monitoring execution:
- Agent traces (goal → plan → tool → observation → reflection)
- Decision tracing (options, selection, confidence, outcome)
- Cost accounting (tokens, compute, API calls)
- Behavioral anomaly detection
- Deterministic replay debugging

### Agent Security Operating System (ASecOS)

Protecting against both attackers and unintended autonomy:
- Zero-trust model: verify everything
- Multi-level isolation (native → process → container → WASM → VM)
- Secret management with ephemeral credentials
- Prompt injection defense (instruction hierarchy)
- Runtime attestation and supply chain verification

### Agent Scheduler Operating System (ASchedOS)

The core departure from Tokio — scheduling intelligence, not tasks:

```
Traditional:  "What task is ready?"
Agent-native: "What autonomous entity should act now,
               toward which goal, with what resources,
               under what constraints?"
```

Hierarchical scheduling:
```
Global Scheduler → Node Scheduler → Runtime Scheduler →
Agent Scheduler → Workflow Scheduler → Tool Scheduler →
Future Scheduler
```

---

## Part XLI–LXV — Implementation Specification

### Agent Control Block (ACB)

Inspired by the Process Control Block (PCB):

```rust
pub struct AgentControlBlock {
    pub id: AgentId,
    pub state: AgentState,
    pub priority: Priority,
    pub goal: Goal,
    pub planner: PlannerHandle,
    pub workflow: WorkflowHandle,
    pub memory: MemoryHandle,
    pub mailbox: MailboxHandle,
    pub policy: PolicyHandle,
    pub checkpoint: CheckpointHandle,
    pub scheduler_state: SchedulerMetadata,
    pub telemetry: TelemetryHandle,
    pub budget: Budget,
}
```

### Budget Model

```rust
pub struct Budget {
    cpu_ms: u64,
    llm_tokens: u64,
    memory_bytes: u64,
    storage_bytes: u64,
    tool_calls: u64,
    network_bytes: u64,
    wall_clock: Duration,
    monetary_budget: Decimal,
}
```

### Cognitive Pipeline

```
Observe → Recall → Interpret → Plan → Reason →
Choose → Execute → Evaluate → Reflect → Learn → Checkpoint
```

This is the semantic equivalent of a CPU's fetch–decode–execute cycle.

### Runtime Syscalls

```rust
spawn_agent()          terminate_agent()
pause_agent()          resume_agent()
assign_goal()          checkpoint()
restore()              send()
receive()              invoke_tool()
query_memory()         store_memory()
request_capability()   reflect()
learn()                migrate()
```

---

## Distinctive Architectural Insights

### Insight 1: The Agent IS the Scheduling Unit

```rust
// Tokio
executor.spawn(future)

// ANAR
runtime.spawn(agent)
```

Internally expands to:
```
Agent → Workflow → Tool Tasks → Async Futures → Tokio Executor
```

### Insight 2: Tokio Is an Implementation Detail

ANAR does not replace Tokio. It layers on top:

```
Agent Scheduler      ← Goal-aware, policy-aware
Workflow Scheduler   ← DAG execution
Tool Scheduler       ← Capability-aware
Future Executor      ← Tokio
OS Reactor           ← epoll/io_uring
```

### Insight 3: Cognitive Context Switching

Traditional context switch saves registers and stack.
Agent context switch saves:

```
Planner State
Workflow Position
Working Memory
Conversation Context
Pending Events
Pending Messages
Resource Budgets
Policy Context
```

### Insight 4: Memory IS Identity

```
Agent_{t+1} = Agent_t + Experience + MemoryTransition
```

The runtime maintains continuity of autonomous entities, not just execution state.

### Insight 5: Storage Preserves Existence

```
Traditional: Save Data → Reload Data
Agent-native: Checkpoint Existence → Recover Identity → Continue
```

---

## Research Contribution

The central contribution is **not another executor**.

The contribution is defining a **new execution abstraction**:

```
Traditional:  Executor → spawn(Future)
Agent-native: Runtime  → spawn(Agent)
```

This hierarchy does not exist today. If developed rigorously, this constitutes:

1. A **new systems abstraction** analogous to threads → actors → async tasks
2. An **Agent Operating System (AOS)** that layers cognitive scheduling, memory management, policy enforcement, and distributed coordination on top of established async executors
3. A candidate for an **Agent Runtime Reference Model (ARRM)** analogous to POSIX or OCI
4. A foundation for an **Agent POSIX (APOSIX)** specification standardizing agent lifecycle, syscalls, identity, policy, and communication

---

## Current Implementation Status

### Completed (in this repository)

- ✅ Rust workspace with 15 crates
- ✅ Core `Agent` trait with full lifecycle
- ✅ Event bus with filtering and pub/sub
- ✅ Agent scheduler with priority, aging, deadlines
- ✅ Working memory (short-term volatile)
- ✅ Episodic memory (experience storage)
- ✅ Identity system with capabilities
- ✅ Policy engine with rule evaluation
- ✅ Tool runtime with registry and discovery
- ✅ Workflow engine with DAG support
- ✅ Security kernel with sandboxing
- ✅ Communication fabric with mailboxes
- ✅ Storage engine interfaces
- ✅ Telemetry with decision tracing
- ✅ Kernel coordinator
- ✅ Runtime builder and entry point
- ✅ Two working examples (basic agent, multi-agent)

### Future Work

- 🔲 WASM sandbox execution
- 🔲 Vector memory (LanceDB integration)
- 🔲 MCP protocol integration
- 🔲 A2A protocol support
- 🔲 Distributed scheduler with placement
- 🔲 Agent migration and live transfer
- 🔲 TLA+ specification
- 🔲 Formal verification with Loom
- 🔲 Agent Intermediate Representation (AIR)
- 🔲 Self-optimizing runtime

---

## References

1. Tokio — https://tokio.rs
2. Erlang/BEAM — https://www.erlang.org
3. Kubernetes — https://kubernetes.io
4. Model Context Protocol (MCP) — https://modelcontextprotocol.io
5. Agent-to-Agent Protocol (A2A) — https://google.github.io/A2A
6. OpenTelemetry — https://opentelemetry.io
7. Temporal — https://temporal.io
8. seL4 Microkernel — https://sel4.systems
9. WebAssembly System Interface (WASI) — https://wasi.dev
10. Amazon Cedar Policy Language — https://www.cedarpolicy.com

---

*This document defines the Agent Runtime Reference Model (ARRM) for ANAR v0.1.0.*

*Last updated: 2026-07-22*
