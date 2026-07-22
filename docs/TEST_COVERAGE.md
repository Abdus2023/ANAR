# Test Coverage Documentation

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22

---

## 1. Test Inventory

### 1.1 Test Files

| # | File | Lines | Tests | Type |
|---|------|-------|-------|------|
| 1 | `crates/event/tests/event_bus_tests.rs` | 74 | 4 | Unit |
| 2 | `crates/event/src/bus.rs` (inline) | — | 2 | Unit |
| 3 | `crates/scheduler/tests/scheduler_tests.rs` | 72 | 4 | Unit |
| 4 | `crates/scheduler/src/policy.rs` (inline) | — | 3 | Unit |
| 5 | `crates/memory/tests/memory_tests.rs` | 103 | 6 | Unit |
| 6 | `crates/memory/src/working.rs` (inline) | — | 3 | Unit |
| 7 | `crates/memory/src/episodic.rs` (inline) | — | 3 | Unit |
| 8 | `crates/memory/src/semantic.rs` (inline) | — | 2 | Unit |
| 9 | `crates/memory/src/session.rs` (inline) | — | 2 | Unit |
| 10 | `crates/memory/src/lib.rs` (inline) | — | 1 | Integration |
| 11 | `crates/policy/tests/policy_tests.rs` | 122 | 5 | Unit |
| 12 | `crates/policy/src/lib.rs` (inline) | — | 3 | Unit |
| 13 | `tests/integration_tests.rs` | 135 | 4 | Integration |
| **Total** | | **~506** | **42** | |

### 1.2 Unit Tests by Crate

#### `anar-event` (6 tests)

| Test | Location | What it verifies |
|------|----------|-----------------|
| `test_event_creation` | `event_bus_tests.rs:8` | Event wrapping, source tracking |
| `test_event_bus_pub_sub` | `event_bus_tests.rs:15` | Publish→subscribe delivery |
| `test_multiple_subscribers` | `event_bus_tests.rs:33` | Broadcast to multiple receivers |
| `test_subscriber_count` | `event_bus_tests.rs:54` | Subscribe/unsubscribe count tracking |
| `test_event_bus_publish_subscribe` | `bus.rs:173` | Basic pub/sub with event ID assertion |
| `test_filtered_subscription` | `bus.rs:188` | Agent-ID-based filtering (BUG: event-type filtering never tested successfully) |

**Coverage gaps:**
- ❌ Event-type filtering not validated (B3)
- ❌ No backpressure/overflow test
- ❌ No concurrent publish test
- ❌ No `RuntimeEvent` serialization round-trip

#### `anar-scheduler` (7 tests)

| Test | Location | What it verifies |
|------|----------|-----------------|
| `test_scheduler_submit_and_schedule` | `scheduler_tests.rs:8` | Submit→dequeue flow |
| `test_priority_ordering` | `scheduler_tests.rs:23` | High priority dequeued before Low |
| `test_scheduler_cancel` | `scheduler_tests.rs:40` | Cancel removes from queue |
| `test_resource_budget` | `scheduler_tests.rs:54` | Budget struct field setting |
| `test_priority_policy` | `policy.rs:282` | Critical > Normal priority |
| `test_cost_aware_policy` | `policy.rs:290` | Cost threshold enforcement |
| `test_deadline_policy` | `policy.rs:305` | EDF: closer deadline = higher priority |

**Coverage gaps:**
- ❌ Policy integration with scheduler (policies tested in isolation — B2)
- ❌ FairPolicy aging accumulation
- ❌ TokenAwarePolicy
- ❌ CompositePolicy composition
- ❌ Concurrent submit/schedule
- ❌ `yield_agent` / `suspend` / `resume` flows
- ❌ `all_agents()` return correctness

#### `anar-memory` (17 tests)

| Test | Location | What it verifies |
|------|----------|-----------------|
| `test_store_and_retrieve` (working) | `working.rs:150` | Store→retrieve cycle |
| `test_capacity_eviction` | `working.rs:161` | FIFO eviction at capacity |
| `test_search` | `working.rs:173` | Content search |
| `test_store_and_retrieve` (episodic) | `episodic.rs:217` | Episode store→retrieve |
| `test_query_by_type` | `episodic.rs:233` | Filter by EventType |
| `test_forget` | `episodic.rs:247` | Importance-based forgetting |
| `test_store_and_query_fact` | `semantic.rs:194` | SPO fact store→query |
| `test_consolidation` | `semantic.rs:207` | Fact→concept consolidation |
| `test_session_lifecycle` | `session.rs:201` | Create→message→delete cycle |
| `test_message_limit` | `session.rs:218` | Max messages enforcement |
| `test_memory_system_integration` | `lib.rs:83` | Cross-layer store+stats |
| `test_working_memory_store_retrieve` | `memory_tests.rs:8` | External test for working |
| `test_working_memory_eviction` | `memory_tests.rs:25` | External test for eviction |
| `test_episodic_memory` | `memory_tests.rs:42` | External test for episodic |
| `test_semantic_memory_facts` | `memory_tests.rs:57` | External test for semantic |
| `test_session_memory` | `memory_tests.rs:76` | External test for session |
| `test_memory_system_stats` | `memory_tests.rs:89` | External test for MemorySystem |

**Coverage gaps:**
- ❌ `WorkingMemory::recent()` not tested
- ❌ `WorkingMemory::remove()` not tested
- ❌ `EpisodicMemory::recent()` not tested
- ❌ `EpisodicMemory::important()` not tested
- ❌ `EpisodicMemory::search()` not tested
- ❌ `SemanticMemory::store_concept()` / `query_concepts()` not tested independently
- ❌ `SemanticMemory::store_relationship()` / `query_relationships()` not tested
- ❌ `SemanticMemory::get_concept_graph()` not tested
- ❌ `SessionMemory::list_sessions()` not tested
- ❌ Concurrent access to any memory layer

#### `anar-policy` (8 tests)

| Test | Location | What it verifies |
|------|----------|-----------------|
| `test_basic_policy` | `lib.rs:230` | Deny rule for specific action |
| `test_compound_condition` | `lib.rs:256` | All+Not compound conditions |
| `test_cache` | `lib.rs:281` | Decision caching |
| `test_default_allow` | `policy_tests.rs:10` | Default behavior without rules |
| `test_deny_rule` | `policy_tests.rs:30` | Deny effect |
| `test_compound_rules` | `policy_tests.rs:52` | RiskAtLeast condition |
| `test_rule_priority` | `policy_tests.rs:76` | Higher priority wins over Always |
| `test_remove_rule` | `policy_tests.rs:102` | Rule removal |

**Coverage gaps:**
- ❌ `RequireApproval` effect path
- ❌ `Modify` effect path
- ❌ `Log` effect path
- ❌ Cache expiry (TTL passage)
- ❌ `AgentEquals` condition
- ❌ `ResourceEquals` condition
- ❌ Concurrent evaluation
- ❌ Cache key collision (different context, same key)

#### `tests/integration_tests.rs` (4 tests)

| Test | Location | What it verifies |
|------|----------|-----------------|
| `test_runtime_creation` | `integration_tests.rs:77` | Builder→build lifecycle |
| `test_agent_spawn` | `integration_tests.rs:93` | Spawn→registry count |
| `test_multiple_agents` | `integration_tests.rs:105` | 5 agents registered |
| `test_agent_with_goal` | `integration_tests.rs:118` | Spawn with Goal |

**Critical gap:** ❌ **No test ever calls `AgentKernel::run()` or `AgentRuntime::start()`.** This is why B1 (publish-with-zero-subscribers) and B6 (dead event receiver) were never caught.

---

## 2. Coverage by Subsystem

| Subsystem | Source LOC | Test LOC | Test/Source Ratio | Key Methods Tested | Key Methods Untested |
|-----------|-----------|----------|-------------------|-------------------|---------------------|
| `anar-event` | 476 | ~133 | 0.28 | publish, subscribe, filtered-sub | event-type filtering, backpressure |
| `anar-agent` | 425 | 0* | 0.00 | — | lifecycle transitions, registry ops |
| `anar-scheduler` | 650 | ~82 | 0.13 | submit, schedule_next, policy isolation | yield, suspend, resume, policy integration |
| `anar-memory` | 1181 | ~199 | 0.17 | store/get for all 4 layers | search, recent, remove, graph traversal |
| `anar-policy` | 411 | ~205 | 0.50 | evaluate, add/remove rules | cache expiry, all condition types |
| `anar-kernel` | 302 | 0 | 0.00 | — | run(), execute_agent(), spawn_agent() |
| `anar-runtime` | 572 | 0 | 0.00 | — | start(), shutdown() |
| `anar-identity` | 101 | 0 | 0.00 | — | capability checks, trust score |
| `anar-workflow-engine` | 242 | 0 | 0.00 | — | register, create, pause, resume, cancel |
| Interface-only crates | 718 | 0 | 0.00 | — | — |
| Integration | 134 | 134 | 1.00 | spawn, registry count | run() loop |

*Note: `anar-agent` tested indirectly through integration tests and examples.*

---

## 3. Test Adequacy by Quality Dimension

### 3.1 Functional Correctness — ⭐⭐☆☆☆

| Risk | Details |
|------|---------|
| **Untested execution path** | The entire `run()` loop is untested; B1/B6 would be caught by a single end-to-end test |
| **Untested state transitions** | Agent lifecycle FSM has 22 valid transitions; none verified in tests |
| **Untested error paths** | `AgentError`, `SchedulerError`, `KernelError` variants not systematically triggered |

### 3.2 Concurrency Safety — ⭐☆☆☆☆

| Risk | Details |
|------|---------|
| **No concurrent tests** | All tests run single-threaded; no `tokio::spawn` concurrency tests |
| **No race condition tests** | `DashMap` usage, dual-lock scheduler not stress-tested |
| **No deadlock tests** | `RwLock` acquisition ordering not verified |

### 3.3 Regression Prevention — ⭐☆☆☆☆

| Risk | Details |
|------|---------|
| **No CI** | No `.github/workflows/` directory |
| **No automated checks** | No clippy, rustfmt, or audit config |
| **No benchmark baseline** | No `benches/` directory; no performance regression detection |

### 3.4 Integration Testing — ⭐⭐☆☆☆

| Risk | Details |
|------|---------|
| **Shallow integration** | Tests stop at `spawn()`; never exercise the cognitive loop |
| **No multi-crate integration** | Each crate tested in isolation; no kernel+scheduler+event combined test |
| **No example-as-test** | Examples are not run in CI |

---

## 4. Examples Coverage

| Example | Lines | What it demonstrates | Run Status |
|---------|-------|---------------------|------------|
| `basic_agent.rs` | 159 | Single agent with 3-step lifecycle | 🔴 Broken (B1) |
| `multi_agent.rs` | 190 | 3 agents with different priorities | 🔴 Broken (B1) |
| `advanced_agent.rs` | 286 | Multi-phase agent with events | 🔴 Broken (B1) |

All three examples fail at `runtime.spawn()` because `EventBus::publish` fails with zero subscribers.

---

## 5. Test Gaps by Bug

| Bug | Severity | Would be caught by | Test to add |
|-----|----------|-------------------|-------------|
| B1 — Publish with zero subscribers | 🔴 Critical | End-to-end test calling `run()` | `test_basic_agent_lifecycle` |
| B2 — Policy never invoked | 🔴 Critical | Integration test with FairPolicy | `test_scheduler_uses_policy` |
| B3 — Event-type filtering broken | 🔴 Critical | Unit test with `event_types` filter | `test_event_type_filter_matches` |
| B4 — Scheduling state discarded | 🟠 Medium | Multi-yield integration test | `test_aging_accumulates_across_yields` |
| B5 — No concurrency | 🟠 Medium | Concurrent multi-agent test | `test_agents_run_concurrently` |
| B6 — Agent events go nowhere | 🟠 Medium | End-to-end event listener test | `test_agent_published_events_reachable` |
| B7 — Identity mis-keyed | 🟠 Medium | Identity unit test | `test_identity_matches_agent_id` |
| B8 — Handle state drift | 🟡 Low | Registry state query test | `test_registry_state_matches_agent` |

---

## 6. Recommended Test Additions

### P0 — Critical (unblock examples)

1. **`test_end_to_end_agent_execution`** — spawn → start → verify agent reaches Completed
2. **`test_event_bus_no_receivers`** — publish without subscribers should succeed
3. **`test_event_type_filtering`** — verify `event_types` filter actually matches

### P1 — Important (scheduling correctness)

4. **`test_scheduler_with_fair_policy`** — verify aging bonus increases over time
5. **`test_yield_preserves_state`** — verify ScheduledAgent state after yield→reschedule
6. **`test_concurrent_agent_execution`** — two agents making progress in parallel
7. **`test_agent_event_publication`** — agent publishes event → subscriber receives it

### P2 — Completeness

8. **`test_all_agent_state_transitions`** — parameterized test of all 22 transitions
9. **`test_policy_enforcement_in_kernel`** — kernel consults policy before execute
10. **`test_memory_concurrent_access`** — multiple agents reading/writing memory
11. **`test_workflow_engine_lifecycle`** — create → start → pause → resume → cancel
12. **`test_cache_expiry`** — policy cache TTL elapses

---

## 7. Test Architecture Recommendations

```
tests/
├── integration_tests.rs          # Existing: spawn + registry
├── end_to_end_tests.rs           # NEW: run() loop, agent completion
├── concurrency_tests.rs          # NEW: parallel agents, race conditions
├── scheduling_tests.rs           # NEW: policy integration, aging
└── fixtures/
    ├── mod.rs                    # Shared test agents
    └── counter_agent.rs          # Reusable CounterAgent fixture
```

---

*Generated 2026-07-22 from source inspection.*
