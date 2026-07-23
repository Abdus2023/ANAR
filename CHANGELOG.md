# Changelog

All notable changes to ANAR (Agentic-Native Async Runtime) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0-alpha] - 2026-07-22

### Added

#### Core Architecture
- **Microkernel Architecture**: Minimal, deterministic kernel coordinating all subsystems
- **Agent Trait**: Core abstraction with persistent identity, goals, plans, memory, and tools
- **Hierarchical Scheduling**: Agent-level scheduler (not futures) based on goals, priority, resources, and policies
- **Multi-Layer Memory System**:
  - Working Memory: Fast, volatile, agent-local storage with FIFO eviction
  - Episodic Memory: Event-based experiences with importance tracking
  - Semantic Memory: Facts, concepts, and relationships with automatic consolidation
  - Session Memory: Conversation-scoped temporary memory
- **Event Bus**: Publish-subscribe system for agent communication and observability
- **Policy Engine**: Rule-based governance with compound conditions and decision caching
- **Identity System**: Persistent agent identity with capabilities and trust scores

#### Scheduling Policies
- Default Policy: Score-based scheduling
- Priority Policy: Priority levels (Critical, High, Normal, Low)
- Fair Policy: Aging prevents starvation
- Cost-Aware Policy: Budget optimization
- Token-Aware Policy: LLM token management
- Deadline Policy: EDF (Earliest Deadline First)
- Composite Policy: Combine multiple policies

#### Concurrency
- **Concurrent Agent Execution**: Agents dispatched via `tokio::spawn` with semaphore-bounded concurrency
- **Scheduler Integration**: Agents submitted → dispatched → re-queued when not completed
- **Lifecycle Events**: Started, Completed events published per agent step

#### Examples
- `basic_agent`: Simple agent with full lifecycle
- `multi_agent`: Multiple agents running concurrently
- `advanced_agent`: Multi-phase research agent with memory and events

#### Testing
- Event bus tests: Pub/sub functionality, multiple subscribers
- Scheduler tests: Submit, schedule, priority ordering, cancel, resource budgets
- Memory tests: All 4 memory layers, eviction, importance, facts, sessions
- Policy tests: Default allow, deny rules, compound conditions, rule priority
- Integration tests: Runtime creation, agent spawning, multiple agents, goals, concurrent execution

#### Documentation
- Architecture diagram and system overview
- Agent execution pipeline
- Memory hierarchy explanation
- Scheduling hierarchy
- Crate dependency graph
- Research document with design rationale
- Continuation summary with implementation details

### Fixed

#### B1: MemoryError Name Collision
Three memory sub-modules (`working.rs`, `episodic.rs`, `semantic.rs`) each defined their own `MemoryError` enum, causing compilation failures when glob-exported. Unified exports with canonical `MemoryError` from `memory.rs` and renamed sub-module errors to qualified names.

#### B2: Missing Memory Types
`memory.rs` existed but was never declared as a module, making `Memory`, `MemoryEntry`, `MemoryType` invisible. Added `mod memory;` declaration and proper re-exports.

#### B6: Wrong AgentId Import Path
`semantic.rs` and `session.rs` imported `AgentId` from `anar_agent`, which doesn't re-export it. Changed to `use anar_event::AgentId;`.

#### Scheduler & Concurrency Issues
- Fixed kernel imports and `EpisodicMemory::new()` constructor call
- Made `AgentRegistry` clonable for use in spawned tasks
- Wired scheduler to dispatch agents concurrently via tokio tasks
- Added proper lifecycle event publishing

#### Other Fixes
- Fixed `SessionMemory.sessions` visibility (`pub(crate)`)
- Removed unused `anar-agent` dependency from memory crate
- Cleaned up unused imports in kernel

### Technical Details

#### Files Modified (7 files, 279 insertions, 45 deletions)
- `crates/memory/src/lib.rs` — Unified memory exports, fixed name collisions
- `crates/memory/src/semantic.rs` — Fixed `AgentId` import
- `crates/memory/src/session.rs` — Fixed `AgentId` import, made `sessions` field `pub(crate)`
- `crates/memory/Cargo.toml` — Removed unused `anar-agent` dependency
- `crates/kernel/src/kernel.rs` — Added concurrency, fixed imports, wired scheduler
- `crates/agent/src/registry.rs` — Made `AgentRegistry` clonable
- `tests/integration_tests.rs` — Added concurrency and scheduler integration tests

#### Concurrency Model
```
Kernel Event Loop
    ↓
Schedule Next Agent
    ↓
Acquire Semaphore Permit (bounded concurrency)
    ↓
tokio::spawn(async {
    Execute Agent Step
    Release Permit
})
    ↓
Loop (dispatch next agent immediately)
```

### Known Limitations

This is an alpha release with the following known limitations:

1. **No persistence** — Memory is in-memory only (no disk/database)
2. **No tool execution** — Tool runtime is stubbed
3. **No workflow execution** — Workflow engine is data structures only
4. **No security enforcement** — Capability system is defined but not enforced
5. **No communication fabric** — Agent-to-agent messaging is stubbed
6. **No telemetry collection** — Observability types defined but not wired

These are acceptable for v0.1.0-alpha and will be addressed in future releases.

### Architecture Compliance

✅ **Microkernel Architecture** — Kernel is minimal, deterministic  
✅ **Hierarchical Scheduling** — Agent → Workflow → Tool → Future  
✅ **Multi-Layer Memory** — Working, Episodic, Semantic, Session  
✅ **Capability-Based Security** — Explicit permissions (not enforced yet)  
✅ **Event-Sourced Persistence** — State = Replay(Events) (persistence pending)  
✅ **Policy-First Design** — Every action goes through governance

### Statistics

- **Total Lines**: ~8,100 (Rust: ~6,400, Documentation: ~1,700)
- **Total Files**: 62
- **Rust Source Files**: 33
- **Test Files**: 5
- **Example Files**: 3
- **Test Cases**: 30+
- **Crates**: 15

### Next Steps

1. **Persistence Layer**: Implement event sourcing and checkpointing
2. **Tool Runtime**: Add WASM sandbox and HTTP tool execution
3. **Workflow Engine**: Implement DAG execution with retries and compensation
4. **Security Enforcement**: Wire capability system to all operations
5. **Communication Fabric**: Implement agent-to-agent messaging
6. **Telemetry**: Add tracing, metrics, and cost accounting
7. **Performance**: Benchmark and optimize concurrent execution
8. **Formal Verification**: TLA+ specification and model checking

---

## [Unreleased]

### Planned for 0.2.0
- Persistence layer with event sourcing
- Tool runtime with WASM sandbox
- Workflow engine implementation
- Security enforcement
- Communication fabric
- Telemetry integration

### Planned for 1.0.0
- Production-ready stability
- Distributed scheduler
- Agent migration support
- Comprehensive documentation
- Performance benchmarks
- Formal verification
