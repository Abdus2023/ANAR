use anar_kernel::{AgentKernel, KernelConfig, KernelError};

/// Runtime builder
///
/// Follows the builder pattern similar to Tokio's runtime builder.
///
/// # Note on Workers
///
/// The `workers` setting is informational — ANAR runs inside an existing
/// Tokio runtime (typically created by `#[tokio::main]`). To control
/// Tokio's worker threads, use:
///
/// ```rust,ignore
/// #[tokio::main(worker_threads = 8)]
/// async fn main() { ... }
/// ```
///
/// The `max_agents` setting controls the maximum number of agents
/// that can execute concurrently (bounded by a semaphore).
pub struct RuntimeBuilder {
    config: KernelConfig,
}

impl RuntimeBuilder {
    /// Create a new builder with default configuration
    pub fn new() -> Self {
        Self {
            config: KernelConfig::default(),
        }
    }
    
    /// Set the number of worker threads (informational — see note above)
    pub fn workers(mut self, workers: usize) -> Self {
        self.config.workers = workers;
        self
    }
    
    /// Set the maximum concurrent agents
    ///
    /// This controls the semaphore bound — at most this many agents
    /// will execute their step concurrently.
    pub fn max_agents(mut self, max: usize) -> Self {
        self.config.max_concurrent_agents = max;
        self
    }
    
    /// Set the event bus capacity
    pub fn event_bus_capacity(mut self, capacity: usize) -> Self {
        self.config.event_bus_capacity = capacity;
        self
    }
    
    /// Build the runtime
    pub async fn build(self) -> Result<super::AgentRuntime, KernelError> {
        let kernel = AgentKernel::new(self.config);
        Ok(super::AgentRuntime::from_kernel(kernel))
    }
}

impl Default for RuntimeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
