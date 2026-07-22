# Requirements Traceability Matrix (RTM)

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22
**Purpose:** Trace every requirement from [RESEARCH.md](../RESEARCH.md) to its implementation, test, and verification status.

---

## Legend

| Symbol | Meaning |
|--------|---------|
| ✅ | Implemented and tested |
| ⚠️ | Implemented, not tested |
| 🔲 | Interface-only (types defined, no logic) |
| ❌ | Not implemented |
| 📝 | Specified in RESEARCH.md only |

| Verification Method | Code |
|---------------------|------|
| Unit Test | `UT` |
| Integration Test | `IT` |
| Example | `EX` |
| Static Inspection | `SI` |
| Formal (planned) | `FM` |

---

## Part I — Foundations (§1–2)

### REQ-FND-001: Agent as primary scheduling unit

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part I §1, Part II |
| **Requirement** | Runtime schedules `Agent`, not `Future` |
| **Impl location** | `crates/agent/src/agent.rs:96-118` — `Agent` trait |
| **Scheduler impl** | `crates/scheduler/src/scheduler.rs:36-60` — `AgentScheduler::submit()` |
| **Kernel loop** | `crates/kernel/src/kernel.rs:115-146` — `run()` loop |
| **Status** | ⚠️ |
| **Verification** | `SI` — Scheduler loop exists but runs sequentially (B5); no AgentYield integration |
| **Test ref** | `tests/integration_tests.rs:93` — `test_agent_spawn()` |

### REQ-FND-002: Agent lifecycle FSM

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XV–XVI |
| **Requirement** | Agent transitions: Created → Initialized → Running → Planning → Executing → Completed → Archived |
| **Impl location** | `crates/agent/src/lifecycle.rs:5-38` — `AgentState` enum with 10 states |
| **Transition validation** | `crates/agent/src/lifecycle.rs:40-62` — `can_transition_to()` |
| **Lifecycle manager** | `crates/agent/src/lifecycle.rs:73-99` — `LifecycleManager` |
| **Status** | ✅ |
| **Verification** | `SI` — Exhaustive match table covers all valid transitions |
| **Test ref** | `tests/integration_tests.rs:29-69` — `CounterAgent` exercises Created→Initialized→Planning→Executing→Completed |

### REQ-FND-003: Goal-directed behavior

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part I §2 |
| **Requirement** | Agents have Goals: `{id, description, priority}` |
| **Impl location** | `crates/event/src/event.rs:37-43` — `Goal` struct |
| **Agent trait** | `crates/agent/src/agent.rs:130-133` — `goal()`, `set_goal()` |
| **Status** | ✅ |
| **Verification** | `IT` — `tests/integration_tests.rs:118-134` — `test_agent_with_goal()` |
| **Test ref** | `tests/integration_tests.rs:118` |

---

## Part V — Agent Structure

### REQ-AGT-001: Agent trait with cognitive loop

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part V, Part XVIII |
| **Requirement** | `Agent` trait: `initialize`, `observe`, `plan`, `execute`, `reflect`, `checkpoint` |
| **Impl location** | `crates/agent/src/agent.rs:96-145` — `#[async_trait] pub trait Agent` |
| **Status** | ✅ |
| **Verification** | `EX` — Three examples (`basic_agent.rs`, `multi_agent.rs`, `advanced_agent.rs`) implement the trait |
| **Test ref** | `tests/integration_tests.rs:12-69` — `CounterAgent` impl |

### REQ-AGT-002: Observation struct

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part I §2 |
| **Requirement** | `Observation` with content and metadata |
| **Impl location** | `crates/agent/src/agent.rs:6-20` — `Observation` struct |
| **Status** | ✅ |
| **Verification** | `SI` — Used in all examples |
| **Test ref** | N/A (exercised implicitly) |

### REQ-AGT-003: Plan struct

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part I §2 |
| **Requirement** | `Plan` with id, goal, steps |
| **Impl location** | `crates/agent/src/agent.rs:24-42` — `Plan` struct with builder |
| **Status** | ✅ |
| **Verification** | `SI` |
| **Test ref** | N/A |

### REQ-AGT-004: ActionResult struct

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part I §2 |
| **Requirement** | `ActionResult` with success/failure, optional output/error |
| **Impl location** | `crates/agent/src/agent.rs:46-63` — `ActionResult` |
| **Status** | ✅ |
| **Verification** | `SI` |
| **Test ref** | N/A |

### REQ-AGT-005: Cooperative yield points

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI |
| **Requirement** | `AgentYield` enum: Continue, NeedTool, NeedMemory, Waiting, Completed, Blocked |
| **Impl location** | `crates/agent/src/agent.rs:67-82` — `AgentYield` enum |
| **Agent trait** | `crates/agent/src/agent.rs:147-149` — `yield_point()` default |
| **Status** | ⚠️ |
| **Verification** | `SI` — Enum defined but kernel never calls `yield_point()` (B5) |
| **Test ref** | None |

### REQ-AGT-006: Agent registry

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part V |
| **Requirement** | Thread-safe agent registry with lookup, removal, state queries |
| **Impl location** | `crates/agent/src/registry.rs:44-107` — `AgentRegistry` using `DashMap` |
| **Status** | ✅ |
| **Verification** | `IT` — `tests/integration_tests.rs:78-102` exercises register/lookup/count |
| **Test ref** | `tests/integration_tests.rs:77` — `test_runtime_creation()` |

---

## Part VI — Scheduling

### REQ-SCH-001: Priority-based scheduling

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI |
| **Requirement** | Schedule agents by priority: Critical > High > Normal > Low |
| **Impl location** | `crates/scheduler/src/scheduler.rs:48-53` — hardcoded priority map in `submit()` |
| **Priority enum** | `crates/event/src/event.rs:46-53` — `Priority` with Ord derive |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/scheduler/tests/scheduler_tests.rs:23-35` — `test_priority_ordering()` |
| **Test ref** | `crates/scheduler/tests/scheduler_tests.rs:23` |
| **Notes** | PriorityPolicy defined but unused (B2); hardcoded in submit() instead |

### REQ-SCH-002: Fair scheduling with aging

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Policies |
| **Requirement** | Aging prevents starvation; `Score = W_p·Priority + W_u·Urgency + ... + W_a·Aging` |
| **Impl location** | `crates/scheduler/src/queue.rs:63-92` — `compute_score()` with aging |
| **FairPolicy** | `crates/scheduler/src/policy.rs:76-110` — `FairPolicy` with `max_wait_time` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Policy defined, `compute_score()` has aging term, but unused (B2, B4) |
| **Test ref** | None (policy unit tests exist but don't test aging accumulation) |

### REQ-SCH-003: Deadline-aware scheduling (EDF)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Policies |
| **Requirement** | Earliest Deadline First policy; urgency ∝ 1/remaining_time |
| **Impl location** | `crates/scheduler/src/policy.rs:212-239` — `DeadlinePolicy` |
| **ScheduledAgent** | `crates/scheduler/src/queue.rs:24-26` — `deadline: Option<DateTime<Utc>>` |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/scheduler/src/policy.rs:316-329` — `test_deadline_policy()` |
| **Test ref** | `crates/scheduler/src/policy.rs:305` |
| **Notes** | DeadlinePolicy defined and tested, but never wired into scheduler (B2) |

### REQ-SCH-004: Cost-aware scheduling

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Policies |
| **Requirement** | Minimize API spend; penalize agents using more budget |
| **Impl location** | `crates/scheduler/src/policy.rs:112-153` — `CostAwarePolicy` |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/scheduler/src/policy.rs:290-303` — `test_cost_aware_policy()` |
| **Test ref** | `crates/scheduler/src/policy.rs:290` |
| **Notes** | Policy tested in isolation; never called by scheduler (B2); budget never decremented |

### REQ-SCH-005: Token-aware scheduling

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Policies |
| **Requirement** | Respect LLM token budgets; prioritize agents with remaining budget |
| **Impl location** | `crates/scheduler/src/policy.rs:155-210` — `TokenAwarePolicy` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Policy defined; no dedicated test |
| **Test ref** | None |

### REQ-SCH-006: Composite scheduling policies

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Policies |
| **Requirement** | Combine multiple policies with AND for should_schedule, average for priority |
| **Impl location** | `crates/scheduler/src/policy.rs:241-277` — `CompositePolicy` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Defined, never wired |
| **Test ref** | None |

### REQ-SCH-007: Scheduling score formula

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VI §Scheduling Score |
| **Requirement** | `Score(A) = W_p·Priority + W_u·Urgency + W_d·DeadlinePressure - W_c·Cost - W_r·Risk + W_a·Aging` |
| **Impl location** | `crates/scheduler/src/queue.rs:63-92` — `compute_score()` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Score formula partial: priority + aging + deadline. Missing cost/risk terms |
| **Test ref** | None |

### REQ-SCH-008: Resource budget enforcement

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XLI §Budget Model |
| **Requirement** | `Budget { cpu_ms, llm_tokens, memory_bytes, storage_bytes, tool_calls, network_bytes, wall_clock, monetary_budget }` |
| **Impl location** | `crates/scheduler/src/queue.rs:121-143` — `ResourceBudget` with cpu_ms, memory_bytes, tokens, monetary_budget |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/scheduler/tests/scheduler_tests.rs:54-71` — `test_resource_budget()` |
| **Test ref** | `crates/scheduler/tests/scheduler_tests.rs:54` |
| **Notes** | Field set defined; never enforced or decremented during execution |

---

## Part VII — Memory Subsystem

### REQ-MEM-001: Working memory (volatile, ~1μs)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Memory Hierarchy |
| **Requirement** | Fast, volatile, agent-local; FIFO eviction; content search |
| **Impl location** | `crates/memory/src/working.rs:9-148` — `WorkingMemory` with VecDeque |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/memory/src/working.rs:150-186` — 3 tests |
| **Test ref** | `crates/memory/tests/memory_tests.rs:8-23` — `test_working_memory_store_retrieve()` |
| **Integration** | `crates/memory/tests/memory_tests.rs:25-40` — `test_working_memory_eviction()` |

### REQ-MEM-002: Episodic memory (persistent, ~1ms)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Memory Types |
| **Requirement** | Event-based experience storage; importance-weighted retention; query by type/threshold |
| **Impl location** | `crates/memory/src/episodic.rs:9-215` — `EpisodicMemory` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/memory/src/episodic.rs:217-250` — 3 tests |
| **Test ref** | `crates/memory/tests/memory_tests.rs:42-55` — `test_episodic_memory()` |
| **Notes** | Importance-based eviction: O(n) per store via `min_by()` |

### REQ-MEM-003: Semantic memory (persistent, ~10ms)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Memory Types |
| **Requirement** | Facts (SPO triples), concepts, relationships; consolidation; graph traversal |
| **Impl location** | `crates/memory/src/semantic.rs:9-192` — `SemanticMemory` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/memory/src/semantic.rs:194-232` — 2 tests |
| **Test ref** | `crates/memory/tests/memory_tests.rs:57-74` — `test_semantic_memory_facts()` |
| **Notes** | Consolidation: group-by-subject, create concept if ≥3 facts (simplified) |

### REQ-MEM-004: Session memory (~100μs, session-scoped)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Memory Hierarchy |
| **Requirement** | Conversation-scoped; message history with roles; session context |
| **Impl location** | `crates/memory/src/session.rs:9-199` — `SessionMemory` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/memory/src/session.rs:201-235` — 2 tests |
| **Test ref** | `crates/memory/tests/memory_tests.rs:76-87` — `test_session_memory()` |

### REQ-MEM-005: Unified memory system

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII |
| **Requirement** | Integrate all layers; cross-layer consolidation; system-wide stats |
| **Impl location** | `crates/memory/src/lib.rs:19-78` — `MemorySystem` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/memory/src/lib.rs:83-129` — `test_memory_system_integration()` |
| **Test ref** | `crates/memory/tests/memory_tests.rs:89-102` — `test_memory_system_stats()` |
| **Notes** | MemorySystem exists but kernel uses bare WorkingMemory + EpisodicMemory instead |

### REQ-MEM-006: Memory consolidation

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Memory Operations |
| **Requirement** | Cross-layer consolidation; `consolidate()` operation |
| **Impl location** | `crates/memory/src/semantic.rs:146-170` — `consolidate()` |
| **Unified** | `crates/memory/src/lib.rs:31-38` — `MemorySystem::consolidate()` |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/memory/src/semantic.rs:221-231` — `test_consolidation()` |
| **Test ref** | `crates/memory/src/semantic.rs:207` |
| **Notes** | Consolidation is simple grouping; no vector similarity or cognitive consolidation |

### REQ-MEM-007: Memory persistence

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VII §Storage Backends |
| **Requirement** | SQLite/redb/RocksDB/LanceDB backends |
| **Impl location** | ❌ Not implemented |
| **Status** | ❌ |
| **Verification** | None |
| **Notes** | All memory is in-process; no persistence to disk |

---

## Part VIII — Tool Runtime

### REQ-TOOL-001: Tool definition and registry

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VIII |
| **Requirement** | Tool registry with discovery, registration, execution |
| **Impl location** | `crates/tool/src/lib.rs:9-160` — `ToolDefinition`, `ToolRegistry` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined; `ToolRegistry` uses DashMap; no concrete tool implementations |
| **Test ref** | None |

### REQ-TOOL-002: Tool execution domains

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VIII §Execution Domains |
| **Requirement** | Native Rust / WASM / Python / JavaScript / MCP / HTTP |
| **Impl location** | `crates/tool/src/lib.rs:36-44` — `ToolRuntimeType` enum |
| **Status** | 🔲 |
| **Verification** | `SI` — Enum defined; no execution backends implemented |
| **Test ref** | None |

### REQ-TOOL-003: Tool sandboxing

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part VIII §Tool Security Model |
| **Requirement** | `Allow = Identity + Capability + Policy + Context + Risk` |
| **Impl location** | ❌ Not implemented |
| **Status** | ❌ |
| **Verification** | None |
| **Notes** | `SandboxConfig` exists in `security` crate but unused |

---

## Part IX — Workflow Engine

### REQ-WF-001: Workflow DAG execution

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part IX |
| **Requirement** | Directed graph workflows with retry, checkpoint, recovery |
| **Impl location** | `crates/workflow-engine/src/lib.rs:17-66` — `WorkflowDefinition`, `WorkflowNode`, `WorkflowEdge` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Engine implements register/create/pause/resume/cancel |
| **Test ref** | None |
| **Notes** | Engine has instance management but no actual node execution |

### REQ-WF-002: Workflow FSM

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part IX §Workflow FSM |
| **Requirement** | Created → Planning → Running → Waiting → Completed / Failed |
| **Impl location** | `crates/workflow-engine/src/lib.rs:80-89` — `WorkflowInstanceState` |
| **Status** | ⚠️ |
| **Verification** | `SI` — State enum defined; transitions checked in pause/resume |
| **Test ref** | None |

### REQ-WF-003: Retry policy

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part IX |
| **Requirement** | Configurable retry with max attempts, backoff, multiplier |
| **Impl location** | `crates/workflow-engine/src/lib.rs:68-80` — `RetryPolicy` |
| **Status** | ⚠️ |
| **Verification** | `SI` — Struct defined; not exercised by any execution logic |
| **Test ref** | None |

### REQ-WF-004: Durable execution

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part IX §Durable Execution |
| **Requirement** | Workflow state survives process failure; continue from checkpoint |
| **Impl location** | ❌ Not implemented |
| **Status** | ❌ |
| **Verification** | None |

---

## Part X — Event Bus

### REQ-EVT-001: Event taxonomy

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part X §Event Types |
| **Requirement** | AgentCreated, AgentStarted, GoalAssigned, ToolInvoked, MemoryStored, PolicyDecision, etc. |
| **Impl location** | `crates/event/src/event.rs:56-189` — `RuntimeEvent` enum with 21 variants |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/event/tests/event_bus_tests.rs:8-13` — `test_event_creation()` |
| **Test ref** | `crates/event/tests/event_bus_tests.rs:7` |

### REQ-EVT-002: Pub/sub event bus

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part X §Architecture |
| **Requirement** | `Publisher → Event Bus → Subscribers` |
| **Impl location** | `crates/event/src/bus.rs:28-73` — `EventBus` using `broadcast::channel` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/event/tests/event_bus_tests.rs:15-31` — `test_event_bus_pub_sub()` |
| **Test ref** | `crates/event/tests/event_bus_tests.rs:15` |

### REQ-EVT-003: Multiple subscribers

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part X §Architecture |
| **Requirement** | Each event delivered to all subscribers |
| **Impl location** | `crates/event/src/bus.rs:58-69` — `subscribe()` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/event/tests/event_bus_tests.rs:33-52` — `test_multiple_subscribers()` |
| **Test ref** | `crates/event/tests/event_bus_tests.rs:33` |

### REQ-EVT-004: Filtered subscriptions

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part X |
| **Requirement** | Subscribe by agent ID and/or event type |
| **Impl location** | `crates/event/src/bus.rs:35-38` — `EventFilter` |
| **Filter logic** | `crates/event/src/bus.rs:140-168` — `matches_filter()` |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/event/src/bus.rs:188-219` — `test_filtered_subscription()` |
| **Test ref** | `crates/event/src/bus.rs:173` |
| **Notes** | Agent-id filtering works; **event-type filtering broken** (B3) — uses `Discriminant` debug output |

### REQ-EVT-005: Event immutability

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part X §Guarantees |
| **Requirement** | Events immutable once published |
| **Impl location** | `crates/event/src/event.rs:192-206` — `Event` with `EventId` |
| **Status** | ✅ |
| **Verification** | `SI` — Events are Clone but fields not `pub mut`; subscribers receive clones |
| **Test ref** | N/A |

---

## Part XI — Communication

### REQ-COM-001: Agent message envelope

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XI §Message Envelope |
| **Requirement** | `AgentMessage { id, sender, receiver, intent, payload, priority, timestamp, correlation_id, ttl }` |
| **Impl location** | `crates/communication/src/lib.rs:10-33` — `AgentMessage` |
| **Status** | 🔲 |
| **Verification** | `SI` — Struct defined with all fields |
| **Test ref** | None |

### REQ-COM-002: Agent mailboxes

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XI |
| **Requirement** | Per-agent mailbox with send/receive/peek |
| **Impl location** | `crates/communication/src/lib.rs:97-134` — `Mailbox` |
| **Status** | 🔲 |
| **Verification** | `SI` — Struct defined; no integration with kernel |
| **Test ref** | None |

### REQ-COM-003: Communication patterns

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XI §Communication Patterns |
| **Requirement** | Request/Response, Pub/Sub, Delegation, Negotiation, Collaboration, Broadcast |
| **Impl location** | `crates/communication/src/lib.rs:61-83` — `MessageIntent` enum (Inform, Request, Delegate, Negotiate, Approve, Reject, Sync, Reply) |
| **Destination** | `crates/communication/src/lib.rs:36-47` — `MessageDestination` (Agent, Broadcast, Capability, Topic) |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined; no routing or protocol implementation |
| **Test ref** | None |

---

## Part XII — Policy Engine

### REQ-POL-001: Rule-based evaluation

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII §Policy Decision |
| **Requirement** | `Decision = f(Identity, Capability, Context, Intent, Risk, Policy)` |
| **Impl location** | `crates/policy/src/lib.rs:9-39` — `PolicyEngine`, `PolicyRule` |
| **Status** | ⚠️ |
| **Verification** | `UT` — `crates/policy/src/lib.rs:230-254` — `test_basic_policy()` |
| **Test ref** | `crates/policy/tests/policy_tests.rs:10-29` — `test_default_allow()` |

### REQ-POL-002: Compound conditions

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII |
| **Requirement** | All, Any, Not conditions |
| **Impl location** | `crates/policy/src/lib.rs:24-30` — `RuleCondition::{All, Any, Not}` |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/policy/src/lib.rs:277-302` — `test_compound_condition()` |
| **Test ref** | `crates/policy/tests/policy_tests.rs:52-74` — `test_compound_rules()` |

### REQ-POL-003: Risk levels

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII §Risk Engine |
| **Requirement** | Risk = Low / Medium / High / Critical |
| **Impl location** | `crates/policy/src/lib.rs:43-49` — `RiskLevel` with Ord derive |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/policy/tests/policy_tests.rs:52` — exercises `RiskAtLeast` |
| **Test ref** | `crates/policy/tests/policy_tests.rs:52` |

### REQ-POL-004: Decision caching

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII |
| **Requirement** | Cache policy decisions with TTL |
| **Impl location** | `crates/policy/src/lib.rs:11-12` — `cache: DashMap`, `cache_ttl` |
| **Cache logic** | `crates/policy/src/lib.rs:108-118` — check cache before evaluation |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/policy/src/lib.rs:305-319` — `test_cache()` |
| **Test ref** | `crates/policy/src/lib.rs:305` |

### REQ-POL-005: Rule priority ordering

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII §Conflict Resolution |
| **Requirement** | DENY overrides ALLOW; higher priority rules evaluated first |
| **Impl location** | `crates/policy/src/lib.rs:89-91` — rules sorted by priority on add |
| **Status** | ✅ |
| **Verification** | `UT` — `crates/policy/tests/policy_tests.rs:76-100` — `test_rule_priority()` |
| **Test ref** | `crates/policy/tests/policy_tests.rs:76` |

### REQ-POL-006: Policy enforcement in kernel

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XII |
| **Requirement** | Every action goes through policy evaluation |
| **Impl location** | ❌ Not wired |
| **Status** | ❌ |
| **Verification** | None |
| **Notes** | PolicyEngine exists but kernel never calls it; governance is advisory-only |

---

## Part XIII — Observability / Telemetry

### REQ-TEL-001: Agent spans

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIII §Agent Trace Model |
| **Requirement** | Trace spans for agent operations |
| **Impl location** | `crates/telemetry/src/lib.rs:9-22` — `AgentSpan` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined; no integration with kernel |
| **Test ref** | None |

### REQ-TEL-002: Decision tracing

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIII §Decision Tracing |
| **Requirement** | Record: goal, options, selection, confidence, outcome |
| **Impl location** | `crates/telemetry/src/lib.rs:33-47` — `DecisionRecord` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

### REQ-TEL-003: Cost accounting

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIII §Cost Telemetry |
| **Requirement** | `Cost = Tokens + Compute + Tools + Storage + Communication` |
| **Impl location** | `crates/telemetry/src/lib.rs:50-63` — `CostRecord` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

### REQ-TEL-004: Metrics

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIII |
| **Requirement** | Counter, Gauge, Histogram metrics |
| **Impl location** | `crates/telemetry/src/lib.rs:25-30` — `Metric` enum |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

---

## Part XIV — Storage

### REQ-STO-001: Checkpoints

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIV §Event Sourcing |
| **Requirement** | `Checkpoint { id, agent_id, state, created_at, state_hash }` |
| **Impl location** | `crates/storage/src/lib.rs:9-23` — `Checkpoint` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

### REQ-STO-002: Snapshots

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIV §Storage Objects |
| **Requirement** | Complete agent state snapshot |
| **Impl location** | `crates/storage/src/lib.rs:26-38` — `Snapshot` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

### REQ-STO-003: Artifacts

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIV §Storage Objects |
| **Requirement** | Immutable artifact storage with provenance |
| **Impl location** | `crates/storage/src/lib.rs:41-57` — `Artifact` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined |
| **Test ref** | None |

### REQ-STO-004: Storage engine trait

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XIV |
| **Requirement** | save/load checkpoint, save/load snapshot, store/load artifact |
| **Impl location** | `crates/storage/src/lib.rs:60-77` — `StorageEngine` trait |
| **Status** | 🔲 |
| **Verification** | `SI` — Trait defined; no implementation |
| **Test ref** | None |

---

## Part XV–XVI — Finite State Machines

### REQ-FSM-001: Agent FSM implementation

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XV–XVI §Agent FSM |
| **Requirement** | Created → Initialized → Idle → Goal Assigned → Planning → Executing → Waiting → Recovering → Reflecting → Completed → Archived |
| **Impl location** | `crates/agent/src/lifecycle.rs:5-38` — `AgentState` (10 states) |
| **Transition table** | `crates/agent/src/lifecycle.rs:40-62` — `can_transition_to()` |
| **Status** | ✅ |
| **Verification** | `SI` — Exhaustive transition validation |
| **Test ref** | `tests/integration_tests.rs:29-69` — CounterAgent exercises state transitions |

### REQ-FSM-002: Workflow FSM implementation

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part IX §Workflow FSM |
| **Requirement** | Created → Planning → Running → Waiting → Suspended → Recovering → Completed → Archived |
| **Impl location** | `crates/workflow-engine/src/lib.rs:80-89` — `WorkflowInstanceState` (7 states) |
| **Spec variant** | `crates/workflow/src/lib.rs:82-90` — `WorkflowState` (7 states, slightly different) |
| **Status** | ⚠️ |
| **Verification** | `SI` — Two overlapping FSM definitions; no transition validation |
| **Test ref** | None |

### REQ-FSM-003: Runtime FSM

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XV–XVI §Runtime FSM |
| **Requirement** | Boot → Initialize → Discover Services → Load Config → Init Storage → Init Scheduler → Accept Agents → Running → Graceful Shutdown → Stopped |
| **Impl location** | ❌ Not implemented as explicit FSM |
| **Status** | ❌ |
| **Verification** | None |
| **Notes** | `AgentKernel::new()` + `run()` hardcodes initialization; no discovery, storage, or staged boot |

---

## Part XX — Formal Verification

### REQ-FRM-001: Loom concurrency testing

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XX §Tools and Techniques |
| **Status** | ❌ |
| **Notes** | No Loom tests present |

### REQ-FRM-002: Property-based testing (proptest)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XX |
| **Status** | ❌ |

### REQ-FRM-003: TLA+ specification

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XX |
| **Status** | ❌ |

---

## Part XXV — Kernel Architecture

### REQ-KRN-001: Microkernel design

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XXV §Kernel Design Principles |
| **Requirement** | Deterministic, observable, recoverable, composable, formally specifiable |
| **Impl location** | `crates/kernel/src/kernel.rs:25-61` — `AgentKernel::new()` |
| **Determinism** | ⚠️ — Uses UUID generation (non-deterministic) |
| **Observability** | ⚠️ — Events published but path broken (B1, B6) |
| **Recoverability** | ❌ — No checkpoint/restore |
| **Composability** | ✅ — Clean crate boundaries |
| **Status** | ⚠️ |
| **Verification** | `SI` — Architecture matches spec; properties partially met |

### REQ-KRN-002: Kernel invariants

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XXV §Kernel Invariants |
| **Requirement** | 7 invariants (unique IDs, memory isolation, checkpoint immutability, policy-before-effect, auditable decisions, atomic recovery, immutable messages) |
| **Status** | ⚠️ |
| **1. Unique IDs** | ✅ — UUIDs used |
| **2. Memory isolation** | ⚠️ — No enforcement; memory is shared via Arc |
| **3. Checkpoint immutability** | ❌ — No checkpoints |
| **4. Policy-before-effect** | ❌ — Policy not wired |
| **5. Auditable decisions** | 🔲 — DecisionRecord exists, unused |
| **6. Atomic recovery** | ❌ — No recovery |
| **7. Immutable messages** | ✅ — Events cloned to receivers |

---

## Part XLI–LXV — Implementation Spec

### REQ-IMP-001: Agent Control Block (ACB)

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XLI §Agent Control Block |
| **Requirement** | `ACB { id, state, priority, goal, planner, workflow, memory, mailbox, policy, checkpoint, scheduler_state, telemetry, budget }` |
| **Impl location** | `crates/scheduler/src/queue.rs:9-37` — `ScheduledAgent` (partial ACB) |
| **Status** | ⚠️ |
| **Verification** | `SI` — Partial implementation; missing planner, workflow handle, mailbox, policy, telemetry |
| **Test ref** | `crates/scheduler/tests/scheduler_tests.rs:54` |

---

## Identity System

### REQ-IDN-001: Persistent agent identity

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part V §Agent Structure |
| **Requirement** | Identity with agent_id, name, capabilities, trust_score, status |
| **Impl location** | `crates/identity/src/lib.rs:9-24` — `Identity` |
| **Status** | ✅ |
| **Verification** | `SI` — Fully defined with capability checks and trust scoring |
| **Test ref** | None (exercised in kernel spawn) |
| **Notes** | Identity mis-keyed in kernel (B7): random UUID vs real agent id |

---

## Security System

### REQ-SEC-001: Capability tokens

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XXXVI §Capability-Based Security |
| **Requirement** | CapabilityToken with permissions, expiration |
| **Impl location** | `crates/security/src/lib.rs:9-24` — `CapabilityToken` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined; never enforced |

### REQ-SEC-002: Sandbox configuration

| Attribute | Detail |
|-----------|--------|
| **Spec ref** | RESEARCH.md Part XXXVI |
| **Requirement** | Memory limit, CPU limit, network access, filesystem access |
| **Impl location** | `crates/security/src/lib.rs:28-53` — `SandboxConfig` |
| **Status** | 🔲 |
| **Verification** | `SI` — Types defined; never enforced |

---

## Summary Statistics

| Category | Total Reqs | ✅ Implemented | ⚠️ Partial | 🔲 Interface | ❌ Missing |
|----------|-----------|---------------|------------|-------------|-----------|
| Foundations (FND) | 3 | 2 | 1 | 0 | 0 |
| Agent Structure (AGT) | 6 | 4 | 2 | 0 | 0 |
| Scheduling (SCH) | 8 | 0 | 8 | 0 | 0 |
| Memory (MEM) | 7 | 5 | 1 | 0 | 1 |
| Tool Runtime (TOOL) | 3 | 0 | 0 | 2 | 1 |
| Workflow (WF) | 4 | 0 | 2 | 0 | 2 |
| Event Bus (EVT) | 5 | 3 | 2 | 0 | 0 |
| Communication (COM) | 3 | 0 | 0 | 3 | 0 |
| Policy (POL) | 6 | 4 | 1 | 0 | 1 |
| Telemetry (TEL) | 4 | 0 | 0 | 4 | 0 |
| Storage (STO) | 4 | 0 | 0 | 4 | 0 |
| FSMs (FSM) | 3 | 1 | 1 | 0 | 1 |
| Verification (FRM) | 3 | 0 | 0 | 0 | 3 |
| Kernel (KRN) | 2 | 0 | 2 | 0 | 0 |
| Implementation (IMP) | 1 | 0 | 1 | 0 | 0 |
| Identity (IDN) | 1 | 1 | 0 | 0 | 0 |
| Security (SEC) | 2 | 0 | 0 | 2 | 0 |
| **TOTALS** | **65** | **20 (31%)** | **21 (32%)** | **15 (23%)** | **9 (14%)** |

---

*Generated 2026-07-22 from RESEARCH.md and source inspection.*
