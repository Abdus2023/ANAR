//! Tool Runtime
//!
//! Manages agent tools/capabilities with sandboxing, discovery, and lifecycle.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use anar_event::{AgentId, ToolId};

/// Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    /// Unique identifier
    pub id: ToolId,
    
    /// Human-readable name
    pub name: String,
    
    /// Description
    pub description: String,
    
    /// Input schema (JSON Schema)
    pub input_schema: serde_json::Value,
    
    /// Output schema
    pub output_schema: serde_json::Value,
    
    /// Required capabilities
    pub required_capabilities: Vec<String>,
    
    /// Tool runtime type
    pub runtime: ToolRuntimeType,
}

/// Tool runtime types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolRuntimeType {
    NativeRust,
    Wasm,
    Python,
    JavaScript,
    Http,
    Mcp,
}

/// Tool request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRequest {
    /// Calling agent
    pub agent_id: AgentId,
    
    /// Tool to invoke
    pub tool_id: ToolId,
    
    /// Input parameters
    pub input: serde_json::Value,
}

/// Tool result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// Success or failure
    pub success: bool,
    
    /// Output value
    pub output: Option<serde_json::Value>,
    
    /// Error message if failed
    pub error: Option<String>,
    
    /// Execution metrics
    pub metrics: ToolMetrics,
}

/// Tool execution metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolMetrics {
    /// Execution duration in milliseconds
    pub duration_ms: u64,
    
    /// Tokens consumed (if applicable)
    pub tokens: u64,
    
    /// Cost in USD
    pub cost: f64,
}

/// Tool trait
#[async_trait]
pub trait Tool: Send + Sync {
    /// Execute the tool
    async fn execute(&self, request: ToolRequest) -> Result<ToolResult, ToolError>;
    
    /// Get tool definition
    fn definition(&self) -> ToolDefinition;
}

/// Tool errors
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("Tool not found: {0}")]
    NotFound(String),
    
    #[error("Tool execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    
    #[error("Timeout")]
    Timeout,
}

/// Tool registry
pub struct ToolRegistry {
    tools: dashmap::DashMap<ToolId, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: dashmap::DashMap::new(),
        }
    }
    
    /// Register a tool
    pub fn register(&self, tool: Box<dyn Tool>) {
        let def = tool.definition();
        self.tools.insert(def.id, tool);
    }
    
    /// Discover tools by capability
    pub fn discover(&self, capability: &str) -> Vec<ToolDefinition> {
        self.tools
            .iter()
            .filter(|entry| {
                entry.value().definition().required_capabilities
                    .iter()
                    .any(|c| c == capability)
            })
            .map(|entry| entry.value().definition())
            .collect()
    }
    
    /// Execute a tool
    pub async fn execute(&self, request: ToolRequest) -> Result<ToolResult, ToolError> {
        let tool = self.tools.get(&request.tool_id)
            .ok_or_else(|| ToolError::NotFound(request.tool_id.0.clone()))?;
        
        tool.execute(request).await
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
