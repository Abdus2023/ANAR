//! Agent Runtime Kernel
//!
//! Coordinates all subsystems: scheduler, memory, tools, policies, events.
//! Inspired by OS microkernel architecture.

mod kernel;
mod lifecycle;

pub use kernel::*;
pub use lifecycle::*;
