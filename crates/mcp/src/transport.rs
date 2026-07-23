//! MCP Stdio transport.
//!
//! The Model Context Protocol is normally spoken over a stdio pair: a client
//! spawns the server as a subprocess, writes JSON-RPC requests (one
//! newline-delimited JSON object per line) to the server's stdin, and reads
//! JSON-RPC responses from the server's stdout.
//!
//! [`serve_stdio`] implements that framing for any [`AsyncRead`]/[`AsyncWrite`]
//! pair, so it works equally well against `tokio::io::stdin()`/`stdout()` or an
//! in-memory `tokio::io::duplex` stream used in tests.

use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::{JsonRpcRequest, JsonRpcResponse, McpError, McpHandler, McpServer};

/// Serve an [`McpHandler`] over a byte stream using newline-delimited
/// JSON-RPC framing.
///
/// Reads one JSON-RPC request per line from `reader`, dispatches it to a
/// [`McpServer`] built on `handler`, and writes the JSON-RPC response (also
/// newline-terminated) to `writer`. Returns when `reader` reaches EOF.
pub async fn serve_stdio<R, W>(
    handler: Arc<dyn McpHandler>,
    mut reader: R,
    mut writer: W,
) -> Result<(), McpError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let server = McpServer::new(handler);
    let mut buf: Vec<u8> = Vec::with_capacity(256);
    let mut byte = [0u8; 1];

    loop {
        buf.clear();
        let mut eof = false;

        // Accumulate a single line (terminated by '\n').
        loop {
            match reader.read(&mut byte).await {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(_) => {
                    if byte[0] == b'\n' {
                        break;
                    }
                    buf.push(byte[0]);
                }
                Err(e) => return Err(McpError::Transport(e.to_string())),
            }
        }

        if eof {
            break;
        }

        let line = match std::str::from_utf8(&buf) {
            Ok(s) => s.trim(),
            Err(e) => return Err(McpError::Serialization(e.to_string())),
        };
        if line.is_empty() {
            continue;
        }

        let req: JsonRpcRequest = serde_json::from_str(line)
            .map_err(|e| McpError::Serialization(e.to_string()))?;

        let resp = server.handle(req).await;

        let mut out = serde_json::to_vec(&resp)
            .map_err(|e| McpError::Serialization(e.to_string()))?;
        out.push(b'\n');

        writer
            .write_all(&out)
            .await
            .map_err(|e| McpError::Transport(e.to_string()))?;
        writer
            .flush()
            .await
            .map_err(|e| McpError::Transport(e.to_string()))?;
    }

    Ok(())
}

/// Convenience wrapper that serves an [`McpHandler`] over the process's
/// standard input/output — the classic MCP stdio server role.
pub async fn serve_stdin_stdout(handler: Arc<dyn McpHandler>) -> Result<(), McpError> {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    serve_stdio(handler, stdin, stdout).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{McpHandler, McpTool, ToolCall, ToolCallResult};
    use async_trait::async_trait;

    struct ListHandler;

    #[async_trait]
    impl McpHandler for ListHandler {
        async fn list_tools(&self) -> Vec<McpTool> {
            vec![McpTool {
                name: "echo".into(),
                description: "Echoes input".into(),
                input_schema: serde_json::Value::Null,
            }]
        }

        async fn call_tool(&self, _call: ToolCall) -> Result<ToolCallResult, McpError> {
            Ok(ToolCallResult {
                content: vec![],
                is_error: false,
            })
        }
    }

    #[tokio::test]
    async fn test_stdio_transport_roundtrip() {
        let (server_io, client_io) = tokio::io::duplex(1024);
        let (srv_read, srv_write) = tokio::io::split(server_io);
        let (mut cli_read, mut cli_write) = tokio::io::split(client_io);

        let handler = Arc::new(ListHandler);
        tokio::spawn(async move {
            let _ = serve_stdio(handler, srv_read, srv_write).await;
        });

        // Client -> server: a tools/list request.
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: crate::RequestId::Number(1),
            method: "tools/list".into(),
            params: None,
        };
        let mut line = serde_json::to_vec(&req).unwrap();
        line.push(b'\n');
        cli_write.write_all(&line).await.unwrap();
        cli_write.flush().await.unwrap();

        // Server -> client: read the response line.
        let mut buf = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            let n = cli_read.read(&mut byte).await.unwrap();
            if n == 0 || byte[0] == b'\n' {
                break;
            }
            buf.push(byte[0]);
        }

        let resp: JsonRpcResponse = serde_json::from_slice(&buf).unwrap();
        assert!(resp.error.is_none());
        assert_eq!(resp.id, crate::RequestId::Number(1));

        let tools = resp
            .result
            .expect("result present")
            .get("tools")
            .and_then(|t| t.as_array())
            .expect("tools array");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].get("name").and_then(|n| n.as_str()), Some("echo"));
    }
}
