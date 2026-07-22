# ANAR Architecture Diagram

## System Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                        Agent Applications                            │
│   Research Agent  │  Coding Agent  │  Analysis Agent  │  Custom     │
└───────────────────────────────┬─────────────────────────────────────┘
                                │
                    Agent Runtime API (SDK)
                                │
╔═══════════════════════════════╧═════════════════════════════════════╗
║                        AGENT KERNEL                                  ║
║                                                                      ║
║  ┌─────────────┐  ┌──────────────┐  ┌──────────────┐               ║
║  │   Agent      │  │  Workflow    │  │   Memory     │               ║
║  │  Scheduler   │  │   Engine     │  │   Engine     │               ║
║  │             │  │              │  │              │               ║
║  │ Priority    │  │ DAG Exec     │  │ Working      │               ║
║  │ Aging       │  │ FSM          │  │ Episodic     │               ║
║  │ Deadline    │  │ Retry        │  │ Semantic     │               ║
║  │ Cost-aware  │  │ Checkpoint   │  │ Vector       │               ║
║  │ Fair        │  │ Recovery     │  │ Archive      │               ║
║  └──────┬──────┘  └──────┬───────┘  └──────┬───────┘               ║
║         │                │                  │                        ║
║  ┌──────┴──────┐  ┌──────┴───────┐  ┌──────┴───────┐               ║
║  │    Tool     │  │   Policy     │  │  Identity    │               ║
║  │   Runtime   │  │   Engine     │  │   System     │               ║
║  │             │  │              │  │              │               ║
║  │ Registry    │  │ Rules        │  │ Crypto ID    │               ║
║  │ Discovery   │  │ Risk         │  │ Trust        │               ║
║  │ Sandbox     │  │ Approval     │  │ Delegation   │               ║
║  │ WASM/HTTP   │  │ Quotas       │  │ Lineage      │               ║
║  └──────┬──────┘  └──────┬───────┘  └──────┬───────┘               ║
║         │                │                  │                        ║
║  ┌──────┴──────┐  ┌──────┴───────┐  ┌──────┴───────┐               ║
║  │     Comm    │  │   Security   │  │   Storage    │               ║
║  │   Fabric    │  │   Runtime    │  │   Engine     │               ║
║  │             │  │              │  │              │               ║
║  │ Mailbox     │  │ Sandbox      │  │ Checkpoint   │               ║
║  │ Routing     │  │ Capabilities │  │ Events       │               ║
║  │ MCP/A2A     │  │ Secrets      │  │ Snapshots    │               ║
║  │ Discovery   │  │ Threat Det.  │  │ Artifacts    │               ║
║  └──────┬──────┘  └──────┬───────┘  └──────┬───────┘               ║
║         │                │                  │                        ║
║  ┌──────┴────────────────┴──────────────────┴───────┐               ║
║  │                 Event Bus                          │               ║
║  │    Publish / Subscribe / Filter / Replay           │               ║
║  └──────────────────────┬───────────────────────────┘               ║
║                         │                                            ║
║  ┌──────────────────────┴───────────────────────────┐               ║
║  │              Telemetry Engine                      │               ║
║  │   Traces │ Metrics │ Decisions │ Cost │ Logs      │               ║
║  └──────────────────────────────────────────────────┘               ║
╚═══════════════════════════════╤═════════════════════════════════════╝
                                │
╔═══════════════════════════════╧═════════════════════════════════════╗
║                    ASYNC EXECUTION LAYER                              ║
║                                                                      ║
║    ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐          ║
║    │  Tokio   │  │  io_uring│  │  kqueue  │  │  epoll   │          ║
║    │  Runtime │  │  (Linux) │  │  (BSD)   │  │ (Linux)  │          ║
║    └──────────┘  └──────────┘  └──────────┘  └──────────┘          ║
╚═══════════════════════════════╤═════════════════════════════════════╝
                                │
                        Operating System
                    (Linux / macOS / Windows)
```

## Agent Execution Pipeline

```
                    ┌──────────────┐
                    │   Receive    │
                    │    Goal      │
                    └──────┬───────┘
                           │
                    ┌──────▼───────┐
                    │  Instantiate │
                    │    Agent     │
                    └──────┬───────┘
                           │
                    ┌──────▼───────┐
                    │  Load Memory │
                    └──────┬───────┘
                           │
                    ┌──────▼───────┐
                    │  Initialize  │
                    │   Context    │
                    └──────┬───────┘
                           │
              ┌────────────▼────────────┐
              │                         │
              │      ┌──────────┐       │
              ├─────▶│  Plan    │       │
              │      └────┬─────┘       │
              │           │             │
              │      ┌────▼─────┐       │
              │      │ Reason   │       │
              │      └────┬─────┘       │
              │           │             │
              │      ┌────▼─────┐       │
              │      │ Select   │       │
         No   │      │  Tool    │       │
         │    │      └────┬─────┘       │
         │    │           │             │
         │    │      ┌────▼─────┐       │
         │    │      │ Execute  │       │
         │    │      │  Tool    │       │
         │    │      └────┬─────┘       │
         │    │           │             │
         │    │      ┌────▼─────┐       │
         │    │      │ Observe  │       │
         │    │      └────┬─────┘       │
         │    │           │             │
         │    │      ┌────▼─────┐       │
         │    │      │ Update   │       │
         │    │      │ Memory   │       │
         │    │      └────┬─────┘       │
         │    │           │             │
         │    │      ┌────▼─────┐       │
         └─────┤      │ Reflect  │       │
               │      └────┬─────┘       │
               │           │             │
               │      ┌────▼─────┐       │
               │      │ Revise   │       │
               │      │  Plan?   │       │
               │      └────┬─────┘       │
               │           │             │
               └──── Yes──┘             │
                                        │
                    ┌───────────────────▼───┐
                    │    Checkpoint         │
                    └───────────┬───────────┘
                                │
                    ┌───────────▼───────────┐
                    │    Complete?          │
                    └───────────┬───────────┘
                           Yes  │  No
                        ┌───────┘  └──────┐
                        │                  │
                 ┌──────▼──────┐          │
                 │   Archive   │    (Loop back)
                 └─────────────┘
```

## Memory Hierarchy

```
    ┌───────────────────────────────────────┐
    │          Working Memory               │  ~1 μs    Volatile
    │  (Current reasoning context)          │
    ├───────────────────────────────────────┤
    │          Session Memory               │  ~100 μs  Session-scoped
    │  (Conversation state)                 │
    ├───────────────────────────────────────┤
    │         Episodic Memory               │  ~1 ms    Persistent
    │  (Experiences, events)                │
    ├───────────────────────────────────────┤
    │         Semantic Memory               │  ~10 ms   Persistent
    │  (Facts, knowledge)                   │
    ├───────────────────────────────────────┤
    │         Knowledge Store               │  ~100 ms  Persistent
    │  (Graph relationships)                │
    ├───────────────────────────────────────┤
    │            Archive                    │  ~1 s     Immutable
    │  (Historical records)                 │
    └───────────────────────────────────────┘
```

## Scheduling Hierarchy

```
    ┌─────────────────────────────────┐
    │       Global Scheduler          │  Cluster-level placement
    ├─────────────────────────────────┤
    │       Node Scheduler            │  Machine-level balancing
    ├─────────────────────────────────┤
    │      Agent Scheduler            │  ← PRIMARY (goal-aware)
    ├─────────────────────────────────┤
    │    Workflow Scheduler           │  DAG execution ordering
    ├─────────────────────────────────┤
    │     Tool Scheduler              │  Capability scheduling
    ├─────────────────────────────────┤
    │    Future Scheduler (Tokio)     │  I/O readiness
    └─────────────────────────────────┘
```

## Crate Dependency Graph

```
anar-runtime
├── anar-kernel
│   ├── anar-agent
│   │   ├── anar-event
│   │   └── anar-identity
│   ├── anar-scheduler
│   │   ├── anar-event
│   │   └── anar-agent
│   ├── anar-memory
│   │   └── anar-event
│   └── anar-event
├── anar-agent
├── anar-event
├── anar-identity
├── anar-scheduler
└── anar-memory

anar-tool          → anar-event
anar-policy        → anar-event
anar-workflow      → anar-event
anar-communication → anar-event
anar-security      → anar-event
anar-storage       → anar-event
anar-telemetry     → anar-event
```
