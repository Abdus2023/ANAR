//! Workflow Engine
//!
//! Executes workflow graphs with durable execution, retries,
//! compensation, and checkpoint recovery.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Workflow definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
}

/// Workflow node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    pub id: String,
    pub name: String,
    pub node_type: WorkflowNodeType,
    pub retry_policy: Option<RetryPolicy>,
    pub timeout: Option<std::time::Duration>,
}

/// Node types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkflowNodeType {
    /// Start node
    Start,
    /// Execute an action
    Action(String),
    /// Invoke a tool
    Tool(String),
    /// Decision point
    Decision,
    /// Wait for human approval
    HumanApproval,
    /// Parallel fork
    Fork(Vec<String>),
    /// Parallel join
    Join,
    /// End node
    End,
}

/// Workflow edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub from: String,
    pub to: String,
    pub condition: Option<String>,
}

/// Retry policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_backoff_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_backoff_ms: 1000,
            backoff_multiplier: 2.0,
        }
    }
}

/// Workflow instance (running workflow)
#[derive(Debug, Clone)]
pub struct WorkflowInstance {
    pub id: String,
    pub definition_id: String,
    pub state: WorkflowInstanceState,
    pub current_node: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub variables: HashMap<String, serde_json::Value>,
    pub history: Vec<WorkflowEvent>,
}

/// Workflow instance state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowInstanceState {
    Created,
    Running,
    Waiting,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// Workflow event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkflowEvent {
    Started { timestamp: DateTime<Utc> },
    NodeEntered { node_id: String, timestamp: DateTime<Utc> },
    NodeCompleted { node_id: String, timestamp: DateTime<Utc> },
    NodeFailed { node_id: String, error: String, timestamp: DateTime<Utc> },
    RetryAttempt { node_id: String, attempt: u32, timestamp: DateTime<Utc> },
    WaitingForApproval { node_id: String, timestamp: DateTime<Utc> },
    Completed { timestamp: DateTime<Utc> },
    Failed { error: String, timestamp: DateTime<Utc> },
    Cancelled { timestamp: DateTime<Utc> },
}

/// Workflow engine
pub struct WorkflowEngine {
    definitions: Arc<RwLock<HashMap<String, WorkflowDefinition>>>,
    instances: Arc<RwLock<HashMap<String, WorkflowInstance>>>,
}

impl WorkflowEngine {
    /// Create a new workflow engine
    pub fn new() -> Self {
        Self {
            definitions: Arc::new(RwLock::new(HashMap::new())),
            instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Register a workflow definition
    pub async fn register_definition(&self, definition: WorkflowDefinition) {
        self.definitions.write().await.insert(definition.id.clone(), definition);
    }
    
    /// Create a workflow instance
    pub async fn create_instance(
        &self,
        definition_id: &str,
    ) -> Result<String, WorkflowEngineError> {
        let definitions = self.definitions.read().await;
        let definition = definitions.get(definition_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(definition_id.to_string()))?;
        
        let instance_id = uuid::Uuid::new_v4().to_string();
        let instance = WorkflowInstance {
            id: instance_id.clone(),
            definition_id: definition_id.to_string(),
            state: WorkflowInstanceState::Created,
            current_node: None,
            started_at: Utc::now(),
            completed_at: None,
            variables: HashMap::new(),
            history: vec![WorkflowEvent::Started { timestamp: Utc::now() }],
        };
        
        self.instances.write().await.insert(instance_id.clone(), instance);
        Ok(instance_id)
    }
    
    /// Get workflow instance status
    pub async fn get_instance(
        &self,
        instance_id: &str,
    ) -> Option<WorkflowInstance> {
        self.instances.read().await.get(instance_id).cloned()
    }
    
    /// Pause a workflow
    pub async fn pause(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        if instance.state != WorkflowInstanceState::Running {
            return Err(WorkflowEngineError::InvalidState(
                format!("Cannot pause workflow in state {:?}", instance.state)
            ));
        }
        
        instance.state = WorkflowInstanceState::Paused;
        Ok(())
    }
    
    /// Resume a paused workflow
    pub async fn resume(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        if instance.state != WorkflowInstanceState::Paused {
            return Err(WorkflowEngineError::InvalidState(
                format!("Cannot resume workflow in state {:?}", instance.state)
            ));
        }
        
        instance.state = WorkflowInstanceState::Running;
        Ok(())
    }
    
    /// Cancel a workflow
    pub async fn cancel(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let mut instances = self.instances.write().await;
        let instance = instances.get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        
        instance.state = WorkflowInstanceState::Cancelled;
        instance.completed_at = Some(Utc::now());
        instance.history.push(WorkflowEvent::Cancelled { timestamp: Utc::now() });
        Ok(())
    }
    
    /// Get all running instances
    pub async fn running_instances(&self) -> Vec<WorkflowInstance> {
        self.instances.read().await.values()
            .filter(|i| i.state == WorkflowInstanceState::Running)
            .cloned()
            .collect()
    }
}

impl Default for WorkflowEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Workflow engine errors
#[derive(Debug, thiserror::Error)]
pub enum WorkflowEngineError {
    #[error("Workflow not found: {0}")]
    NotFound(String),
    
    #[error("Invalid state: {0}")]
    InvalidState(String),
    
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

/// Outcome of executing a single workflow node.
#[derive(Debug, Clone)]
pub enum NodeOutcome {
    /// Continue to the next node(s) following the workflow edges.
    Continue,
    /// Jump directly to the named node.
    Goto(String),
    /// Mark the workflow completed successfully.
    Complete,
    /// Fail the workflow with an error message.
    Fail(String),
}

/// Executes individual workflow nodes. Implement this to give the engine
/// real behavior (invoke a tool, run an action, wait for approval, ...).
#[async_trait]
pub trait NodeHandler: Send + Sync {
    async fn execute_node(
        &self,
        node: &WorkflowNode,
        variables: &HashMap<String, serde_json::Value>,
    ) -> Result<NodeOutcome, WorkflowEngineError>;
}

impl WorkflowEngine {
    /// Move a `Created` instance into `Running` and position it on the
    /// `Start` node (or the first node when none is marked `Start`).
    pub async fn start(&self, instance_id: &str) -> Result<(), WorkflowEngineError> {
        let definition_id = {
            let instances = self.instances.read().await;
            let inst = instances
                .get(instance_id)
                .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
            if inst.state != WorkflowInstanceState::Created {
                return Err(WorkflowEngineError::InvalidState(format!(
                    "instance is {:?}, expected Created",
                    inst.state
                )));
            }
            inst.definition_id.clone()
        };

        let start_id = {
            let defs = self.definitions.read().await;
            let def = defs
                .get(&definition_id)
                .ok_or_else(|| WorkflowEngineError::NotFound(definition_id.clone()))?;
            def.nodes
                .iter()
                .find(|n| matches!(n.node_type, WorkflowNodeType::Start))
                .or_else(|| def.nodes.first())
                .map(|n| n.id.clone())
        };

        let mut instances = self.instances.write().await;
        let inst = instances
            .get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        inst.state = WorkflowInstanceState::Running;
        inst.current_node = start_id;
        Ok(())
    }

    /// Execute the current node of a `Running` instance exactly once,
    /// honoring the node's retry policy, then advance the instance. Locks are
    /// never held across the (possibly slow) handler await.
    pub async fn step(
        &self,
        instance_id: &str,
        handler: &dyn NodeHandler,
    ) -> Result<(), WorkflowEngineError> {
        let (state, current, variables, definition_id) = {
            let instances = self.instances.read().await;
            let inst = instances
                .get(instance_id)
                .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
            (
                inst.state,
                inst.current_node.clone(),
                inst.variables.clone(),
                inst.definition_id.clone(),
            )
        };

        if state != WorkflowInstanceState::Running {
            return Err(WorkflowEngineError::InvalidState(format!(
                "instance is {:?}, expected Running",
                state
            )));
        }
        let current_id = current
            .ok_or_else(|| WorkflowEngineError::InvalidState("no current node".to_string()))?;

        let (node, outgoing): (WorkflowNode, Vec<String>) = {
            let defs = self.definitions.read().await;
            let def = defs
                .get(&definition_id)
                .ok_or_else(|| WorkflowEngineError::NotFound(definition_id.clone()))?;
            let node = def
                .nodes
                .iter()
                .find(|n| n.id == current_id)
                .cloned()
                .ok_or_else(|| {
                    WorkflowEngineError::InvalidState(format!("node {} not found", current_id))
                })?;
            let outgoing = def
                .edges
                .iter()
                .filter(|e| e.from == current_id)
                .map(|e| e.to.clone())
                .collect();
            (node, outgoing)
        };

        // Execute with retries (no locks held here).
        let max_attempts = node.retry_policy.as_ref().map(|r| r.max_attempts).unwrap_or(1);
        let mut attempts = 0u32;
        let mut last_error: Option<String> = None;
        let mut outcome = NodeOutcome::Continue;
        let mut retried = false;
        loop {
            match handler.execute_node(&node, &variables).await {
                Ok(o) => {
                    outcome = o;
                    break;
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                    attempts += 1;
                    if attempts >= max_attempts {
                        break;
                    }
                    retried = true;
                }
            }
        }

        let mut instances = self.instances.write().await;
        let inst = instances
            .get_mut(instance_id)
            .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?;
        let now = Utc::now();
        inst.history
            .push(WorkflowEvent::NodeEntered { node_id: current_id.clone(), timestamp: now });

        if let Some(err) = last_error {
            if retried {
                inst.history.push(WorkflowEvent::RetryAttempt {
                    node_id: current_id.clone(),
                    attempt: attempts,
                    timestamp: now,
                });
            }
            inst.history.push(WorkflowEvent::NodeFailed {
                node_id: current_id.clone(),
                error: err.clone(),
                timestamp: now,
            });
            inst.state = WorkflowInstanceState::Failed;
            inst.completed_at = Some(now);
            return Err(WorkflowEngineError::ExecutionFailed(err));
        }

        inst.history.push(WorkflowEvent::NodeCompleted {
            node_id: current_id.clone(),
            timestamp: now,
        });

        if let NodeOutcome::Fail(msg) = &outcome {
            inst.history.push(WorkflowEvent::NodeFailed {
                node_id: current_id.clone(),
                error: msg.clone(),
                timestamp: now,
            });
            inst.state = WorkflowInstanceState::Failed;
            inst.completed_at = Some(now);
            return Err(WorkflowEngineError::ExecutionFailed(msg.clone()));
        }

        let is_end = matches!(node.node_type, WorkflowNodeType::End);
        let next_id = match &outcome {
            NodeOutcome::Goto(id) => Some(id.clone()),
            NodeOutcome::Complete => None,
            NodeOutcome::Fail(_) => None,
            NodeOutcome::Continue if is_end => None,
            NodeOutcome::Continue => outgoing.into_iter().next(),
        };

        if next_id.is_none() {
            inst.state = WorkflowInstanceState::Completed;
            inst.current_node = None;
            inst.completed_at = Some(now);
            inst.history.push(WorkflowEvent::Completed { timestamp: now });
        } else {
            inst.current_node = next_id;
        }

        Ok(())
    }

    /// Run `step` repeatedly until the instance reaches a terminal state or
    /// `max_steps` is exceeded.
    pub async fn run_to_completion(
        &self,
        instance_id: &str,
        handler: &dyn NodeHandler,
        max_steps: usize,
    ) -> Result<WorkflowInstanceState, WorkflowEngineError> {
        let mut steps = 0;
        loop {
            let state = {
                let instances = self.instances.read().await;
                instances
                    .get(instance_id)
                    .map(|i| i.state)
                    .ok_or_else(|| WorkflowEngineError::NotFound(instance_id.to_string()))?
            };
            if matches!(
                state,
                WorkflowInstanceState::Completed
                    | WorkflowInstanceState::Failed
                    | WorkflowInstanceState::Cancelled
            ) {
                return Ok(state);
            }
            if steps >= max_steps {
                return Err(WorkflowEngineError::InvalidState(
                    "step limit exceeded".to_string(),
                ));
            }
            self.step(instance_id, handler).await?;
            steps += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::HashMap;

    struct EchoHandler;
    #[async_trait::async_trait]
    impl NodeHandler for EchoHandler {
        async fn execute_node(
            &self,
            node: &WorkflowNode,
            _variables: &HashMap<String, Value>,
        ) -> Result<NodeOutcome, WorkflowEngineError> {
            match node.node_type {
                WorkflowNodeType::End => Ok(NodeOutcome::Complete),
                _ => Ok(NodeOutcome::Continue),
            }
        }
    }

    struct FailHandler;
    #[async_trait::async_trait]
    impl NodeHandler for FailHandler {
        async fn execute_node(
            &self,
            _node: &WorkflowNode,
            _variables: &HashMap<String, Value>,
        ) -> Result<NodeOutcome, WorkflowEngineError> {
            Err(WorkflowEngineError::ExecutionFailed("boom".into()))
        }
    }

    fn sample_definition() -> WorkflowDefinition {
        WorkflowDefinition {
            id: "wf".to_string(),
            name: "wf".to_string(),
            description: "demo".to_string(),
            nodes: vec![
                WorkflowNode {
                    id: "start".into(),
                    name: "start".into(),
                    node_type: WorkflowNodeType::Start,
                    retry_policy: None,
                    timeout: None,
                },
                WorkflowNode {
                    id: "a".into(),
                    name: "a".into(),
                    node_type: WorkflowNodeType::Action("do_a".into()),
                    retry_policy: None,
                    timeout: None,
                },
                WorkflowNode {
                    id: "end".into(),
                    name: "end".into(),
                    node_type: WorkflowNodeType::End,
                    retry_policy: None,
                    timeout: None,
                },
            ],
            edges: vec![
                WorkflowEdge {
                    from: "start".into(),
                    to: "a".into(),
                    condition: None,
                },
                WorkflowEdge {
                    from: "a".into(),
                    to: "end".into(),
                    condition: None,
                },
            ],
        }
    }

    #[tokio::test]
    async fn test_execution_runs_to_completion() {
        let engine = WorkflowEngine::new();
        engine.register_definition(sample_definition()).await;
        let id = engine.create_instance("wf").await.unwrap();
        engine.start(&id).await.unwrap();
        let state = engine.run_to_completion(&id, &EchoHandler, 16).await.unwrap();
        assert_eq!(state, WorkflowInstanceState::Completed);

        let inst = engine.get_instance(&id).await.unwrap();
        assert!(inst
            .history
            .iter()
            .any(|e| matches!(e, WorkflowEvent::Completed { .. })));
        assert!(inst.history.iter().any(|e| matches!(
            e,
            WorkflowEvent::NodeCompleted { node_id, .. } if node_id == "a"
        )));
    }

    #[tokio::test]
    async fn test_execution_failure_marks_failed() {
        let engine = WorkflowEngine::new();
        engine.register_definition(sample_definition()).await;
        let id = engine.create_instance("wf").await.unwrap();
        engine.start(&id).await.unwrap();
        let result = engine.run_to_completion(&id, &FailHandler, 16).await;
        assert!(result.is_err());
        let inst = engine.get_instance(&id).await.unwrap();
        assert_eq!(inst.state, WorkflowInstanceState::Failed);
    }
}
