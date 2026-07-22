use std::sync::Arc;
use tokio::task::JoinHandle;
use tracing::{info, error};

use anar_kernel::{AgentKernel, KernelConfig, KernelError};
use anar_agent::{Agent, AgentError};
use anar_event::{AgentId, Goal};

/// The Agent Runtime
///
/// Main entry point for the agentic-native async runtime.
/// Wraps the kernel and provides a high-level API.
pub struct AgentRuntime {
    kernel: Arc<AgentKernel>,
    runtime_handle: Option<JoinHandle<Result<(), KernelError>>>,
}

impl AgentRuntime {
    /// Create a runtime builder
    pub fn builder() -> super::RuntimeBuilder {
        super::RuntimeBuilder::new()
    }
    
    /// Create from a kernel
    pub(crate) fn from_kernel(kernel: AgentKernel) -> Self {
        Self {
            kernel: Arc::new(kernel),
            runtime_handle: None,
        }
    }
    
    /// Spawn an agent with an optional goal
    pub async fn spawn(
        &self,
        agent: impl Agent + 'static,
        goal: Option<Goal>,
    ) -> Result<AgentId, KernelError> {
        self.kernel.spawn_agent(Box::new(agent), goal).await
    }
    
    /// Spawn an agent without a goal
    pub async fn spawn_agent(
        &self,
        agent: impl Agent + 'static,
    ) -> Result<AgentId, KernelError> {
        self.kernel.spawn_agent(Box::new(agent), None).await
    }
    
    /// Start the runtime event loop
    pub fn start(&mut self) -> Result<(), KernelError> {
        let kernel = self.kernel.clone();
        
        let handle = tokio::spawn(async move {
            kernel.run().await
        });
        
        self.runtime_handle = Some(handle);
        
        info!("Agent Runtime started");
        Ok(())
    }
    
    /// Shutdown the runtime
    pub async fn shutdown(&self) -> Result<(), KernelError> {
        self.kernel.shutdown().await
    }
    
    /// Get the kernel reference
    pub fn kernel(&self) -> &AgentKernel {
        &self.kernel
    }
    
    /// Get the event bus
    pub fn event_bus(&self) -> &anar_event::EventBus {
        self.kernel.event_bus()
    }
    
    /// Wait for the runtime to complete
    pub async fn wait(self) -> Result<(), KernelError> {
        if let Some(handle) = self.runtime_handle {
            handle.await.map_err(|e| KernelError::AgentError(e.to_string()))?
        } else {
            Ok(())
        }
    }
}
