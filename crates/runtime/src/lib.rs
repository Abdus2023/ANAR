//! ANAR - Agentic-Native Async Runtime
//!
//! A runtime that schedules agents (not futures) based on goals,
//! memory, planning, tools, and policies.
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use anar_runtime::AgentRuntime;
//! use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult};
//! use anar_event::{AgentId, Goal, Priority};
//!
//! struct MyAgent {
//!     id: AgentId,
//!     goal: Option<Goal>,
//! }
//!
//! # async fn example() {
//! let runtime = AgentRuntime::builder()
//!     .workers(4)
//!     .build()
//!     .await
//!     .unwrap();
//! # }
//! ```

mod runtime;
mod builder;

pub use runtime::*;
pub use builder::*;

// Re-exports for convenience
pub use anar_agent::{Agent, AgentContext, Observation, Plan, ActionResult, AgentYield, AgentError};
pub use anar_event::{AgentId, Goal, Priority, RuntimeEvent, EventBus};
pub use anar_identity::Identity;
pub use anar_kernel::{AgentKernel, KernelConfig, KernelError};
pub use anar_memory::{Memory, MemoryEntry, MemoryType, WorkingMemory, EpisodicMemory};
pub use anar_mcp;
pub use anar_scheduler::{AgentScheduler, ScheduledAgent, ResourceBudget};
