//! Telemetry System
//!
//! Observability for the Agent Runtime: traces, metrics, logs,
//! decision tracking, and cost accounting.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;

/// Trace span for agent operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSpan {
    /// Trace ID
    pub trace_id: String,
    
    /// Span ID
    pub span_id: String,
    
    /// Parent span ID
    pub parent_span_id: Option<String>,
    
    /// Agent ID
    pub agent_id: AgentId,
    
    /// Operation name
    pub operation: String,
    
    /// Start time
    pub start: DateTime<Utc>,
    
    /// End time
    pub end: Option<DateTime<Utc>>,
    
    /// Attributes
    pub attributes: serde_json::Value,
}

/// Metric types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Metric {
    Counter { name: String, value: u64 },
    Gauge { name: String, value: f64 },
    Histogram { name: String, value: f64 },
}

/// Decision record (unique to agent runtimes)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionRecord {
    /// Agent that made the decision
    pub agent_id: AgentId,
    
    /// Goal context
    pub goal: String,
    
    /// Available options
    pub options: Vec<String>,
    
    /// Selected action
    pub selected: String,
    
    /// Confidence
    pub confidence: f64,
    
    /// Policy context
    pub policy_context: serde_json::Value,
    
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Cost record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostRecord {
    /// Agent ID
    pub agent_id: AgentId,
    
    /// Tokens consumed
    pub tokens: u64,
    
    /// Compute time in ms
    pub compute_ms: u64,
    
    /// External API cost
    pub external_cost: f64,
    
    /// Total cost
    pub total_cost: f64,
    
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Telemetry kernel trait
pub trait TelemetryKernel: Send + Sync {
    /// Record a metric
    fn record_metric(&self, metric: Metric);
    
    /// Start a trace span
    fn start_span(&self, span: AgentSpan);
    
    /// End a trace span
    fn end_span(&self, span_id: &str);
    
    /// Record a decision
    fn record_decision(&self, decision: DecisionRecord);
    
    /// Record cost
    fn record_cost(&self, cost: CostRecord);
}
