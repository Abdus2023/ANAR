# Component Mapping Documentation

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22
**Purpose:** Map every component specified in [RESEARCH.md](../RESEARCH.md) to its exact implementation location.

---

## 1. Research Spec → Code Mapping

### 1.1 Part I — Foundations

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Agent definition | Part I §2 | `Agent` trait | `crates/agent/src/agent.rs:96` | ✅ |
| Goal | Part I §2 | `Goal` struct | `crates/event/src/event.rs:37` | ✅ |
| Plan | Part I §2 | `Plan` struct | `crates/agent/src/agent.rs:24` | ✅ |
| Observation | Part I §2 | `Observation` struct | `crates/agent/src/agent.rs:6` | ✅ |
| Action | Part I §2 | `ActionResult` struct | `crates/agent/src/agent.rs:46` | ✅ |
| Context | Part I §2 | `AgentContext` struct | `crates/agent/src/context.rs:7` | ✅ |
| Session | Part I §2 | `Session` struct | `crates/memory/src/session.rs:15` | ✅ |
| Event | Part I §2 | `Event` struct | `crates/event/src/event.rs:192` | ✅ |
| Memory | Part I §2 | `Memory` trait | `crates/memory/src/memory.rs:99` | ✅ |
| Policy | Part I §2 | `PolicyEngine` struct | `crates/policy/src/lib.rs:9` | ✅ |

### 1.2 Part II — Runtime Architecture

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Runtime API / ABI | Part II | `AgentRuntime` struct | `crates/runtime/src/runtime.rs:12` | ✅ |
| Agent Runtime Kernel | Part II | `AgentKernel` struct | `crates/kernel/src/kernel.rs:25` | ✅ |
| Gateway Layer | Part II | ❌ | — | ❌ |
| Agent Scheduler | Part II | `AgentScheduler` struct | `crates/scheduler/src/scheduler.rs:21` | ✅ |
| Workflow Scheduler | Part II | `WorkflowEngine` struct | `crates/workflow-engine/src/lib.rs:119` | ⚠️ |
| Tool Scheduler | Part II | `ToolRegistry` struct | `crates/tool/src/lib.rs:113` | 🔲 |
| Memory Manager | Part II | `MemorySystem` struct | `crates/memory/src/lib.rs:19` | ✅ |
| Policy Engine | Part II | `PolicyEngine` struct | `crates/policy/src/lib.rs:9` | ⚠️ |
| Event Bus | Part II | `EventBus` struct | `crates/event/src/bus.rs:28` | ✅ |
| Identity System | Part II | `Identity` struct | `crates/identity/src/lib.rs:9` | ✅ |
| Async Execution Layer | Part II | Tokio (external) | `Cargo.toml` | ✅ |

### 1.3 Part III — Kernel

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Runtime coordinator | Part III | `AgentKernel::run()` | `crates/kernel/src/kernel.rs:115` | ✅ |
| Builder pattern | Part III | `RuntimeBuilder` struct | `crates/runtime/src/builder.rs:6` | ✅ |
| Agent lifecycle | Part III | `LifecycleManager` | `crates/agent/src/lifecycle.rs:73` | ✅ |
| Agent scheduling | Part III | `AgentScheduler` | `crates/scheduler/src/scheduler.rs:21` | ✅ |
| Memory management | Part III | `MemorySystem` | `crates/memory/src/lib.rs:19` | ✅ |
| Tool coordination | Part III | `ToolRegistry` | `crates/tool/src/lib.rs:113` | 🔲 |
| Workflow orchestration | Part III | `WorkflowEngine` | `crates/workflow-engine/src/lib.rs:119` | ⚠️ |
| Event processing | Part III | `EventBus` | `crates/event/src/bus.rs:28` | ✅ |
| Telemetry | Part III | `TelemetryKernel` trait | `crates/telemetry/src/lib.rs:66` | 🔲 |
| Policy enforcement | Part III | `PolicyEngine` | `crates/policy/src/lib.rs:9` | ⚠️ |
| Identity management | Part III | `Identity` | `crates/identity/src/lib.rs:9` | ✅ |
| Configuration | Part III | `KernelConfig` | `crates/kernel/src/kernel.rs:250` | ✅ |
| Storage | Part III | `StorageEngine` trait | `crates/storage/src/lib.rs:60` | 🔲 |
| Networking | Part III | ❌ | — | ❌ |
| Security | Part III | `SecurityKernel` trait | `crates/security/src/lib.rs:101` | 🔲 |

### 1.4 Part V — Agent Structure

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Identity | Part V | `Identity` | `crates/identity/src/lib.rs:9` | ✅ |
| Metadata | Part V | `Identity.name` | `crates/identity/src/lib.rs:13` | ✅ |
| Goal | Part V | `Agent::goal()` | `crates/agent/src/agent.rs:130` | ✅ |
| Context | Part V | `AgentContext` | `crates/agent/src/context.rs:7` | ✅ |
| Planner | Part V | `Agent::plan()` | `crates/agent/src/agent.rs:112` | ✅ |
| Executor | Part V | `Agent::execute()` | `crates/agent/src/agent.rs:115` | ✅ |
| Tool Manager | Part V | `ToolHandle` (placeholder) | `crates/agent/src/context.rs:28` | 🔲 |
| Memory Manager | Part V | `MemoryHandle` (placeholder) | `crates/agent/src/context.rs:22` | 🔲 |
| Skill Registry | Part V | ❌ | — | ❌ |
| Workflow Engine | Part V | ❌ (in Agent context) | — | ❌ |
| Event Queue | Part V | `event_sender` | `crates/agent/src/context.rs:13` | ⚠️ |
| Mailbox | Part V | `Mailbox` | `crates/communication/src/lib.rs:97` | 🔲 |
| Telemetry | Part V | ❌ | — | ❌ |
| Policy | Part V | `PolicyContext` | `crates/agent/src/context.rs:32` | 🔲 |

### 1.5 Part VI — Scheduling

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Scheduling unit hierarchy | Part VI | `ScheduledAgent` | `crates/scheduler/src/queue.rs:9` | ✅ |
| Round Robin | Part VI | Not implemented separately | — | ❌ |
| Priority | Part VI | `PriorityPolicy` | `crates/scheduler/src/policy.rs:48` | ⚠️ |
| Deadline (EDF) | Part VI | `DeadlinePolicy` | `crates/scheduler/src/policy.rs:212` | ⚠️ |
| Cost-aware | Part VI | `CostAwarePolicy` | `crates/scheduler/src/policy.rs:112` | ⚠️ |
| Token-aware | Part VI | `TokenAwarePolicy` | `crates/scheduler/src/policy.rs:155` | ⚠️ |
| Memory-aware | Part VI | ❌ | — | ❌ |
| Context-aware | Part VI | ❌ | — | ❌ |
| Goal-aware | Part VI | ❌ | — | ❌ |
| SLA-aware | Part VI | ❌ | — | ❌ |
| Fair (Aging) | Part VI | `FairPolicy` | `crates/scheduler/src/policy.rs:76` | ⚠️ |
| Scheduling score | Part VI | `ScheduledAgent::compute_score()` | `crates/scheduler/src/queue.rs:63` | ✅ |
| Ready queue | Part VI | `PriorityQueue<AgentId, i32>` | `crates/scheduler/src/scheduler.rs:23` | ✅ |

### 1.6 Part VII — Memory Subsystem

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Working memory (~1μs) | Part VII | `WorkingMemory` | `crates/memory/src/working.rs:9` | ✅ |
| Session memory (~100μs) | Part VII | `SessionMemory` | `crates/memory/src/session.rs:9` | ✅ |
| Episodic memory (~1ms) | Part VII | `EpisodicMemory` | `crates/memory/src/episodic.rs:9` | ✅ |
| Semantic memory (~10ms) | Part VII | `SemanticMemory` | `crates/memory/src/semantic.rs:9` | ✅ |
| Knowledge store (~100ms) | Part VII | ❌ | — | ❌ |
| Archive (~1s) | Part VII | ❌ | — | ❌ |
| Procedural memory | Part VII | ❌ | — | ❌ |
| Memory trait | Part VII | `Memory` trait | `crates/memory/src/memory.rs:99` | ✅ |
| Consolidation | Part VII | `SemanticMemory::consolidate()` | `crates/memory/src/semantic.rs:146` | ⚠️ |
| Forgetting | Part VII | `EpisodicMemory::forget_below()` | `crates/memory/src/episodic.rs:195` | ✅ |
| Storage backends (SQLite) | Part VII | ❌ | — | ❌ |
| Storage backends (redb) | Part VII | ❌ | — | ❌ |
| Storage backends (RocksDB) | Part VII | ❌ | — | ❌ |
| Storage backends (LanceDB) | Part VII | ❌ | — | ❌ |
| Storage backends (PostgreSQL) | Part VII | ❌ | — | ❌ |
| Snapshot/restore | Part VII | ❌ | — | ❌ |
| Memory invariants (6) | Part VII | Not enforced | — | ❌ |

### 1.7 Part VIII — Tool Runtime

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Tool discovery | Part VIII | `ToolRegistry::discover()` | `crates/tool/src/lib.rs:123` | 🔲 |
| Tool registration | Part VIII | `ToolRegistry::register()` | `crates/tool/src/lib.rs:117` | 🔲 |
| Tool validation | Part VIII | ❌ | — | ❌ |
| Tool authorization | Part VIII | ❌ | — | ❌ |
| Tool sandboxing | Part VIII | `SandboxConfig` | `crates/security/src/lib.rs:28` | 🔲 |
| Native Rust domain | Part VIII | `ToolRuntimeType::NativeRust` | `crates/tool/src/lib.rs:38` | 🔲 |
| WASM domain | Part VIII | `ToolRuntimeType::Wasm` | `crates/tool/src/lib.rs:39` | 🔲 |
| Python domain | Part VIII | `ToolRuntimeType::Python` | `crates/tool/src/lib.rs:40` | 🔲 |
| JavaScript domain | Part VIII | `ToolRuntimeType::JavaScript` | `crates/tool/src/lib.rs:41` | 🔲 |
| HTTP domain | Part VIII | `ToolRuntimeType::Http` | `crates/tool/src/lib.rs:42` | 🔲 |
| MCP domain | Part VIII | `ToolRuntimeType::Mcp` | `crates/tool/src/lib.rs:43` | 🔲 |
| Tool security model | Part VIII | ❌ | — | ❌ |
| Tool composition graphs | Part VIII | ❌ | — | ❌ |

### 1.8 Part IX — Workflow Engine

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Workflow FSM | Part IX | `WorkflowInstanceState` | `crates/workflow-engine/src/lib.rs:80` | ⚠️ |
| DAG support | Part IX | `WorkflowDefinition`, `WorkflowEdge` | `crates/workflow-engine/src/lib.rs:17,57` | ⚠️ |
| FSM support | Part IX | `WorkflowNodeType` | `crates/workflow-engine/src/lib.rs:28` | ⚠️ |
| Loops | Part IX | ❌ | — | ❌ |
| Conditional branches | Part IX | `WorkflowEdge.condition` | `crates/workflow-engine/src/lib.rs:60` | 🔲 |
| Parallel execution | Part IX | `WorkflowNodeType::Fork` | `crates/workflow-engine/src/lib.rs:48` | 🔲 |
| Hierarchical workflows | Part IX | ❌ | — | ❌ |
| Durable execution | Part IX | ❌ | — | ❌ |
| Retries | Part IX | `RetryPolicy` | `crates/workflow-engine/src/lib.rs:68` | ⚠️ |
| Compensation | Part IX | ❌ | — | ❌ |
| Checkpoint recovery | Part IX | ❌ | — | ❌ |

### 1.9 Part X — Event Bus

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| AgentCreated | Part X | `RuntimeEvent::AgentCreated` | `crates/event/src/event.rs:58` | ✅ |
| AgentStarted | Part X | `RuntimeEvent::AgentStarted` | `crates/event/src/event.rs:63` | ✅ |
| AgentCompleted | Part X | `RuntimeEvent::AgentCompleted` | `crates/event/src/event.rs:75` | ✅ |
| AgentFailed | Part X | `RuntimeEvent::AgentFailed` | `crates/event/src/event.rs:80` | ✅ |
| GoalAssigned | Part X | `RuntimeEvent::GoalAssigned` | `crates/event/src/event.rs:88` | ✅ |
| GoalCompleted | Part X | `RuntimeEvent::GoalCompleted` | `crates/event/src/event.rs:93` | ✅ |
| ToolInvoked | Part X | `RuntimeEvent::ToolInvoked` | `crates/event/src/event.rs:100` | ✅ |
| ToolCompleted | Part X | `RuntimeEvent::ToolCompleted` | `crates/event/src/event.rs:106` | ✅ |
| ToolFailed | Part X | `RuntimeEvent::ToolFailed` | `crates/event/src/event.rs:112` | ✅ |
| MemoryStored | Part X | `RuntimeEvent::MemoryStored` | `crates/event/src/event.rs:120` | ✅ |
| MemoryRetrieved | Part X | `RuntimeEvent::MemoryRetrieved` | `crates/event/src/event.rs:126` | ✅ |
| WorkflowStarted | Part X | `RuntimeEvent::WorkflowStarted` | `crates/event/src/event.rs:133` | ✅ |
| WorkflowCompleted | Part X | `RuntimeEvent::WorkflowCompleted` | `crates/event/src/event.rs:138` | ✅ |
| PolicyDecision | Part X | `RuntimeEvent::PolicyDecision` | `crates/event/src/event.rs:146` | ✅ |
| PolicyViolation | Part X | `RuntimeEvent::PolicyViolation` | `crates/event/src/event.rs:153` | ✅ |
| RuntimeStarted | Part X | `RuntimeEvent::RuntimeStarted` | `crates/event/src/event.rs:162` | ✅ |
| RuntimeStopping | Part X | `RuntimeEvent::RuntimeStopping` | `crates/event/src/event.rs:166` | ✅ |
| Custom events | Part X | `RuntimeEvent::Custom` | `crates/event/src/event.rs:172` | ✅ |
| Pub/sub architecture | Part X | `EventBus` | `crates/event/src/bus.rs:28` | ✅ |
| Event immutability | Part X | `Event` (clone semantics) | `crates/event/src/event.rs:192` | ✅ |
| Ordered delivery | Part X | ❌ (no ordering guarantee) | — | ❌ |
| Event replay | Part X | ❌ | — | ❌ |

### 1.10 Part XI — Communication

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Message envelope | Part XI | `AgentMessage` | `crates/communication/src/lib.rs:10` | 🔲 |
| Message intent | Part XI | `MessageIntent` | `crates/communication/src/lib.rs:61` | 🔲 |
| Agent mailbox | Part XI | `Mailbox` | `crates/communication/src/lib.rs:97` | 🔲 |
| Message routing | Part XI | ❌ | — | ❌ |
| MCP protocol | Part XI | ❌ | — | ❌ |
| A2A protocol | Part XI | ❌ | — | ❌ |
| Agent discovery | Part XI | ❌ | — | ❌ |
| Request/Response | Part XI | `MessageIntent::Request` | `crates/communication/src/lib.rs:68` | 🔲 |
| Pub/Sub | Part XI | ❌ (event bus handles this) | — | ❌ |
| Delegation | Part XI | `MessageIntent::Delegate` | `crates/communication/src/lib.rs:70` | 🔲 |
| Negotiation | Part XI | `MessageIntent::Negotiate` | `crates/communication/src/lib.rs:72` | 🔲 |

### 1.11 Part XII — Policy Engine

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Rule evaluation | Part XII | `PolicyEngine::evaluate()` | `crates/policy/src/lib.rs:98` | ✅ |
| Risk engine | Part XII | `RiskLevel` enum | `crates/policy/src/lib.rs:43` | ✅ |
| Decision = f(...) | Part XII | `PolicyDecision` | `crates/policy/src/lib.rs:58` | ✅ |
| Policy layers | Part XII | Not implemented | — | ❌ |
| Conflict resolution | Part XII | Priority sorting | `crates/policy/src/lib.rs:89` | ✅ |
| Allow/Deny/Delegate | Part XII | `PolicyEffect` | `crates/policy/src/lib.rs:33` | ⚠️ |
| Audit trail | Part XII | ❌ | — | ❌ |
| Quota management | Part XII | `ResourceBudget` | `crates/scheduler/src/queue.rs:121` | ⚠️ |

### 1.12 Part XIII — Observability

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Traces | Part XIII | `AgentSpan` | `crates/telemetry/src/lib.rs:9` | 🔲 |
| Metrics | Part XIII | `Metric` enum | `crates/telemetry/src/lib.rs:25` | 🔲 |
| Decision tracing | Part XIII | `DecisionRecord` | `crates/telemetry/src/lib.rs:33` | 🔲 |
| Cost telemetry | Part XIII | `CostRecord` | `crates/telemetry/src/lib.rs:50` | 🔲 |
| Agent trace model | Part XIII | ❌ | — | ❌ |

### 1.13 Part XIV — Storage

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Checkpoints | Part XIV | `Checkpoint` struct | `crates/storage/src/lib.rs:9` | 🔲 |
| Event store | Part XIV | ❌ | — | ❌ |
| Memory persistence | Part XIV | ❌ | — | ❌ |
| Artifacts | Part XIV | `Artifact` struct | `crates/storage/src/lib.rs:41` | 🔲 |
| Snapshots | Part XIV | `Snapshot` struct | `crates/storage/src/lib.rs:26` | 🔲 |
| Event sourcing | Part XIV | ❌ | — | ❌ |
| Recovery | Part XIV | ❌ | — | ❌ |

### 1.14 Part XV–XVI — Finite State Machines

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Agent states (10) | Part XV | `AgentState` (10 variants) | `crates/agent/src/lifecycle.rs:5` | ✅ |
| Agent transitions (22) | Part XV | `can_transition_to()` | `crates/agent/src/lifecycle.rs:40` | ✅ |
| Workflow states (7) | Part XVI | `WorkflowInstanceState` | `crates/workflow-engine/src/lib.rs:80` | ⚠️ |
| Runtime states | Part XV | ❌ | — | ❌ |

### 1.15 Part XXV — Kernel Architecture

| Spec Component | RESEARCH.md Ref | Implementation | File:Line | Status |
|---------------|-----------------|----------------|-----------|--------|
| Lifecycle Manager | Part XXV | `LifecycleCoordinator` | `crates/kernel/src/lifecycle.rs:4` | ⚠️ |
| Capability Manager | Part XXV | ❌ | — | ❌ |
| Checkpoint Manager | Part XXV | ❌ | — | ❌ |
| Recovery Manager | Part XXV | ❌ | — | ❌ |
| IPC Manager | Part XXV | ❌ | — | ❌ |
| Namespace Manager | Part XXV | ❌ | — | ❌ |
| Telemetry Manager | Part XXV | ❌ | — | ❌ |

---

## 2. Crate Dependency Matrix

| Crate | Depends On | Depended By |
|-------|-----------|-------------|
| `anar-event` | tokio, serde, chrono, uuid, dashmap, tracing | All other crates |
| `anar-identity` | anar-event, serde, chrono, uuid | agent, kernel |
| `anar-agent` | anar-event, anar-identity, tokio, serde, async-trait, uuid | kernel, runtime |
| `anar-memory` | anar-event (AgentId), tokio, serde, chrono | kernel, runtime |
| `anar-scheduler` | anar-event, anar-agent, tokio, serde, chrono, priority-queue | kernel |
| `anar-policy` | anar-event, tokio, serde, chrono | (not consumed by kernel) |
| `anar-tool` | anar-event, tokio, serde, dashmap | (not consumed) |
| `anar-workflow` | tokio, serde, chrono | (not consumed) |
| `anar-workflow-engine` | tokio, serde, chrono, uuid | (not consumed) |
| `anar-communication` | anar-event, tokio, serde, chrono | (not consumed) |
| `anar-security` | anar-event, tokio, serde, chrono | (not consumed) |
| `anar-storage` | anar-event, tokio, serde, chrono | (not consumed) |
| `anar-telemetry` | anar-event, tokio, serde, chrono | (not consumed) |
| `anar-kernel` | anar-agent, anar-event, anar-identity, anar-memory, anar-scheduler, tokio, tracing | runtime |
| `anar-runtime` | anar-kernel (+ re-exports agent, event, identity, memory, scheduler) | Examples, tests |

**Key observation:** 7 crates (`policy`, `tool`, `workflow`, `workflow-engine`, `communication`, `security`, `storage`, `telemetry`) are defined but **not consumed by any other crate** except through the workspace. They are designed but not integrated.

---

## 3. File Size Heatmap

```
crates/memory/src/episodic.rs      ████████████████████████ 251 lines
crates/memory/src/semantic.rs      ████████████████████████ 258 lines
crates/memory/src/session.rs       ██████████████████████   236 lines
crates/kernel/src/kernel.rs        ██████████████████████   287 lines
crates/scheduler/src/policy.rs     █████████████████████████████ 346 lines
crates/runtime/examples/advanced_agent.rs  ██████████████████████████ 286 lines
crates/policy/src/lib.rs           ██████████████████████████████████ 291 lines
crates/workflow-engine/src/lib.rs  ██████████████████████   242 lines
crates/event/src/bus.rs            ██████████████████████   237 lines
crates/event/src/event.rs          ██████████████████████   232 lines
crates/memory/src/working.rs       █████████████████         187 lines
crates/agent/src/agent.rs          ██████████████████        171 lines
crates/communication/src/lib.rs    ███████████████           162 lines
crates/tool/src/lib.rs             ███████████████           160 lines
crates/scheduler/src/scheduler.rs  ██████████████            160 lines
crates/scheduler/src/queue.rs      █████████████             145 lines
crates/workflow/src/lib.rs         ███████████               142 lines
crates/security/src/lib.rs         ███████████               138 lines
crates/memory/src/memory.rs        ██████████                123 lines
crates/memory/src/lib.rs           ██████████                130 lines
crates/agent/src/lifecycle.rs      ██████████                134 lines
crates/agent/src/registry.rs       █████████                 108 lines
crates/storage/src/lib.rs          █████████                 111 lines
crates/telemetry/src/lib.rs        █████████                 110 lines
crates/identity/src/lib.rs         ████████                  102 lines
```

---

## 4. External Dependencies

| Dependency | Version | Used By | Purpose |
|-----------|---------|---------|---------|
| `tokio` | 1.36 | kernel, runtime, event, communication | Async runtime, channels, locks |
| `async-trait` | 0.1 | agent, memory, tool, communication, security, storage, workflow | `#[async_trait]` macro |
| `serde` / `serde_json` | 1.0 | All crates | Serialization |
| `uuid` | 1.7 | agent, event, identity, workflow-engine | Unique IDs |
| `chrono` | 0.4 | All crates | Timestamps |
| `dashmap` | 5.5 | event, tool | Concurrent hash maps |
| `priority-queue` | 1.3 | scheduler | Priority queue for scheduling |
| `tracing` / `tracing-subscriber` | 0.1 / 0.3 | kernel, event, examples | Observability |
| `thiserror` | 1.0 | All crates | Error derive macro |
| `anyhow` | 1.0 | (workspace) | Error handling |
| `futures` | 0.3 | (workspace) | Future utilities |
| `parking_lot` | 0.12 | (workspace) | Synchronization (unused directly) |
| `bytes` | 1.5 | (workspace) | Byte buffers (unused directly) |

---

*Generated 2026-07-22 from source inspection.*
