use anar_kernel::{AgentKernel, KernelConfig, KernelError};

/// Runtime builder
///
/// Follows the builder pattern similar to Tokio's runtime builder.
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
    
    /// Set the number of worker threads
    pub fn workers(mut self, workers: usize) -> Self {
        self.config.workers = workers;
        self
    }
    
    /// Set the maximum concurrent agents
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
