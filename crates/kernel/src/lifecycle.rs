use crate::KernelConfig;

/// Lifecycle coordinator for the kernel
pub struct LifecycleCoordinator {
    config: KernelConfig,
}

impl LifecycleCoordinator {
    pub fn new(config: KernelConfig) -> Self {
        Self { config }
    }
    
    pub fn config(&self) -> &KernelConfig {
        &self.config
    }
}
