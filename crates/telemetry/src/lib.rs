//! Telemetry System
//!
//! Observability for the Agent Runtime: traces, metrics, logs,
//! decision tracking, and cost accounting.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use anar_event::AgentId;
use std::collections::HashMap;
use std::sync::Mutex;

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

/// In-memory telemetry recorder. Keeps metrics, spans, decisions, and costs
/// in plain `Mutex`-guarded collections — handy for tests and local runs.
#[derive(Default)]
pub struct InMemoryTelemetry {
    metrics: Mutex<Vec<Metric>>,
    spans: Mutex<HashMap<String, AgentSpan>>,
    completed_spans: Mutex<Vec<AgentSpan>>,
    decisions: Mutex<Vec<DecisionRecord>>,
    costs: Mutex<Vec<CostRecord>>,
}

impl InMemoryTelemetry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn metrics(&self) -> Vec<Metric> {
        self.metrics.lock().unwrap().clone()
    }

    pub fn decisions(&self) -> Vec<DecisionRecord> {
        self.decisions.lock().unwrap().clone()
    }

    pub fn costs(&self) -> Vec<CostRecord> {
        self.costs.lock().unwrap().clone()
    }

    pub fn completed_spans(&self) -> Vec<AgentSpan> {
        self.completed_spans.lock().unwrap().clone()
    }
}

impl TelemetryKernel for InMemoryTelemetry {
    fn record_metric(&self, metric: Metric) {
        self.metrics.lock().unwrap().push(metric);
    }

    fn start_span(&self, span: AgentSpan) {
        self.spans.lock().unwrap().insert(span.span_id.clone(), span);
    }

    fn end_span(&self, span_id: &str) {
        if let Some(span) = self.spans.lock().unwrap().remove(span_id) {
            self.completed_spans.lock().unwrap().push(span);
        }
    }

    fn record_decision(&self, decision: DecisionRecord) {
        self.decisions.lock().unwrap().push(decision);
    }

    fn record_cost(&self, cost: CostRecord) {
        self.costs.lock().unwrap().push(cost);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_records_metrics_and_decisions() {
        let tel = InMemoryTelemetry::new();
        tel.record_metric(Metric::Counter {
            name: "requests".into(),
            value: 1,
        });
        tel.record_decision(DecisionRecord {
            agent_id: AgentId::new("a1"),
            goal: "g".into(),
            options: vec!["x".into()],
            selected: "x".into(),
            confidence: 0.9,
            policy_context: serde_json::Value::Null,
            timestamp: chrono::Utc::now(),
        });
        assert_eq!(tel.metrics().len(), 1);
        assert_eq!(tel.decisions().len(), 1);
    }

    #[test]
    fn test_span_lifecycle() {
        let tel = InMemoryTelemetry::new();
        tel.start_span(AgentSpan {
            trace_id: "t".into(),
            span_id: "s1".into(),
            parent_span_id: None,
            agent_id: AgentId::new("a1"),
            operation: "op".into(),
            start: chrono::Utc::now(),
            end: None,
            attributes: serde_json::Value::Null,
        });
        assert_eq!(tel.completed_spans().len(), 0);
        tel.end_span("s1");
        assert_eq!(tel.completed_spans().len(), 1);
    }
}
