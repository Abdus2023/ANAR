# Roadmap & Release Plan

**Repository:** `Abdus2023/ANAR`
**Date:** 2026-07-22
**Purpose:** Translate the architecture audit into a phased delivery plan with concrete milestones.

---

## Overview

This roadmap bridges the gap between **analysis** ([ANALYSIS.md](../ANALYSIS.md)) and **delivery**. Each release targets a coherent milestone with specific deliverables, acceptance criteria, and dependencies mapped from the bug list and traceability docs.

---

## v0.1 — Stable Runtime

> **Goal:** The runtime executes reliably end-to-end. Examples work. Scheduler is wired.

| ID | Deliverable | Bugs Addressed | Acceptance Criteria |
|----|------------|---------------|---------------------|
| R1.1 | Fix `EventBus::publish` to tolerate zero subscribers | B1 | `cargo run --example basic_agent` succeeds |
| R1.2 | Bridge agent-published events into the event bus | B6 | Agent-published events reach subscribers |
| R1.3 | Fix event-type filtering | B3 | `EventFilter { event_types: ["AgentStarted"] }` actually matches |
| R1.4 | Wire `SchedulingPolicy` into `submit`/`yield`/`schedule_next` | B2 | Changing policy changes scheduling order |
| R1.5 | Unify priority scales across submit, yield, and policies | B10 | Priority ordering is consistent |
| R1.6 | Preserve `ScheduledAgent` state across reschedules | B4 | Aging and deadline urgency accumulate |
| R1.7 | Add end-to-end test: spawn → start → assert Completed | — | Test passes; CI catches regressions |
| R1.8 | Update README quick-start to real API; add `workflow_demo` | — | README code compiles and runs |
| R1.9 | Fix identity keying (use real agent_id) | B7 | `ctx.agent_id()` returns the actual agent ID |
| R1.10 | Add `.github/workflows/ci.yml` (fmt + clippy + test) | — | CI runs on push |

**Release artifact:** A runtime where `cargo test && cargo run --example basic_agent` both pass cleanly.

---

## v0.2 — True Async Runtime

> **Goal:** Agents execute concurrently with cooperative yielding. Policy and resource budgets are enforced.

| ID | Deliverable | Bugs Addressed | Acceptance Criteria |
|----|------------|---------------|---------------------|
| R2.1 | Spawn a Tokio task per agent, bounded by `max_concurrent` semaphore | B5 | Multiple agents make progress in parallel |
| R2.2 | Integrate `AgentYield` into kernel loop | B5 | `NeedTool`/`NeedMemory`/`Waiting` actually pause the agent |
| R2.3 | Add cancellation tokens and per-step timeouts | B12 | Hung agent doesn't block shutdown |
| R2.4 | Fix `FairPolicy::should_schedule` tautology | B9 | FairPolicy actually prevents starvation |
| R2.5 | Sync `AgentHandle.state` with actual agent state | B8 | `agents_by_state()` returns correct results |
| R2.6 | Add transactional consistency between scheduler queue and map | B11 | Race between pop and lookup is eliminated |
| R2.7 | Enforce `PolicyEngine` on agent execute/tool path | — | Deny rules actually block agent actions |
| R2.8 | Enforce `ResourceBudget` (tokens, CPU, memory, cost) | — | Agents exceeding budget are preempted |
| R2.9 | Expose `MemorySystem` + tool handles through `AgentContext` | — | Agents can access memory and tools from context |
| R2.10 | Add concurrency stress tests | — | 10+ agents running simultaneously without deadlock |

**Release artifact:** An async runtime where agents execute concurrently, scheduling policies control order, and governance is enforced.

---

## v0.3 — Persistent Memory & Recovery

> **Goal:** Agent state survives restarts. Events are replayable.

| ID | Deliverable | Acceptance Criteria |
|----|------------|---------------------|
| R3.1 | SQLite backend for all four memory layers | Memory persists across process restart |
| R3.2 | Durable checkpoints: save/restore agent state | Agent resumes from last checkpoint after crash |
| R3.3 | Event sourcing: `State_t = Replay(Events₀...ₜ)` | Full agent state can be reconstructed from event log |
| R3.4 | Snapshot-accelerated recovery | Recovery time is bounded by snapshot interval |
| R3.5 | Write-ahead logging for crash consistency | No partial writes survive a crash |
| R3.6 | Content-addressed artifact storage | Artifact integrity is verifiable by hash |
| R3.7 | Retention policies (TTL, importance-based forgetting) | Memory growth is bounded over long-running agents |
| R3.8 | Integration tests for crash-recovery cycles | Agent resumes correctly after simulated crash |

**Release artifact:** A durable runtime where agent identity and memory survive process restarts.

---

## v0.4 — Tool Sandbox & Protocol Support

> **Goal:** Agents can safely invoke external tools. Multi-runtime communication works.

| ID | Deliverable | Acceptance Criteria |
|----|------------|---------------------|
| R4.1 | WASM sandbox execution backend | Tools run in isolated WASM memory |
| R4.2 | HTTP tool backend with host allowlisting | Tools can call external APIs under policy control |
| R4.3 | MCP protocol support for tool discovery | ANAR agents discover and invoke MCP-compatible tools |
| R4.4 | A2A protocol for agent-to-agent communication | Agents across runtimes coordinate via A2A |
| R4.5 | Agent mailboxes with persistence and routing | Messages survive agent/process restarts |
| R4.6 | Agent discovery service | Agents can find each other by capability |
| R4.7 | Security kernel enforcement on all tool invocations | `Allow = Identity + Capability + Policy + Context + Risk` |
| R4.8 | Prompt injection defense (instruction hierarchy) | LLM tool calls are sandboxed against injection |

**Release artifact:** An agent runtime with governed, sandboxed tool execution and multi-agent protocol support.

---

## v1.0 — Distributed Runtime

> **Goal:** ANAR scales across nodes. Performance is benchmarked. Stability is guaranteed.

| ID | Deliverable | Acceptance Criteria |
|----|------------|---------------------|
| R5.1 | Distributed scheduler with multi-node placement | Agents are placed on nodes by resource availability |
| R5.2 | Agent migration (live transfer between nodes) | Running agent moves to another node without data loss |
| R5.3 | Cluster consensus for runtime configuration | Runtimes agree on agent inventory and policy |
| R5.4 | Federation between ANAR runtimes | Agents in different clusters can communicate |
| R5.5 | Performance benchmarks vs. bare Tokio | Scheduling overhead is measured and documented |
| R5.6 | TLA+ specification for scheduler correctness | Liveness and fairness are formally verified |
| R5.7 | Loom concurrency model checking | Deadlock freedom and memory isolation verified |
| R5.8 | Production deployment guide | Runbook for operating ANAR in production |
| R5.9 | Stability guarantees (API semver, MSRV policy) | Breaking changes follow semver; MSRV is documented |

**Release artifact:** A production-grade, distributed agent runtime with formal verification and documented performance characteristics.

---

## Dependency Graph Across Releases

```
v0.1 (Stable) ──────────────► v0.2 (Async) ──────────────► v0.3 (Persistent)
     │                              │                              │
     │ Fix B1, B6, B3               │ Add concurrency              │ Add storage
     │ Wire scheduler               │ Enforce policy               │ Event sourcing
     │ Fix identity                 │ Resource budgets             │ Recovery
     │                              │                              │
     └──────────────────────────────┴──────────────────────────────┘
                                      │
                                      ▼
                               v0.4 (Tools) ──────────────► v1.0 (Distributed)
                                      │                              │
                                      │ WASM sandbox                 │ Multi-node
                                      │ MCP/A2A                      │ Benchmarks
                                      │ Security kernel              │ Formal verification
                                      │                              │
```

---

## Status Tracking

| Release | Status | Target | Key Risk |
|---------|--------|--------|----------|
| v0.1 | 🔴 Not started | — | B1 confirmation needed (static-only) |
| v0.2 | 🔴 Not started | After v0.1 | Concurrency bugs with shared state |
| v0.3 | 🔴 Not started | After v0.2 | SQLite schema design for cognitive memory |
| v0.4 | 🔴 Not started | After v0.3 | WASM runtime dependency |
| v1.0 | 🔴 Not started | After v0.4 | Distributed consensus complexity |

---

## Quick Reference: Bug → Release Mapping

| Bug | Severity | Addressed In |
|-----|----------|-------------|
| B1 — Publish with zero subscribers | 🔴 | v0.1 (R1.1) |
| B2 — Policy never invoked | 🔴 | v0.1 (R1.4) |
| B3 — Event-type filtering broken | 🔴 | v0.1 (R1.3) |
| B4 — Scheduling state discarded | 🟠 | v0.1 (R1.6) |
| B5 — No concurrency | 🟠 | v0.2 (R2.1, R2.2) |
| B6 — Agent events go nowhere | 🟠 | v0.1 (R1.2) |
| B7 — Identity mis-keyed | 🟠 | v0.1 (R1.9) |
| B8 — Handle state drift | 🟡 | v0.2 (R2.5) |
| B9 — FairPolicy tautology | 🟡 | v0.2 (R2.4) |
| B10 — Inconsistent priority scales | 🟡 | v0.1 (R1.5) |
| B11 — Unsynchronized scheduler locks | 🟡 | v0.2 (R2.6) |
| B12 — Cooperative-only shutdown | 🟡 | v0.2 (R2.3) |

---

*Generated 2026-07-22 from ANALYSIS.md and traceability documentation.*
