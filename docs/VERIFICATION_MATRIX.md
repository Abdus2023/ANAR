# Verification Matrix

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22
**Purpose:** Specify how each requirement is verified — through testing, static inspection, example execution, or planned formal methods.

---

## Legend

| Method | Code | Description |
|--------|------|-------------|
| Unit Test | `UT` | Isolated function/module test |
| Integration Test | `IT` | Multi-crate test |
| Example | `EX` | Runnable example in `crates/runtime/examples/` |
| Static Inspection | `SI` | Code review, type checking, pattern exhaustiveness |
| Formal (planned) | `FM` | Loom, TLA+, proptest (not yet implemented) |
| Manual Demo | `MD` | Manual execution (for UI/CLI features) |

| Status | Symbol | Description |
|--------|--------|-------------|
| Verified | ✅ | Test passes or inspection confirms |
| Partially Verified | ⚠️ | Some coverage but gaps exist |
| Not Verified | ❌ | No test or inspection |
| Not Applicable | N/A | Spec-only, no implementation yet |

---

## 1. Agent Lifecycle Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| AGT-001 | Agent FSM: 22 valid transitions | `SI` — exhaustive `can_transition_to()` match | `crates/agent/src/lifecycle.rs:40-62` | ✅ |
| AGT-002 | Invalid transitions rejected | `SI` — catch-all returns false | `crates/agent/src/lifecycle.rs:42` | ✅ |
| AGT-003 | Created → Initialized → Running | `IT` — CounterAgent exercises states | `tests/integration_tests.rs:29-69` | ⚠️ |
| AGT-004 | Running → Planning → Executing → Completed | `SI` — kernel loop drives transitions | `crates/kernel/src/kernel.rs:154-186` | ⚠️ |
| AGT-005 | Agent is_completed() terminates loop | `SI` — checked in execute_agent | `crates/kernel/src/kernel.rs:159` | ✅ |
| AGT-006 | Recovery state reachable | ❌ | — | ❌ |
| AGT-007 | Archived state reachable | `SI` — Completed→Archived transition exists | `crates/agent/src/lifecycle.rs:36` | ⚠️ |
| AGT-008 | Terminal states prevent execution | `SI` — `is_terminal()` check | `crates/agent/src/lifecycle.rs:66` | ✅ |

---

## 2. Scheduling Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| SCH-001 | Priority ordering (Critical > High > Normal > Low) | `UT` | `crates/scheduler/tests/scheduler_tests.rs:23` | ✅ |
| SCH-002 | FairPolicy aging increases priority over time | ❌ Not tested | — | ❌ |
| SCH-003 | DeadlinePolicy: closer deadline = higher priority | `UT` | `crates/scheduler/src/policy.rs:305` | ✅ |
| SCH-004 | CostAwarePolicy rejects over-budget agents | `UT` | `crates/scheduler/src/policy.rs:290` | ✅ |
| SCH-005 | TokenAwarePolicy checks token budget | ❌ Not tested | — | ❌ |
| SCH-006 | CompositePolicy: AND for should_schedule | ❌ Not tested | — | ❌ |
| SCH-007 | CompositePolicy: average for compute_priority | ❌ Not tested | — | ❌ |
| SCH-008 | Policy wired into scheduler submit/yield | ❌ (B2) | — | ❌ |
| SCH-009 | Scheduling score: priority + aging + deadline | `SI` — `compute_score()` | `crates/scheduler/src/queue.rs:63-92` | ⚠️ |
| SCH-010 | Budget enforcement during execution | ❌ | — | ❌ |
| SCH-011 | Suspend/resume preserves queue position | ❌ Not tested | — | ❌ |
| SCH-012 | Cancel removes from queue and map | `UT` | `crates/scheduler/tests/scheduler_tests.rs:40` | ⚠️ |
| SCH-013 | Max concurrent agents enforced | ❌ (B5) | — | ❌ |

---

## 3. Memory Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| MEM-001 | Working: store→retrieve | `UT` | `crates/memory/tests/memory_tests.rs:8` | ✅ |
| MEM-002 | Working: FIFO eviction at capacity | `UT` | `crates/memory/tests/memory_tests.rs:25` | ✅ |
| MEM-003 | Working: content search | `UT` | `crates/memory/src/working.rs:173` | ✅ |
| MEM-004 | Working: per-agent isolation | `SI` — keyed by AgentId | `crates/memory/src/working.rs:11` | ✅ |
| MEM-005 | Episodic: store→retrieve | `UT` | `crates/memory/tests/memory_tests.rs:42` | ✅ |
| MEM-006 | Episodic: importance-based eviction | `SI` — `forget_below()` | `crates/memory/src/episodic.rs:195` | ✅ |
| MEM-007 | Episodic: query by EventType | `UT` | `crates/memory/src/episodic.rs:233` | ✅ |
| MEM-008 | Episodic: query by importance threshold | ❌ Not tested | — | ❌ |
| MEM-009 | Semantic: SPO fact store→query | `UT` | `crates/memory/tests/memory_tests.rs:57` | ✅ |
| MEM-010 | Semantic: triple-pattern queries | `SI` — `query_facts(subject, predicate, object)` | `crates/memory/src/semantic.rs:64` | ✅ |
| MEM-011 | Semantic: fact→concept consolidation | `UT` | `crates/memory/src/semantic.rs:207` | ✅ |
| MEM-012 | Semantic: concept graph traversal | ❌ Not tested | — | ❌ |
| MEM-013 | Semantic: relationships | `SI` — types defined | `crates/memory/src/semantic.rs:38` | ⚠️ |
| MEM-014 | Session: create→message→delete lifecycle | `UT` | `crates/memory/src/session.rs:201` | ✅ |
| MEM-015 | Session: max message enforcement | `UT` | `crates/memory/src/session.rs:218` | ✅ |
| MEM-016 | Session: message roles (User/Assistant/System/Tool) | `SI` — enum defined | `crates/memory/src/session.rs:40` | ✅ |
| MEM-017 | Unified system: cross-layer consolidation | `UT` | `crates/memory/src/lib.rs:83` | ✅ |
| MEM-018 | Unified system: aggregate statistics | `UT` | `crates/memory/tests/memory_tests.rs:89` | ✅ |
| MEM-019 | Memory persistence to disk | ❌ Not implemented | — | ❌ |
| MEM-020 | Concurrent access safety | ❌ Not tested | — | ❌ |

---

## 4. Event Bus Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| EVT-001 | Event creation and wrapping | `UT` | `crates/event/tests/event_bus_tests.rs:8` | ✅ |
| EVT-002 | Pub/sub: single subscriber | `UT` | `crates/event/tests/event_bus_tests.rs:15` | ✅ |
| EVT-003 | Pub/sub: multiple subscribers | `UT` | `crates/event/tests/event_bus_tests.rs:33` | ✅ |
| EVT-004 | Subscribe/unsubscribe count | `UT` | `crates/event/tests/event_bus_tests.rs:54` | ✅ |
| EVT-005 | Agent-ID filtering works | `UT` | `crates/event/src/bus.rs:188` | ✅ |
| EVT-006 | Event-type filtering works | ❌ (B3) | — | ❌ |
| EVT-007 | Publish with zero subscribers | ❌ (B1) | — | ❌ |
| EVT-008 | High-volume publish throughput | ❌ Not tested | — | ❌ |
| EVT-009 | Event serialization round-trip | ❌ Not tested | — | ❌ |
| EVT-010 | Event timestamp consistency | `SI` — all events have timestamp | `crates/event/src/event.rs:58-189` | ✅ |
| EVT-011 | All 21 event variants constructible | `SI` — enum with tagged serde | `crates/event/src/event.rs:56` | ✅ |

---

## 5. Policy Engine Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| POL-001 | Default allow (no rules) | `UT` | `crates/policy/tests/policy_tests.rs:10` | ✅ |
| POL-002 | Deny rule matched | `UT` | `crates/policy/tests/policy_tests.rs:30` | ✅ |
| POL-003 | RequireApproval effect | ❌ Not tested | — | ❌ |
| POL-004 | Modify effect | ❌ Not tested | — | ❌ |
| POL-005 | All condition: all must match | `UT` | `crates/policy/src/lib.rs:256` | ✅ |
| POL-006 | Any condition: any can match | `SI` — recursive evaluation | `crates/policy/src/lib.rs:165-172` | ⚠️ |
| POL-007 | Not condition: negation | `UT` | `crates/policy/src/lib.rs:256` | ✅ |
| POL-008 | ActionEquals condition | `UT` | `crates/policy/src/lib.rs:230` | ✅ |
| POL-009 | AgentEquals condition | ❌ Not tested | — | ❌ |
| POL-010 | ResourceEquals condition | ❌ Not tested | — | ❌ |
| POL-011 | RiskAtLeast condition | `UT` | `crates/policy/tests/policy_tests.rs:52` | ✅ |
| POL-012 | Rule priority: higher wins | `UT` | `crates/policy/tests/policy_tests.rs:76` | ✅ |
| POL-013 | Rule removal | `UT` | `crates/policy/tests/policy_tests.rs:102` | ✅ |
| POL-014 | Decision caching (same result) | `UT` | `crates/policy/src/lib.rs:281` | ✅ |
| POL-015 | Cache expiry (TTL passage) | ❌ Not tested | — | ❌ |
| POL-016 | Integrated into kernel path | ❌ Not wired | — | ❌ |

---

## 6. Kernel Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| KRN-001 | Kernel construction with config | `IT` | `tests/integration_tests.rs:77` | ✅ |
| KRN-002 | Agent spawn → registry entry | `IT` | `tests/integration_tests.rs:93` | ✅ |
| KRN-003 | Multiple agents registered | `IT` | `tests/integration_tests.rs:105` | ✅ |
| KRN-004 | Agent with Goal assigned | `IT` | `tests/integration_tests.rs:118` | ✅ |
| KRN-005 | Kernel run() loop starts | ❌ Not tested | — | ❌ |
| KRN-006 | Agent execution: observe→plan→execute→reflect→checkpoint | `SI` — `execute_agent()` | `crates/kernel/src/kernel.rs:154` | ⚠️ |
| KRN-007 | Agent re-scheduled after non-completion | `SI` — `yield_agent()` call | `crates/kernel/src/kernel.rs:187` | ⚠️ |
| KRN-008 | Agent not re-scheduled after completion | `SI` — `is_completed()` guard | `crates/kernel/src/kernel.rs:159` | ✅ |
| KRN-009 | Shutdown signal propagation | `SI` — `shutdown` flag check | `crates/kernel/src/kernel.rs:130` | ⚠️ |
| KRN-010 | RuntimeStarted event published | `SI` — in `run()` | `crates/kernel/src/kernel.rs:121` | ⚠️ |
| KRN-011 | RuntimeStopping event published | `SI` — in `shutdown()` | `crates/kernel/src/kernel.rs:199` | ⚠️ |
| KRN-012 | AgentCreated event published | `SI` — in `spawn_agent()` | `crates/kernel/src/kernel.rs:84` | ⚠️ |
| KRN-013 | GoalAssigned event published | `SI` — in `spawn_agent()` | `crates/kernel/src/kernel.rs:96` | ⚠️ |

---

## 7. Runtime API Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| RNT-001 | Builder pattern: workers(4) | `IT` | `tests/integration_tests.rs:78` | ⚠️ |
| RNT-002 | Builder pattern: max_agents(10) | `IT` | `tests/integration_tests.rs:79` | ⚠️ |
| RNT-003 | Builder pattern: event_bus_capacity(1000) | `EX` | `crates/runtime/examples/advanced_agent.rs:245` | ⚠️ |
| RNT-004 | Builder: build() returns runtime | `IT` | `tests/integration_tests.rs:82` | ✅ |
| RNT-005 | spawn(agent) → AgentId | `IT` | `tests/integration_tests.rs:95` | ✅ |
| RNT-006 | spawn(agent, goal) → AgentId | `IT` | `tests/integration_tests.rs:118` | ✅ |
| RNT-007 | start() launches background loop | `SI` — tokio::spawn | `crates/runtime/src/runtime.rs:56` | ⚠️ |
| RNT-008 | shutdown() signals stop | `SI` — sets flag | `crates/runtime/src/runtime.rs:68` | ⚠️ |
| RNT-009 | event_bus() returns bus reference | `SI` — accessor | `crates/runtime/src/runtime.rs:73` | ✅ |
| RNT-010 | kernel() returns kernel reference | `SI` — accessor | `crates/runtime/src/runtime.rs:78` | ✅ |

---

## 8. Identity Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| IDN-001 | Identity creation with UUID | `SI` — `Identity::new()` | `crates/identity/src/lib.rs:37` | ✅ |
| IDN-002 | Capability checking | `SI` — `has_capability()` | `crates/identity/src/lib.rs:56` | ✅ |
| IDN-003 | Trust score update (clamped 0.0–1.0) | `SI` — `update_trust()` | `crates/identity/src/lib.rs:60` | ✅ |
| IDN-004 | Identity status (Active/Suspended/Revoked/Archived) | `SI` — enum defined | `crates/identity/src/lib.rs:66` | ✅ |
| IDN-005 | Identity matches real agent_id | ❌ (B7) | — | ❌ |

---

## 9. Workflow Engine Verification

| ID | Requirement | Verification Method | Test/Inspection Location | Status |
|----|------------|---------------------|--------------------------|--------|
| WF-001 | Definition registration | `SI` — `register_definition()` | `crates/workflow-engine/src/lib.rs:130` | ⚠️ |
| WF-002 | Instance creation | `SI` — `create_instance()` | `crates/workflow-engine/src/lib.rs:135` | ⚠️ |
| WF-003 | Instance state transitions (Created→Running→Paused→Cancelled) | `SI` — methods check state | `crates/workflow-engine/src/lib.rs:172,188` | ⚠️ |
| WF-004 | Invalid state transition rejected | `SI` — error returned | `crates/workflow-engine/src/lib.rs:178` | ✅ |
| WF-005 | Running instances query | `SI` — `running_instances()` | `crates/workflow-engine/src/lib.rs:208` | ⚠️ |
| WF-006 | Workflow history tracking | `SI` — `history: Vec<WorkflowEvent>` | `crates/workflow-engine/src/lib.rs:95` | ⚠️ |

---

## 10. Example Verification

| ID | Example | Expected Behavior | Actual Behavior | Status |
|----|---------|-------------------|-----------------|--------|
| EX-001 | `basic_agent.rs` | Agent runs 3-step research cycle to completion | Panics at spawn (B1) | ❌ |
| EX-002 | `multi_agent.rs` | 3 agents with different priorities execute concurrently | Panics at spawn (B1) | ❌ |
| EX-003 | `advanced_agent.rs` | Multi-phase agent publishes events, transitions through 5 phases | Panics at spawn (B1) | ❌ |

---

## 11. Formal Verification Readiness

| ID | Property | Method | Status | Prerequisites |
|----|----------|--------|--------|---------------|
| FM-001 | No agent executes without policy authorization | Loom/TLA+ | ❌ | Policy must be integrated first (P3) |
| FM-002 | Every submitted agent eventually executes (liveness) | TLA+ | ❌ | Concurrent execution must be implemented (P1) |
| FM-003 | No agent permanently starves (fairness) | TLA+ | ❌ | FairPolicy must be wired (P1) |
| FM-004 | Checkpoint + replay = deterministic restoration | Loom | ❌ | Checkpoint system must exist (P2) |
| FM-005 | Agent working memory never shared without permission | Loom | ❌ | Memory isolation enforcement needed |
| FM-006 | Scheduler deadlock freedom | Loom | ❌ | Concurrent execution needed |
| FM-007 | Event bus: all subscribers receive published events | Proptest | ❌ | B1 must be fixed (P0) |

---

## 12. Verification Summary

| Category | Total Items | ✅ Verified | ⚠️ Partial | ❌ Not Verified |
|----------|------------|------------|------------|----------------|
| Agent Lifecycle | 8 | 3 | 4 | 1 |
| Scheduling | 13 | 3 | 2 | 8 |
| Memory | 20 | 12 | 2 | 6 |
| Event Bus | 11 | 5 | 0 | 6 |
| Policy Engine | 16 | 7 | 1 | 8 |
| Kernel | 13 | 4 | 7 | 2 |
| Runtime API | 10 | 3 | 6 | 1 |
| Identity | 5 | 4 | 0 | 1 |
| Workflow Engine | 6 | 1 | 5 | 0 |
| Examples | 3 | 0 | 0 | 3 |
| Formal Readiness | 7 | 0 | 0 | 7 |
| **TOTALS** | **112** | **42 (38%)** | **27 (24%)** | **43 (38%)** |

---

## 13. Verification Gap Priority

### 🔴 Critical (blocks basic functionality)
1. **EVT-007** — Publish with zero subscribers (B1)
2. **EX-001,2,3** — All three examples broken (cascades from B1)
3. **EVT-006** — Event-type filtering (B3)

### 🟠 High (blocks headline features)
4. **SCH-008** — Policy wired into scheduler (B2)
5. **KRN-005** — Kernel run() loop end-to-end test
6. **SCH-013** — Concurrent execution (B5)
7. **SCH-002** — Aging accumulation (B4)

### 🟡 Medium (correctness gaps)
8. **IDN-005** — Identity matches agent_id (B7)
9. **AGT-003,004** — Complete lifecycle test
10. **POL-016** — Policy integration into kernel
11. **MEM-020** — Concurrent memory access

---

*Generated 2026-07-22 from source inspection.*
