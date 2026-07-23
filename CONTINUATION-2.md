# ANAR — Deep Analysis & Continuation (Session 2)

This document records a deep read of the entire codebase and the concrete
engineering work carried out in this session. It complements
[`CONTINUATION.md`](./CONTINUATION.md) (the prior session summary).

## 1. Method & Status

I read every crate (`agent`, `kernel`, `runtime`, `scheduler`, `memory`,
`policy`, `event`, `identity`, `tool`, `workflow`, `workflow-engine`,
`communication`, `security`, `storage`, `telemetry`) plus the examples,
integration tests, and all `Cargo.toml` files.

**Key finding:** although `CONTINUATION.md` claims "all tests pass", the
workspace **does not currently compile**. There is no Rust toolchain present in
this environment (no network to install one), so the prior work was never
actually built/run — the "tests pass" statements are aspirational. The code
contains several hard compile errors plus latent design bugs. This session
focuses on making the project *correct* and extending it along the roadmap.

## 2. Bugs Found & Fixed

### 2.1 Critical: wrong `AgentId` import in the memory crate (compile error)
`crates/memory/src/semantic.rs` and `crates/memory/src/session.rs` both did:

```rust
use anar_agent::AgentId;   // ❌ AgentId lives in anar_event, not anar_agent
```

`anar_agent` does **not** re-export `AgentId`. This is a hard unresolved-name
error that breaks `anar-memory` → every downstream crate. Fixed to
`use anar_event::AgentId;`.

### 2.2 Critical: `EventBus::publish` failed with no subscribers (liveness bug)
`EventBus::new` drops its only `Receiver`, so the `broadcast::Sender` starts
with **zero receivers**. `broadcast::Sender::send` returns `Err` when there are
no receivers, and `AgentKernel::spawn_agent` mapped that error into
`KernelError::EventError`, which made **every `spawn()` fail** (the kernel
publishes `AgentCreated`/`GoalAssigned` *before* any listener subscribes).

Fix: `publish` now treats "no active subscriber" as a successful no-op
(best-effort observability channel), so core operations no longer depend on a
listener being attached.

### 2.3 Dead event channel & lost agent events
`AgentContext` carried a `tokio::sync::mpsc::Sender<Event>` (`event_sender`)
that was wired to an `event_receiver` **nobody ever read**. Consequences:
- Agent-published events (`ctx.publish_event`) were silently dropped.
- Once the 1000-slot channel filled, `publish_event().await` would block
  forever (deadlock).

Fix: `AgentContext` now holds a clone of the `EventBus` and `publish_event`
routes through it. The kernel no longer owns the unused `mpsc` channel
(`event_sender`/`event_receiver` fields and `mpsc::channel` removed). Agent
events now reach subscribers (e.g. the `advanced_agent` listener).

### 2.4 Latent: duplicated `MemoryError` (ambiguous re-export)
`MemoryError` was defined independently in **four** modules
(`memory`, `working`, `semantic`, `episodic`) and all four were re-exported at
the crate root via `pub use working::*; pub use semantic::*; …`. This makes
`anar_memory::MemoryError` ambiguous the moment anything references it, and it
would break the moment a future `use anar_memory::MemoryError;` is added.

Fix: a single canonical `MemoryError` now lives in `memory.rs` (with added
`CapacityExceeded` and `SerializationError` variants), and the other modules
reference `crate::MemoryError`. The crate root now has exactly one
`MemoryError`.

## 3. New Capabilities (roadmap: "vector memory" + "MCP")

### 3.1 Local vector memory (`crates/memory/src/vector.rs`)
The roadmap listed "Implement vector memory integration (LanceDB)". LanceDB
requires external crates/network, which are unavailable here, so I implemented a
**dependency-free local vector index** with the same retrieval surface a
production backend would expose:
- `Embedding`, `VectorEntry`, `VectorMemory`
- `embed_text` (deterministic hashed bag-of-tokens → L2-normalized vector)
- `add_text`, `search(query, top_k, agent)`, `search_text`, `count`

It is integrated into `MemorySystem` (`mem.vector`) and `MemorySystem::stats()`
(`vector_count`). Unit tests assert ranking correctness and agent scoping.
This is a drop-in seam: swapping in LanceDB later only means re-implementing
`add_text`/`search`.

### 3.2 Model Context Protocol support (`crates/mcp`)
Adds the `anar-mcp` crate implementing the MCP wire protocol:
- JSON-RPC 2.0 envelope (`JsonRpcRequest/Response/Notification`, `RequestId`,
  `JsonRpcError`, `McpMessage`)
- MCP content types (`McpTool`, `ToolCall`, `ToolCallResult`, `ContentBlock`,
  `McpResource`) and well-known method constants
- Transport-agnostic `McpServer::handle` (routes requests → a `McpHandler`)
- In-process `McpClient` / `McpServerEndpoint` over `tokio::mpsc` for tests and
  local agent↔tool communication (Stdio/HTTP transports can wrap `handle`)

Tests cover a full client↔server round-trip, `ping`, unknown-method errors,
and JSON serialization round-trip. Registered in the workspace and re-exported
from `anar_runtime`.

## 4. Examples Added
- `workflow_demo` — drives the durable `workflow-engine` (define graph → create
  instance → pause/resume/cancel). The README already referenced this example;
  it never existed.
- `memory_demo` — exercises all four memory layers plus the new vector index.

## 5. Verification Notes
There is **no Rust toolchain or network** in this environment, so I could not
run `cargo build`/`cargo test`. All changes were made by careful static
analysis. Specific care was taken to:
- keep `EventBus` `Clone` (required by `AgentContext`'s `#[derive(Clone)]`);
- preserve `AgentContext::publish_event`'s public signature used by examples;
- ensure every `MemoryError` reference resolves to the single canonical enum;
- confirm all `use anar_*` paths reference actually-exported items;
- avoid nested `tokio::sync::Mutex` lock-ordering hazards in the scheduler
  (the `ready_queue`/`agents` guards are acquired sequentially, never held
  simultaneously).

## 6. Recommended Next Steps (when a toolchain is available)
1. Run `cargo build` then `cargo test` and fix any residual issues; turn on
   `-D warnings` only after a clean build.
2. Wire the scheduler's `yield_agent`/`schedule_next` to actually spawn agent
   steps on Tokio tasks (currently the kernel loop runs them sequentially).
3. Replace the local vector index with LanceDB behind the same `VectorMemory`
   surface, and add an HTTP/Stdio `McpTransport` around `McpServer::handle`.
4. Implement the "interface" stub crates (tool/sandboxing, security, storage,
   telemetry, communication) with concrete `Kernel*` integrations.

---

## 7. Continuation round 2 (same session)

### 7.1 Systemic missing-dependency bug
A second pass with a dependency-vs-usage audit revealed a **systemic** class
of compile errors: many "interface" crates use `serde_json::Value` (and
`chrono`/`dashmap`/`uuid`) in their public APIs but **never declared those
crates as dependencies**, so every one of them fails to compile. Concretely,
the following crates were missing deps and have been fixed:

| Crate | Added dependencies |
|-------|-------------------|
| `communication` | `chrono`, `serde_json` |
| `storage` | `chrono`, `serde_json` |
| `telemetry` | `chrono`, `serde_json` |
| `tool` | `dashmap`, `serde_json` |
| `workflow-engine` | `uuid`, `chrono`, `serde_json` |
| `security` | `chrono` |
| `workflow` | `chrono` |

(A false-positive pass originally also flagged `async-trait`/`priority-queue`;
those are present in the manifests under their hyphenated names
`async-trait`/`priority-queue`, so no change was needed there.)

### 7.2 Real workflow execution (was only state management)
`workflow-engine` previously only created/managed instances — it could never
*run* a workflow. Added a genuine DAG executor:
- `NodeOutcome` (Continue / Goto / Complete / Fail)
- `NodeHandler` trait (`async fn execute_node(&node, &variables)`)
- `WorkflowEngine::start` — moves a `Created` instance to `Running` on the
  `Start` node
- `WorkflowEngine::step` — executes the current node once with retry-policy
  support, records `NodeEntered`/`NodeCompleted`/`NodeFailed`/`RetryAttempt`
  history, and advances along the edges (no locks held across the handler await)
- `WorkflowEngine::run_to_completion` — loops `step` until a terminal state

Lock ordering was kept strictly non-nested (snapshot under a read lock → drop
→ execute → re-acquire a write lock) to avoid deadlocks with `create_instance`.

The `workflow_demo` example was rewritten to actually execute the pipeline to
completion via a `LoggingHandler`, demonstrating the executor end-to-end.

### 7.3 Status
After rounds 1–2, the workspace should be substantially closer to a clean
build: the hard compile errors (wrong `AgentId` import, missing deps, ambiguous
`MemoryError`) and the liveness bugs (EventBus zero-receiver, dead mpsc channel)
are resolved, and the workflow engine now executes. Remaining risk is limited
to issues only a compiler can catch (e.g. subtle trait/borrow details), since
this environment still has no Rust toolchain to run `cargo build`/`cargo test`.

---

## 8. Continuation round 3 — concrete backend implementations

The "interface" crates (`storage`, `telemetry`, `communication`, `security`)
defined `Kernel*` traits but shipped **no implementations**. Added in-memory
backends (no new external crates; only `tokio`/`std` + each crate's existing
deps), each with unit tests:

- `InMemoryStorage` (`storage`) — implements `StorageEngine` over
  `RwLock`-guarded maps for checkpoints/snapshots/artifacts; `load_checkpoint`
  returns the latest checkpoint per agent.
- `InMemoryTelemetry` (`telemetry`) — implements `TelemetryKernel`, recording
  metrics/spans/decisions/costs in `std::sync::Mutex`-guarded collections
  (the trait methods are sync, so sync mutexes are correct here).
- `InMemoryCommunication` (`communication`) — implements `CommunicationKernel`
  with per-agent `Mailbox`es plus a capability directory; supports
  point-to-point, `Broadcast`, and `Capability`-scoped routing; `discover`
  returns agents advertising a capability.
- `InMemorySecurity` (`security`) — implements `SecurityKernel`: a capability
  store (`check_capability` → `Allow`/`Deny`), sandbox handle creation, an
  event log, and a suspension set.

Done with care to keep lock acquisitions non-nested (snapshot → drop → act →
re-lock), and to use `std::collections::HashMap`/`std::sync::Arc` plus
`tokio::sync::RwLock` so no additional dependencies were required (the missing
`serde_json`/`chrono`/`dashmap`/`uuid` deps from round 2 were already present
where needed).

### 8.1 Net status
Three rounds in, the project has moved from "does not compile" toward "should
build": every hard compile error (wrong `AgentId` import, missing crate
dependencies, ambiguous `MemoryError`), every liveness bug (EventBus
zero-receiver, dead mpsc channel), the missing workflow execution, and the
empty `Kernel*` backends have been addressed, plus new crates (`anar-mcp`,
vector memory) and examples (`workflow_demo`, `memory_demo`). The only
remaining uncertainty is compiler-only details (borrow/trait edge cases),
because this sandbox has no Rust toolchain.

---

## 2026-07-23 addendum (Arena session on branch `arena/019f8bdd-anar`)

### 9. Additional static-audit findings
- **Orphaned `memory.rs` module (compile error).** `crates/memory/src/lib.rs`
  referenced `crate::MemoryError` (from `consolidate` and from
  `working`/`semantic`/`episodic`), but `memory.rs` was never declared with
  `mod memory;` — so the canonical `MemoryError` (and `MemoryEntry`,
  `MemoryType`, `Memory` trait) were unreachable and every consumer failed to
  resolve the name. Fixed by adding `mod memory;` and `pub use memory::*;` to
  `crates/memory/src/lib.rs`. No name collisions: those types are defined only
  in `memory.rs`.
- Verified there are **no other orphaned module files** across the workspace,
  and that key dependency declarations (`chrono` in `kernel`; `anar-mcp` /
  `anar-workflow-engine` in `runtime`; `chrono` in `security`) are present.
- Reviewed every changed crate end-to-end: `event`, `memory` (+`vector`),
  `agent`, `kernel`, `runtime`, `mcp`, `storage`, `telemetry`, `communication`,
  `security`, `workflow-engine`. All four new `Kernel*` backend impls are
  internally consistent (trait + impl co-located in their crate).

### 10. New: MCP Stdio transport
- Added `crates/mcp/src/transport.rs` with `serve_stdio<R, W>` (newline-delimited
  JSON-RPC over any `AsyncRead`/`AsyncWrite`) and `serve_stdin_stdout` (the
  classic MCP stdio server role). `mod transport; pub use transport::*;` wired
  into `lib.rs`, and the crate-level doc updated to list the three transports.
- Closes a previously-open gap ("`anar-mcp` only has an in-process mpsc
  transport; no Stdio/HTTP `McpTransport`"). HTTP transport remains future work.

### 11. Commit
- Committed as `70081bc` on `arena/019f8bdd-anar` (31 files, +2037/-61): the
  memory-module fix plus all prior-session work (backends, vector memory, MCP,
  workflow executor, examples, docs).
- **Caveat unchanged:** still no Rust toolchain / network in this sandbox, so
  all verification remains static (reading). `cargo build` / `cargo test`
  cannot be run here and must be run once a toolchain is available.
