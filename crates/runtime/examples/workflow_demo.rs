//! Workflow Engine Demo
//!
//! Demonstrates the *executing* workflow engine: define a workflow graph,
//! start an instance, and run it to completion through a [`NodeHandler`]
//! that performs each node's action.

use anar_workflow_engine::{
    NodeHandler, NodeOutcome, RetryPolicy, WorkflowDefinition, WorkflowEdge, WorkflowEngine,
    WorkflowNode, WorkflowNodeType,
};
use async_trait::async_trait;
use std::collections::HashMap;
use std::time::Duration;

/// A trivial handler that logs each node it runs and completes the workflow
/// once it reaches an `End` node.
struct LoggingHandler;

#[async_trait]
impl NodeHandler for LoggingHandler {
    async fn execute_node(
        &self,
        node: &WorkflowNode,
        _variables: &HashMap<String, serde_json::Value>,
    ) -> Result<NodeOutcome, anar_workflow_engine::WorkflowEngineError> {
        println!("[WORKFLOW] executing node '{}' ({:?})", node.id, node.node_type);
        match node.node_type {
            WorkflowNodeType::End => Ok(NodeOutcome::Complete),
            _ => Ok(NodeOutcome::Continue),
        }
    }
}

async fn print_history(engine: &WorkflowEngine, id: &str) {
    let inst = engine.get_instance(id).await.unwrap();
    println!(
        "[WORKFLOW] final state: {:?} ({} history events)",
        inst.state,
        inst.history.len()
    );
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    println!("=== ANAR - Workflow Engine Demo ===\n");

    let engine = WorkflowEngine::new();

    // A simple linear pipeline: start -> fetch -> transform -> end
    let definition = WorkflowDefinition {
        id: "data-pipeline".to_string(),
        name: "Data Pipeline".to_string(),
        description: "Fetch, transform, and store data".to_string(),
        nodes: vec![
            WorkflowNode {
                id: "start".to_string(),
                name: "Start".to_string(),
                node_type: WorkflowNodeType::Start,
                retry_policy: None,
                timeout: None,
            },
            WorkflowNode {
                id: "fetch".to_string(),
                name: "Fetch".to_string(),
                node_type: WorkflowNodeType::Action("fetch_data".to_string()),
                retry_policy: Some(RetryPolicy::default()),
                timeout: Some(Duration::from_secs(30)),
            },
            WorkflowNode {
                id: "transform".to_string(),
                name: "Transform".to_string(),
                node_type: WorkflowNodeType::Action("transform_data".to_string()),
                retry_policy: None,
                timeout: None,
            },
            WorkflowNode {
                id: "end".to_string(),
                name: "End".to_string(),
                node_type: WorkflowNodeType::End,
                retry_policy: None,
                timeout: None,
            },
        ],
        edges: vec![
            WorkflowEdge {
                from: "start".to_string(),
                to: "fetch".to_string(),
                condition: None,
            },
            WorkflowEdge {
                from: "fetch".to_string(),
                to: "transform".to_string(),
                condition: None,
            },
            WorkflowEdge {
                from: "transform".to_string(),
                to: "end".to_string(),
                condition: None,
            },
        ],
    };

    engine.register_definition(definition).await;
    println!("[WORKFLOW] Registered 'data-pipeline' definition");

    let instance_id = engine
        .create_instance("data-pipeline")
        .await
        .expect("create instance");
    println!("[WORKFLOW] Created instance: {}", instance_id);

    engine.start(&instance_id).await.expect("start");
    println!("[WORKFLOW] Started; running to completion...\n");

    let final_state = engine
        .run_to_completion(&instance_id, &LoggingHandler, 16)
        .await
        .expect("run to completion");

    println!();
    println!("[WORKFLOW] Execution finished: {:?}", final_state);
    print_history(&engine, &instance_id).await;

    println!("\nDone!");
}
