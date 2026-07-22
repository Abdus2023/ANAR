# Architecture Diagrams

**Repository:** `Abdus2023/ANAR`
**Date:** 2026-07-22
**Purpose:** Visual reference for runtime behavior, agent execution, memory flow, event propagation, and scheduler workflow.

---

## 1. Runtime Lifecycle

```
  ┌──────────┐
  │  Boot    │
  └────┬─────┘
       │
       ▼
  ┌──────────────┐
  │ RuntimeBuilder│   workers(4).max_agents(100).build()
  │  .build()     │
  └──────┬───────┘
         │
         ▼
  ┌──────────────┐
  │ AgentKernel  │   Allocates: scheduler, event bus, memory, registry
  │  ::new()     │
  └──────┬───────┘
         │
         ▼
  ┌──────────────┐
  │ Agents       │   runtime.spawn(agent, goal)  ← multiple calls
  │  Spawned     │     └─ identity created
  └──────┬───────┘     └─ AgentCreated event
         │              └─ GoalAssigned event
         ▼              └─ submitted to scheduler
  ┌──────────────┐
  │ Runtime      │   runtime.start()
  │  Started     │     └─ RuntimeStarted event
  └──────┬───────┘     └─ tokio::spawn(kernel.run())
         │
         ▼
  ┌──────────────────────────────────────────┐
  │                                          │
  │         MAIN SCHEDULING LOOP             │
  │                                          │
  │   ┌─────────────────────────────────┐    │
  │   │  schedule_next() → agent        │    │
  │   └───────────────┬─────────────────┘    │
  │                   │                      │
  │   ┌───────────────▼─────────────────┐    │
  │   │  execute_agent(agent)           │    │
  │   │    observe → plan → execute     │    │
  │   │    → reflect → checkpoint       │    │
  │   └───────────────┬─────────────────┘    │
  │                   │                      │
  │          ┌────────▼────────┐             │
  │          │  Completed?      │             │
  │          └────┬────────┬───┘             │
  │          Yes  │        │  No              │
  │          ┌────▼──┐  ┌──▼──────┐          │
  │          │ Done  │  │ Requeue │          │
  │          └───────┘  └─────────┘          │
  │                                          │
  └──────────────────┬───────────────────────┘
                     │ shutdown signal
                     ▼
  ┌──────────────┐
  │  Shutdown    │   RuntimeStopping event
  │              │   Wait for agents to complete
  └──────┬───────┘
         ▼
  ┌──────────────┐
  │  Stopped     │
  └──────────────┘
```

---

## 2. Agent Execution Flow (Cognitive Loop)

```
                    ┌─────────────────┐
                    │  AgentContext   │
                    │  ┌────────────┐ │
                    │  │ Identity   │ │  Who am I?
                    │  │ Event Tx   │ │  Publish events
                    │  │ Memory Hndl│ │  Access memory
                    │  │ Tool Hndl  │ │  Invoke tools
                    │  │ Policy Ctx │ │  Governance
                    │  └────────────┘ │
                    └────────┬────────┘
                             │
        ┌────────────────────┼────────────────────┐
        │                    │                    │
        ▼                    ▼                    ▼

  ┌───────────┐      ┌───────────┐       ┌───────────┐
  │           │      │           │       │           │
  │ OBSERVE   │ ───► │   PLAN    │ ───►  │  EXECUTE  │
  │           │      │           │       │           │
  │ Perceive  │      │ Generate  │       │ Carry out │
  │ environ-  │      │ steps to  │       │ the plan  │
  │ ment      │      │ goal      │       │           │
  │           │      │           │       │           │
  └───────────┘      └───────────┘       └─────┬─────┘
       ▲                                        │
       │                                        ▼
       │                                 ┌───────────┐
       │                                 │           │
       │                                 │ REFLECT   │
       │                                 │           │
       │                                 │ Evaluate  │
       │                                 │ result,   │
       │                                 │ adjust    │
       │                                 │ strategy  │
       │                                 │           │
       │                                 └─────┬─────┘
       │                                       │
       │                              ┌────────▼────────┐
       │                              │  Goal Met?       │
       │                              └────┬─────────┬───┘
       │                              Yes  │         │  No
       │                         ┌─────────▼──┐   ┌──▼──────────┐
       │                         │ CHECKPOINT │   │ UPDATE STATE │
       │                         │            │   │ (Running/    │
       │                         │ Save state │   │  Planning)   │
       │                         └──────┬─────┘   └──────┬───────┘
       │                                │                │
       │                                ▼                │
       │                         ┌───────────┐           │
       │                         │ COMPLETED │           │
       └─────────────────────────│           │◄──────────┘
          (loop: observe again)  │ Terminal  │
                                 └───────────┘
```

---

## 3. Memory Interactions

```
┌─────────────────────────────────────────────────────────────────┐
│                       AGENT RUNTIME                              │
│                                                                  │
│  ┌──────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐  │
│  │ Agent A  │    │ Agent B  │    │ Agent C  │    │ Agent D  │  │
│  │          │    │          │    │          │    │          │  │
│  │ Working  │    │ Working  │    │ Working  │    │ Working  │  │
│  │ Memory   │    │ Memory   │    │ Memory   │    │ Memory   │  │
│  │ (private)│    │ (private)│    │ (private)│    │ (private)│  │
│  └────┬─────┘    └────┬─────┘    └────┬─────┘    └────┬─────┘  │
│       │               │               │               │         │
│       └───────────────┼───────┬───────┼───────────────┘         │
│                       │       │       │                          │
│              ┌────────▼───────▼───────▼────────┐                 │
│              │        SESSION MEMORY            │                 │
│              │  Per-agent conversation history  │                 │
│              │  Messages: User|Asst|System|Tool │                 │
│              └────────────────┬────────────────┘                 │
│                               │                                  │
│              ┌────────────────▼────────────────┐                 │
│              │        EPISODIC MEMORY           │                 │
│              │  Event-based experience storage  │                 │
│              │  Importance-weighted retention   │                 │
│              │  Query: by type, importance,     │                 │
│              │         search description       │                 │
│              └────────────────┬────────────────┘                 │
│                               │                                  │
│              ┌────────────────▼────────────────┐                 │
│              │        SEMANTIC MEMORY           │                 │
│              │  Facts: Subject-Predicate-Object │                 │
│              │  Concepts: clusters of facts     │                 │
│              │  Relationships: concept graph    │                 │
│              │  Consolidation: facts→concepts   │                 │
│              └─────────────────────────────────┘                 │
│                                                                  │
│  ┌─────────────────────────────────────────────────────────────┐ │
│  │                   MEMORY SYSTEM STATS                        │ │
│  │  working_items | episodic_events | semantic_facts           │ │
│  │  semantic_concepts | semantic_relationships | session_count  │ │
│  └─────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘

Key:
  Agent-local (isolated)
  Shared (per-agent keyed)
  Cross-agent (global)
```

---

## 4. Event Propagation

```
┌──────────────────────────────────────────────────────────────────┐
│                         EVENT BUS                                 │
│                    broadcast::channel                             │
│                                                                   │
│  PUBLISHERS                           SUBSCRIBERS                 │
│  ──────────                           ───────────                 │
│                                                                   │
│  ┌──────────────┐                  ┌──────────────────┐          │
│  │ AgentKernel  │──AgentCreated──►│                  │          │
│  │              │──GoalAssigned──►│  Subscriber A    │          │
│  │              │──RuntimeStarted►│  (no filter)     │          │
│  └──────────────┘                  │  Gets everything │          │
│                                    └──────────────────┘          │
│  ┌──────────────┐                                                 │
│  │ Agent A      │──ToolInvoked──► ┌──────────────────┐          │
│  │ (via context)│──AgentStarted─► │  Subscriber B    │          │
│  └──────────────┘                 │  filter:          │          │
│                                   │  agent_id=A       │          │
│  ┌──────────────┐                 │  event_types=[]   │          │
│  │ Agent B      │──ToolInvoked──► │  Gets only A's    │          │
│  │ (via context)│                 │  events           │          │
│  └──────────────┘                 └──────────────────┘          │
│                                                                   │
│  ┌──────────────┐                 ┌──────────────────┐          │
│  │ PolicyEngine │──Decision─────► │  Subscriber C    │          │
│  │ (planned)    │                 │  filter:          │          │
│  └──────────────┘                 │  event_types=     │          │
│                                   │  [PolicyDecision] │          │
│                                   │  Gets only policy │          │
│                                   │  decisions        │          │
│                                   └──────────────────┘          │
│                                                                   │
│  Event Types (21):                                                │
│  ┌─────────────┬─────────────┬─────────────┬──────────────┐     │
│  │ Agent       │ Goal        │ Tool        │ Memory       │     │
│  ├─────────────┼─────────────┼─────────────┼──────────────┤     │
│  │ Created     │ Assigned    │ Invoked     │ Stored       │     │
│  │ Started     │ Completed   │ Completed   │ Retrieved    │     │
│  │ Paused      │             │ Failed      │              │     │
│  │ Resumed     │             │             │              │     │
│  │ Completed   │             │             │              │     │
│  │ Failed      │             │             │              │     │
│  ├─────────────┼─────────────┼─────────────┼──────────────┤     │
│  │ Workflow    │ Policy      │ System      │ Custom       │     │
│  ├─────────────┼─────────────┼─────────────┼──────────────┤     │
│  │ Started     │ Decision    │ Started     │ Custom       │     │
│  │ Completed   │ Violation   │ Stopping    │              │     │
│  │ Failed      │             │             │              │     │
│  └─────────────┴─────────────┴─────────────┴──────────────┘     │
└──────────────────────────────────────────────────────────────────┘

Publishing pattern:
  1. Publisher creates RuntimeEvent
  2. Wraps in Event { id, event, source }
  3. Calls event_bus.publish(event)
  4. broadcast::channel fans out to all active receivers
  5. Each subscriber's EventReceiver applies its filter
  6. Matching events delivered; non-matching skipped
```

---

## 5. Scheduler Workflow

```
┌─────────────────────────────────────────────────────────────────┐
│                      AGENT SCHEDULER                              │
│                                                                   │
│  SUBMIT                                                           │
│  ──────                                                           │
│  Agent submitted ──► compute_score() ──► push to PriorityQueue    │
│  with priority                                 (AgentId, i32)     │
│                                                                   │
│  ┌─────────────────────────────────────────────────────────────┐ │
│  │  SchedulingPolicy (pluggable — 7 impls)                      │ │
│  │  ┌──────────────┬──────────────┬──────────────┐             │ │
│  │  │should_sched? │compute_prio? │check_budget? │             │ │
│  │  └──────────────┴──────────────┴──────────────┘             │ │
│  │                                                              │ │
│  │  Default    Priority   Fair           CostAware             │ │
│  │  TokenAware  Deadline  Composite                             │ │
│  └─────────────────────────────────────────────────────────────┘ │
│                                                                   │
│  SCHEDULE                                                         │
│  ────────                                                         │
│  PriorityQueue.pop() → highest priority → AgentId                 │
│                                                  │                │
│  ┌───────────────────────────────────────────────▼──────────────┐│
│  │  HashMap<AgentId, ScheduledAgent>.get(agent_id)              ││
│  │  Returns ScheduledAgent { score, wait_time, deadline, ... }  ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                   │
│  YIELD                                                            │
│  ─────                                                            │
│  Agent not completed → recompute_score() → push back to queue     │
│  (Note: currently discards state — see B4)                        │
│                                                                   │
│  SCHEDULING SCORE FORMULA                                         │
│  ──────────────────────────                                       │
│  Score = priority_score + aging_score + deadline_score            │
│                                                                   │
│  priority_score = Critical:1000, High:500, Normal:100, Low:10    │
│  aging_score    = wait_time_secs × 10                            │
│  deadline_score = (1.0 / remaining_secs) × 100  (if overdue:     │
│                   10000)                                          │
│                                                                   │
│  Full spec formula (partial impl):                                │
│  Score(A) = W_p·Priority + W_u·Urgency + W_d·DeadlinePressure   │
│           - W_c·Cost - W_r·Risk + W_a·Aging                      │
└─────────────────────────────────────────────────────────────────┘

Agent lifecycle in scheduler:

  submit ──► [QUEUE] ──► schedule_next ──► [EXECUTING]
                                              │
                          ┌───────────────────┘
                          │
                   ┌──────▼───────┐
                   │  Completed?   │
                   └──┬────────┬──┘
                 Yes  │        │  No
              ┌───────▼──┐  ┌──▼──────────┐
              │  DONE    │  │ yield_agent  │
              │ (removed)│  │ (requeued)   │
              └──────────┘  └──────────────┘
```

---

## 6. Policy Enforcement (Planned Integration)

```
                    ┌─────────────────────┐
                    │   Agent requests    │
                    │   action/tool call  │
                    └──────────┬──────────┘
                               │
                               ▼
                    ┌─────────────────────┐
                    │   Policy Engine     │
                    │                     │
                    │  ┌───────────────┐  │
                    │  │ Check Cache   │  │
                    │  └───────┬───────┘  │
                    │          │          │
                    │    ┌─────▼──────┐   │
                    │    │ Cache hit? │   │
                    │    └──┬──────┬──┘   │
                    │  Yes  │      │ No   │
                    │  ┌────▼──┐ ┌─▼────┐ │
                    │  │Return │ │Eval  │ │
                    │  │cached │ │Rules │ │
                    │  └───────┘ └──┬───┘ │
                    │               │     │
                    │     ┌─────────▼──┐  │
                    │     │  Rules in  │  │
                    │     │  priority  │  │
                    │     │  order     │  │
                    │     └─────┬──────┘  │
                    │           │         │
                    │  ┌────────▼──────┐  │
                    │  │ First match  │  │
                    │  │ wins         │  │
                    │  └──────┬───────┘  │
                    │         │          │
                    └─────────┼──────────┘
                              │
                    ┌─────────▼──────────┐
                    │  PolicyDecision    │
                    │                    │
                    │  Allow             │──► Execute
                    │  Deny              │──► Block
                    │  RequireApproval   │──► Wait for human
                    │  Modify            │──► Transform & execute
                    │  Log               │──► Log & allow
                    └────────────────────┘

Rule evaluation:
  1. Sort rules by priority (descending)
  2. For each rule, evaluate condition against request
     - Always → true
     - ActionEquals("delete") → request.action == "delete"
     - RiskAtLeast(High) → request.risk >= High
     - All([c1, c2]) → c1 && c2
     - Any([c1, c2]) → c1 || c2
     - Not(c1) → !c1
  3. First matching rule's effect is the decision
  4. Cache decision with TTL for future identical requests
```

---

## 7. Complete Runtime Stack

```
┌──────────────────────────────────────────────────────────────────┐
│                     USER APPLICATION                               │
│                                                                   │
│  struct MyAgent { ... }                                           │
│  impl Agent for MyAgent { ... }                                   │
│                                                                   │
│  let mut runtime = AgentRuntime::builder()                         │
│      .workers(4)                                                  │
│      .max_agents(100)                                             │
│      .build().await;                                              │
│                                                                   │
│  runtime.spawn(MyAgent::new("agent-1"), Some(goal)).await;        │
│  runtime.start();                                                 │
└──────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────┐
│                    ANAR RUNTIME API                                │
│                                                                   │
│  AgentRuntime  RuntimeBuilder  spawn()  start()  shutdown()      │
│  Re-exports: Agent, AgentId, Goal, Priority, EventBus, Identity  │
└──────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────┐
│                     AGENT KERNEL                                   │
│                                                                   │
│  ┌──────────┐  ┌───────────┐  ┌──────────┐  ┌──────────────┐   │
│  │ Scheduler│  │  Memory   │  │  Event   │  │   Policy     │   │
│  │          │  │  Engine   │  │   Bus    │  │   Engine     │   │
│  │ 7 policy │  │ 4 layers  │  │ 21 event │  │ Rule engine  │   │
│  │ impls    │  │           │  │ types    │  │ Caching      │   │
│  └──────────┘  └───────────┘  └──────────┘  └──────────────┘   │
│                                                                   │
│  ┌──────────┐  ┌───────────┐  ┌──────────┐  ┌──────────────┐   │
│  │ Identity │  │   Tool    │  │Workflow  │  │    Comm      │   │
│  │ System   │  │  Runtime  │  │ Engine   │  │   Fabric     │   │
│  └──────────┘  └───────────┘  └──────────┘  └──────────────┘   │
│                                                                   │
│  ┌──────────┐  ┌───────────┐  ┌──────────┐  ┌──────────────┐   │
│  │ Security │  │  Storage  │  │Telemetry │  │   Agent      │   │
│  │ Runtime  │  │  Engine   │  │ Engine   │  │  Registry    │   │
│  └──────────┘  └───────────┘  └──────────┘  └──────────────┘   │
└──────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────┐
│                     TOKIO ASYNC RUNTIME                            │
│                                                                   │
│  Task spawning  I/O drivers  Timers  Synchronization primitives  │
│  Work-stealing scheduler  epoll / kqueue / io_uring              │
└──────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────┐
│                     OPERATING SYSTEM                               │
│  Linux / macOS / Windows                                          │
└──────────────────────────────────────────────────────────────────┘
```

---

*Generated 2026-07-22 from source inspection.*
