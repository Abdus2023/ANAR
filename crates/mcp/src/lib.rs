//! Model Context Protocol (MCP) support for ANAR.
//!
//! This crate models the MCP wire protocol (JSON-RPC 2.0 based) and provides
//! transports so agents can expose and consume tools/resources following the
//! MCP specification:
//!
//! * [`McpServer::handle`] — transport-agnostic request routing.
//! * [`serve_stdio`] / [`serve_stdin_stdout`] — newline-delimited JSON-RPC over
//!   any `AsyncRead`/`AsyncWrite` pair (the classic MCP stdio server role).
//! * [`channel`] / [`McpClient`] / [`McpServerEndpoint`] — an in-process
//!   `tokio::mpsc` transport for embedding and tests.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;

mod transport;

pub use transport::*;

// ---------------------------------------------------------------------------
// JSON-RPC 2.0 envelope
// ---------------------------------------------------------------------------

/// JSON-RPC 2.0 request id: either a string or an integer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    String(String),
    Number(i64),
}

/// A JSON-RPC 2.0 request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: RequestId,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// A JSON-RPC 2.0 error object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl JsonRpcError {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }
}

/// A JSON-RPC 2.0 response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: RequestId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// A JSON-RPC 2.0 notification (no id, no response expected).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    pub jsonrpc: String,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// The three kinds of JSON-RPC messages exchanged over MCP.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpMessage {
    Request(JsonRpcRequest),
    Response(JsonRpcResponse),
    Notification(JsonRpcNotification),
}

// ---------------------------------------------------------------------------
// MCP content types
// ---------------------------------------------------------------------------

/// A tool exposed over MCP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    /// JSON Schema describing the tool's input.
    pub input_schema: serde_json::Value,
}

/// A call to a tool (the `tools/call` method).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,
}

/// Result of a tool call (the `tools/call` response result).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallResult {
    pub content: Vec<ContentBlock>,
    #[serde(default)]
    pub is_error: bool,
}

/// A single piece of tool content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlock {
    #[serde(rename = "type")]
    pub content_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// A resource exposed over MCP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResource {
    pub uri: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Well-known MCP method names.
pub mod methods {
    pub const INITIALIZE: &str = "initialize";
    pub const PING: &str = "ping";
    pub const TOOLS_LIST: &str = "tools/list";
    pub const TOOLS_CALL: &str = "tools/call";
    pub const RESOURCES_LIST: &str = "resources/list";
    pub const RESOURCES_READ: &str = "resources/read";
    pub const PROMPTS_LIST: &str = "prompts/list";
}

/// MCP protocol / transport errors.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    #[error("Transport error: {0}")]
    Transport(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Method not found: {0}")]
    MethodNotFound(String),
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

// ---------------------------------------------------------------------------
// Server / transport
// ---------------------------------------------------------------------------

/// Handler that answers MCP requests. Implement this to expose tools and
/// resources to MCP clients.
#[async_trait]
pub trait McpHandler: Send + Sync {
    /// List the tools provided by this handler.
    async fn list_tools(&self) -> Vec<McpTool>;

    /// Invoke a tool.
    async fn call_tool(&self, call: ToolCall) -> Result<ToolCallResult, McpError>;

    /// List resources (default: none).
    async fn list_resources(&self) -> Vec<McpResource> {
        Vec::new()
    }

    /// Read a resource by URI (default: unsupported).
    async fn read_resource(&self, _uri: &str) -> Result<ContentBlock, McpError> {
        Err(McpError::InvalidRequest("resource reading not supported".into()))
    }
}

/// Transport-agnostic MCP server: routes a parsed JSON-RPC request to a
/// handler and produces a JSON-RPC response.
pub struct McpServer {
    handler: Arc<dyn McpHandler>,
}

impl McpServer {
    pub fn new(handler: Arc<dyn McpHandler>) -> Self {
        Self { handler }
    }

    /// Handle a single parsed request and produce a response.
    pub async fn handle(&self, req: JsonRpcRequest) -> JsonRpcResponse {
        let id = req.id.clone();
        let result = match req.method.as_str() {
            "tools/list" => {
                let tools = self.handler.list_tools().await;
                Ok(serde_json::json!({ "tools": tools }))
            }
            "tools/call" => {
                let call: ToolCall = match req
                    .params
                    .and_then(|p| serde_json::from_value(p).ok())
                {
                    Some(c) => c,
                    None => return error_response(id, JsonRpcError::new(-32602, "invalid params")),
                };
                match self.handler.call_tool(call).await {
                    Ok(r) => Ok(serde_json::to_value(r).unwrap_or(serde_json::Value::Null)),
                    Err(e) => return error_response(id, JsonRpcError::new(-32603, e.to_string())),
                }
            }
            "resources/list" => {
                let resources = self.handler.list_resources().await;
                Ok(serde_json::json!({ "resources": resources }))
            }
            "ping" => Ok(serde_json::json!({ "pong": true })),
            other => {
                return error_response(
                    id,
                    JsonRpcError::new(-32601, format!("method not found: {}", other)),
                )
            }
        };

        match result {
            Ok(value) => JsonRpcResponse {
                jsonrpc: "2.0".into(),
                id,
                result: Some(value),
                error: None,
            },
            Err(e) => error_response(id, e),
        }
    }
}

fn error_response(id: RequestId, err: JsonRpcError) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0".into(),
        id,
        result: None,
        error: Some(err),
    }
}

/// Client half of an in-process connection. Send requests and read back
/// the matching response.
pub struct McpClient {
    request_tx: mpsc::Sender<JsonRpcRequest>,
    response_rx: mpsc::Receiver<JsonRpcResponse>,
}

impl McpClient {
    pub fn new(
        request_tx: mpsc::Sender<JsonRpcRequest>,
        response_rx: mpsc::Receiver<JsonRpcResponse>,
    ) -> Self {
        Self {
            request_tx,
            response_rx,
        }
    }

    /// Issue a request and await the response carrying the same id.
    pub async fn call(
        &mut self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<JsonRpcResponse, McpError> {
        let id = RequestId::String(uuid::Uuid::new_v4().to_string());
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: id.clone(),
            method: method.into(),
            params,
        };
        self.request_tx
            .send(req)
            .await
            .map_err(|e| McpError::Transport(e.to_string()))?;

        loop {
            let resp = self
                .response_rx
                .recv()
                .await
                .ok_or_else(|| McpError::Transport("channel closed".into()))?;
            if resp.id == id {
                return Ok(resp);
            }
            // Ignore responses for other in-flight requests.
        }
    }
}

/// Server half of an in-process connection: receive requests and send
/// responses produced by the [`McpServer`].
pub struct McpServerEndpoint {
    handler: Arc<dyn McpHandler>,
    request_rx: mpsc::Receiver<JsonRpcRequest>,
    response_tx: mpsc::Sender<JsonRpcResponse>,
}

impl McpServerEndpoint {
    pub fn new(
        handler: Arc<dyn McpHandler>,
        request_rx: mpsc::Receiver<JsonRpcRequest>,
        response_tx: mpsc::Sender<JsonRpcResponse>,
    ) -> Self {
        Self {
            handler,
            request_rx,
            response_tx,
        }
    }

    /// Run the server loop until the request channel closes or the client
    /// stops consuming responses.
    pub async fn run(mut self) {
        let server = McpServer::new(self.handler.clone());
        while let Some(req) = self.request_rx.recv().await {
            let resp = server.handle(req).await;
            if self.response_tx.send(resp).await.is_err() {
                break;
            }
        }
    }
}

/// Create an in-process client paired with the raw request/response channel
/// ends. Supply a [`McpHandler`] to build a [`McpServerEndpoint`] from the
/// returned `(request_rx, response_tx)`.
pub fn channel(
    capacity: usize,
) -> (McpClient, mpsc::Receiver<JsonRpcRequest>, mpsc::Sender<JsonRpcResponse>) {
    let (req_tx, req_rx) = mpsc::channel(capacity);
    let (res_tx, res_rx) = mpsc::channel(capacity);
    let client = McpClient::new(req_tx, res_rx);
    (client, req_rx, res_tx)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EchoHandler;

    #[async_trait]
    impl McpHandler for EchoHandler {
        async fn list_tools(&self) -> Vec<McpTool> {
            vec![McpTool {
                name: "echo".into(),
                description: "Echoes its input text".into(),
                input_schema: serde_json::Value::Null,
            }]
        }

        async fn call_tool(&self, call: ToolCall) -> Result<ToolCallResult, McpError> {
            let text = call
                .arguments
                .and_then(|a| a.get("text").cloned())
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_default();
            Ok(ToolCallResult {
                content: vec![ContentBlock {
                    content_type: "text".into(),
                    text: Some(text),
                    data: None,
                    mime_type: None,
                }],
                is_error: false,
            })
        }
    }

    #[tokio::test]
    async fn test_mcp_roundtrip() {
        let (mut client, rrx, stx) = channel(16);
        let handler = Arc::new(EchoHandler);
        let endpoint = McpServerEndpoint::new(handler, rrx, stx);
        tokio::spawn(endpoint.run());

        let resp = client.call(methods::TOOLS_LIST, None).await.unwrap();
        assert!(resp.error.is_none());
        assert!(resp.result.is_some());

        let resp2 = client
            .call(
                methods::TOOLS_CALL,
                Some(serde_json::json!({ "text": "hello" })),
            )
            .await
            .unwrap();
        assert!(resp2.error.is_none());
        assert!(resp2.result.is_some());
    }

    #[tokio::test]
    async fn test_ping_method() {
        let handler = Arc::new(EchoHandler);
        let server = McpServer::new(handler);
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: RequestId::Number(7),
            method: methods::PING.into(),
            params: None,
        };
        let resp = server.handle(req).await;
        assert!(resp.error.is_none());
        assert_eq!(resp.id, RequestId::Number(7));
    }

    #[tokio::test]
    async fn test_unknown_method_errors() {
        let handler = Arc::new(EchoHandler);
        let server = McpServer::new(handler);
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: RequestId::String("abc".into()),
            method: "does/not/exist".into(),
            params: None,
        };
        let resp = server.handle(req).await;
        assert!(resp.error.is_some());
        assert_eq!(resp.error.unwrap().code, -32601);
    }

    #[tokio::test]
    fn test_message_serialize_roundtrip() {
        let msg = McpMessage::Request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: RequestId::Number(1),
            method: "ping".into(),
            params: None,
        });
        let s = serde_json::to_string(&msg).unwrap();
        let back: McpMessage = serde_json::from_str(&s).unwrap();
        assert!(matches!(back, McpMessage::Request(_)));
    }
}
