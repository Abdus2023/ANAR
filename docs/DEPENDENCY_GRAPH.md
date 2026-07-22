# Crate Dependency Graph & Integration Status

**Repository:** `Abdus2023/ANAR` @ `bb2f1ce`
**Date:** 2026-07-22
**Purpose:** Visualize the 15-crate workspace with integration status on every edge — making gaps immediately visible.

---

## 1. Full Dependency Graph

```
                              ┌─────────────────────────┐
                              │     anar-runtime          │  Entry point, builder, examples
                              │  (572 LOC)  Builds on:   │
                              │  kernel + re-exports      │
                              └────────────┬──────────────┘
                                           │ ✅ CONSUMED
                                           ▼
                              ┌─────────────────────────┐
                              │     anar-kernel           │  Core coordinator, event loop
                              │  (302 LOC)  Coordinates: │
                              │  agent, scheduler,       │
                              │  event, memory, identity │
                              └────────────┬──────────────┘
                                           │
          ┌────────────────┬───────────────┼───────────────┬────────────────┐
          │                │               │               │                │
          ▼                ▼               ▼               ▼                ▼
   ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐
   │  anar-agent   │ │anar-scheduler│ │  anar-event   │ │ anar-memory  │ │anar-identity │
   │  (425 LOC)    │ │  (650 LOC)   │ │  (476 LOC)    │ │ (1181 LOC)   │ │  (101 LOC)   │
   │               │ │              │ │               │ │              │ │              │
   │ Agent trait   │ │ 7 policies   │ │ 21 events     │ │ 4 layers     │ │ Capabilities │
   │ Lifecycle FSM │ │ Priority Q   │ │ Pub/sub bus   │ │ Consolidation│ │ Trust scores │
   │ Registry      │ │ Budget model │ │ EventFilter   │ │ Stats        │ │              │
   └──────┬───────┘ └──────┬───────┘ └──────┬────────┘ └──────┬───────┘ └──────┬───────┘
          │                │               │               │                │
          │ ✅ CONSUMED    │ ✅ CONSUMED   │ ✅ CONSUMED   │ ⚠️ PARTIAL    │ ✅ CONSUMED
          │                │               │               │                │
          ▼                ▼               ▼               ▼                ▼
     ┌─────────────────────────────────────────────────────────────────────────────┐
     │                          ALL CONSUMED BY KERNEL                               │
     └─────────────────────────────────────────────────────────────────────────────┘

                              ┌──────────────────────────────────────────┐
                              │     DESIGNED BUT NOT YET CONSUMED         │
                              │  (types defined, no kernel integration)   │
                              └────────────┬─────────────────────────────┘
                                           │
          ┌────────┬──────────┬───────────┼───────────┬──────────┬────────┐
          │        │          │           │           │          │        │
          ▼        ▼          ▼           ▼           ▼          ▼        ▼
   ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐
   │anar-tool │ │anar-policy│ │anar-work-│ │anar-work-│ │anar-comm │ │anar-secu-│
   │(160 LOC) │ │(411 LOC)  │ │flow      │ │flow-eng  │ │(161 LOC) │ │rity      │
   │          │ │           │ │(141 LOC) │ │(242 LOC) │ │          │ │(137 LOC) │
   │ Registry │ │ Rule eng  │ │          │ │          │ │ Mailbox  │ │ Cap token│
   │ Discover │ │ Caching   │ │ Graph    │ │ Instance │ │ Routing  │ │ Sandbox  │
   │ WASM/MCP │ │ Risk      │ │ FSM      │ │ DAG exec │ │ MCP/A2A  │ │ Threats  │
   └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────┘
        │              │            │            │            │            │
        │              │            │            │            │            │
        ▼              ▼            ▼            ▼            ▼            ▼
   ┌──────────┐ ┌──────────┐ ┌──────────┐
   │anar-stor │ │anar-tele │ │   ALL DEPEND ON anar-event                │
   │age       │ │metry     │ │                                            │
   │(110 LOC) │ │(109 LOC) │ │  And nothing depends on them (yet).       │
   │          │ │          │ │                                            │
   │Checkpoint│ │Spans     │ │  Edge status: 🔲 Types defined, unused    │
   │Snapshots │ │Metrics   │ │                                            │
   │Artifacts │ │Decisions │ └────────────────────────────────────────────┘
   └──────────┘ └──────────┘
```

---

## 2. Edge Status Legend

| Symbol | Meaning | Count |
|--------|---------|-------|
| ✅ CONSUMED | Crate is imported and actively used by at least one other crate | 8 |
| ⚠️ PARTIAL | Crate exists but is only partially wired (e.g., kernel uses bare memory, not MemorySystem) | 1 |
| 🔲 UNUSED | Crate defines types/traits but nothing in the runtime imports or calls it | 8 |

---

## 3. Integration Status Per Edge

| Consumer | Dependency | Edge Type | Status | What's Missing |
|----------|-----------|-----------|--------|----------------|
| `anar-runtime` | `anar-kernel` | Composition | ✅ | — |
| `anar-kernel` | `anar-agent` | Coordination | ✅ | — |
| `anar-kernel` | `anar-scheduler` | Coordination | ✅ | Policy not wired (B2) |
| `anar-kernel` | `anar-event` | Coordination | ✅ | Zero-subscriber bug (B1) |
| `anar-kernel` | `anar-memory` | Coordination | ⚠️ | Uses bare Working/Episodic, not MemorySystem |
| `anar-kernel` | `anar-identity` | Coordination | ✅ | — |
| `anar-kernel` | `anar-policy` | Enforcement | 🔲 | Never calls `policy.evaluate()` |
| `anar-kernel` | `anar-tool` | Capability | 🔲 | Never uses `ToolRegistry` |
| `anar-kernel` | `anar-communication` | Messaging | 🔲 | Never uses `Mailbox` or `AgentMessage` |
| `anar-kernel` | `anar-security` | Isolation | 🔲 | Never checks capabilities or creates sandboxes |
| `anar-kernel` | `anar-storage` | Persistence | 🔲 | Never saves checkpoints or snapshots |
| `anar-kernel` | `anar-telemetry` | Observability | 🔲 | Never records spans, metrics, or decisions |
| `anar-kernel` | `anar-workflow-engine` | Execution | 🔲 | Never creates or runs workflows |
| `anar-agent` | `anar-event` | Typedef | ✅ | AgentId, Goal, Priority types |
| `anar-agent` | `anar-identity` | Typedef | ✅ | Identity struct |
| `anar-scheduler` | `anar-event` | Typedef | ✅ | AgentId, Priority types |
| `anar-scheduler` | `anar-agent` | Typedef | ✅ | AgentState enum |
| `anar-memory` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-identity` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-policy` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-tool` | `anar-event` | Typedef | ✅ | AgentId, ToolId types |
| `anar-communication` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-security` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-storage` | `anar-event` | Typedef | ✅ | AgentId type |
| `anar-telemetry` | `anar-event` | Typedef | ✅ | AgentId type |

**Key observation:** 8 out of 17 crate-to-crate edges from the kernel are 🔲 UNUSED. These are the integration gaps.

---

## 4. Layers View

```
┌───────────────────────────────────────────────────────────┐
│                    PUBLIC API LAYER                         │
│  anar-runtime  ────────────────────────────────────────── │
│  (consumes kernel; re-exports types)                       │
└───────────────────────────┬───────────────────────────────┘
                            │
┌───────────────────────────▼───────────────────────────────┐
│                    KERNEL LAYER                             │
│  anar-kernel                                               │
│  ┌─────────────────────────────────────────────────────┐  │
│  │  COORDINATES (✅ IMPLEMENTED)                        │  │
│  │  anar-agent  anar-scheduler  anar-event              │  │
│  │  anar-memory  anar-identity                         │  │
│  └─────────────────────────────────────────────────────┘  │
│  ┌─────────────────────────────────────────────────────┐  │
│  │  SHOULD COORDINATE (🔲 DESIGNED, UNUSED)             │  │
│  │  anar-policy  anar-tool  anar-communication          │  │
│  │  anar-security  anar-storage  anar-telemetry         │  │
│  │  anar-workflow-engine                                │  │
│  └─────────────────────────────────────────────────────┘  │
└───────────────────────────────────────────────────────────┘
                            │
┌───────────────────────────▼───────────────────────────────┐
│                 ASYNC EXECUTION LAYER                       │
│  Tokio (external)                                          │
└───────────────────────────────────────────────────────────┘
```

---

## 5. Integration Gap Summary

| Crate | Has Working Logic? | Consumed by Kernel? | Priority to Wire |
|-------|-------------------|---------------------|-----------------|
| `anar-policy` | ✅ Full rule engine | 🔲 No | **M3** (governance) |
| `anar-tool` | ✅ Registry only | 🔲 No | M4 (sandbox) |
| `anar-workflow-engine` | ✅ Instance mgmt | 🔲 No | M4 (workflows) |
| `anar-communication` | ✅ Mailbox only | 🔲 No | M4 (A2A) |
| `anar-security` | 🔲 Types only | 🔲 No | M3 (governance) |
| `anar-storage` | 🔲 Types only | 🔲 No | M3 (persistence) |
| `anar-telemetry` | 🔲 Types only | 🔲 No | M3 (observability) |
| `anar-workflow` | 🔲 Types only | 🔲 No | M4 (workflows) |

---

## 6. Recommended Wiring Order

Based on the milestone plan in [ROADMAP.md](ROADMAP.md):

```
M1 (v0.1):  Fix anar-event path (B1, B6, B3)
            Wire anar-scheduler policy (B2)
            Fix anar-identity (B7)

M2 (v0.2):  Wire anar-policy → kernel
            Wire anar-security → kernel
            Wire unified anar-memory → kernel

M3 (v0.3):  Wire anar-storage → kernel
            Wire anar-telemetry → kernel

M4 (v0.4):  Wire anar-tool → kernel
            Wire anar-communication → kernel
            Wire anar-workflow-engine → kernel
```

---

*Generated 2026-07-22 from Cargo.toml and source inspection.*
