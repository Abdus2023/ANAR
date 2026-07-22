//! Agent Trait and Lifecycle Management
//!
//! Defines the core Agent abstraction and lifecycle state machine.

mod agent;
mod context;
mod lifecycle;
mod registry;

pub use agent::*;
pub use context::*;
pub use lifecycle::*;
pub use registry::*;
