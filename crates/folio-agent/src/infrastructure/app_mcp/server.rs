//! Streamable HTTP MCP server (`127.0.0.1:<port>/mcp`) backed by [`AppControlBridge`].

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use super::{AppControlBridge, AppControlCommand, AppControlResult};

const MCP_PROTOCOL_VERSION: &str = "2025-03-26";

/// Running local HTTP MCP server handle.
#[derive(Debug, Clone)]
pub struct AppMcpServerHandle {
    /// Bound loopback port.
    pub port: u16,
    /// Full Streamable HTTP endpoint URL (`http://127.0.0.1:<port>/mcp`).
    pub url: String,
    /// Bridge handle for invoking UI control commands directly from Rust.
    pub bridge: AppControlBridge,
}

/// Starts the local Streamable HTTP MCP server on an ephemeral loopback port.
///
/// # Errors
/// Returns an error if binding the local TCP listener fails.
pub fn start_app_mcp_server(
    bridge: AppControlBridge,
) -> Result<AppMcpServerHandle, std::io::Error> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr: SocketAddr = std_listener.local_addr()?;
    let port = addr.port();
    let url = format!("http://127.0.0.1:{port}/mcp");
    let bridge_clone = bridge.clone();

    std::thread::Builder::new()
        .name("folio-app-mcp".to_owned())
        .spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async move {
                let Ok(listener) = TcpListener::from_std(std_listener) else {
                    return;
                };
                loop {
                    let Ok((stream, _)) = listener.accept().await else {
                        break;
                    };
                    let b = bridge_clone.clone();
                    tokio::spawn(async move {
                        let _ = handle_http_connection(stream, b).await;
                    });
                }
            });
        })?;

    Ok(AppMcpServerHandle { port, url, bridge })
}

async fn handle_http_connection(
    mut stream: TcpStream,
    bridge: AppControlBridge,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(&mut stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).await? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return write_http_response(&mut stream, 400, "Bad Request", "text/plain", b"Bad Request")
            .await;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or(parts[1]);

    let mut content_length: usize = 0;
    loop {
        let mut header_line = String::new();
        if reader.read_line(&mut header_line).await? == 0 {
            break;
        }
        let trimmed = header_line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).await?;
    }

    if path != "/mcp" {
        return write_http_response(&mut stream, 404, "Not Found", "text/plain", b"Not Found")
            .await;
    }

    if method == "OPTIONS" {
        return write_http_response(&mut stream, 204, "No Content", "text/plain", b"").await;
    }
    if method == "DELETE" {
        return write_http_response(&mut stream, 200, "OK", "application/json", b"{}").await;
    }
    if method == "GET" {
        return write_sse_keepalive(&mut stream).await;
    }
    if method != "POST" {
        return write_http_response(
            &mut stream,
            405,
            "Method Not Allowed",
            "text/plain",
            b"Method Not Allowed",
        )
        .await;
    }

    let Ok(req_val) = serde_json::from_slice::<Value>(&body) else {
        let err = jsonrpc_error(&Value::Null, -32700, "Parse error");
        let bytes = serde_json::to_vec(&err).unwrap_or_default();
        return write_http_response(&mut stream, 400, "Bad Request", "application/json", &bytes)
            .await;
    };

    let id = req_val.get("id").cloned();
    let Some(rpc_method) = req_val.get("method").and_then(Value::as_str) else {
        let err = jsonrpc_error(&id.unwrap_or(Value::Null), -32600, "Invalid Request");
        let bytes = serde_json::to_vec(&err).unwrap_or_default();
        return write_http_response(&mut stream, 400, "Bad Request", "application/json", &bytes)
            .await;
    };

    // JSON-RPC notifications have no `id` and expect 202 Accepted.
    if id.is_none() || rpc_method.starts_with("notifications/") {
        return write_http_response(&mut stream, 202, "Accepted", "application/json", b"").await;
    }

    let req_id = id.unwrap_or(Value::Null);
    let params = req_val.get("params").cloned().unwrap_or(Value::Null);
    let response = dispatch_mcp_rpc(&req_id, rpc_method, &params, &bridge).await;
    let bytes = serde_json::to_vec(&response).unwrap_or_default();
    write_http_response(&mut stream, 200, "OK", "application/json", &bytes).await
}

async fn write_sse_keepalive(stream: &mut TcpStream) -> std::io::Result<()> {
    let headers = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nAccess-Control-Allow-Origin: *\r\n\r\n";
    stream.write_all(headers.as_bytes()).await?;
    stream.flush().await?;
    loop {
        tokio::time::sleep(Duration::from_secs(20)).await;
        if stream.write_all(b": keepalive\n\n").await.is_err() {
            break;
        }
        let _ = stream.flush().await;
    }
    Ok(())
}

async fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, DELETE, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Accept, Mcp-Session-Id\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(headers.as_bytes()).await?;
    if !body.is_empty() {
        stream.write_all(body).await?;
    }
    stream.flush().await
}

/// Handles a single MCP JSON-RPC request against [`AppControlBridge`].
pub async fn dispatch_mcp_rpc(
    id: &Value,
    method: &str,
    params: &Value,
    bridge: &AppControlBridge,
) -> Value {
    match method {
        "initialize" => jsonrpc_ok(
            id,
            &json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false },
                    "prompts": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "folio-app",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "instructions": "Built-in Folio Docs-as-Code IDE control server. Folio specializes exclusively in Typst and Pandoc (Markdown + {=typst}, Dual markdown/ + typst/, and Hybrid). All visual styling belongs in a single `templates/style.typ` file; project manifests live in `.folio/config.toml` and `.folio/pdf.toml`. Use `folio_get_app_guide` to inspect Folio configuration and setup guides, `folio_compile_and_preview` (with `page`) to visually inspect rendered PNG pages, and `folio_*` tools to control the IDE."
            }),
        ),
        "ping" => jsonrpc_ok(id, &json!({})),
        "tools/list" => jsonrpc_ok(id, &json!({ "tools": mcp_tool_schemas() })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match parse_tool_command(name, &args) {
                Ok(cmd) => match bridge.call(cmd).await {
                    Ok(res) => jsonrpc_ok(id, &format_tool_result(res)),
                    Err(err) => jsonrpc_ok(
                        id,
                        &json!({
                            "content": [{ "type": "text", "text": err }],
                            "isError": true
                        }),
                    ),
                },
                Err(err) => jsonrpc_error(id, -32602, &err),
            }
        }
        "resources/list" => jsonrpc_ok(id, &json!({ "resources": mcp_resources_list() })),
        "resources/read" => {
            let uri = params
                .get("uri")
                .and_then(Value::as_str)
                .unwrap_or_default();
            match read_mcp_resource(uri, bridge).await {
                Ok(text) => jsonrpc_ok(
                    id,
                    &json!({
                        "contents": [{
                            "uri": uri,
                            "mimeType": "application/json",
                            "text": text
                        }]
                    }),
                ),
                Err(err) => jsonrpc_error(id, -32602, &err),
            }
        }
        "prompts/list" => jsonrpc_ok(id, &json!({ "prompts": mcp_prompts_list() })),
        "prompts/get" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            match get_mcp_prompt(name) {
                Some(prompt) => jsonrpc_ok(id, &prompt),
                None => jsonrpc_error(id, -32602, &format!("Unknown prompt: {name}")),
            }
        }
        _ => jsonrpc_error(id, -32601, &format!("Method not found: {method}")),
    }
}

fn jsonrpc_ok(id: &Value, result: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn jsonrpc_error(id: &Value, code: i32, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

fn format_tool_result(res: AppControlResult) -> Value {
    match res {
        AppControlResult::Text(text) => json!({
            "content": [{ "type": "text", "text": text }],
            "isError": false
        }),
        AppControlResult::Json(val) => json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string())
            }],
            "isError": false
        }),
        AppControlResult::Image {
            mime_type,
            base64_data,
            caption,
        } => json!({
            "content": [
                { "type": "text", "text": caption },
                { "type": "image", "data": base64_data, "mimeType": mime_type }
            ],
            "isError": false
        }),
    }
}

/// Parses an MCP tool name and JSON arguments into an [`AppControlCommand`].
///
/// # Errors
/// Returns an error if the tool name is unknown or required arguments are missing.
pub fn parse_tool_command(name: &str, args: &Value) -> Result<AppControlCommand, String> {
    let opt_str = |k: &str| args.get(k).and_then(Value::as_str).map(str::to_owned);
    let req_str = |k: &str| {
        args.get(k)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("Missing required argument '{k}'"))
    };
    let opt_usize = |k: &str| {
        args.get(k)
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
    };
    let opt_bool = |k: &str| args.get(k).and_then(Value::as_bool);

    match name {
        "folio_get_workspace_info" => Ok(AppControlCommand::GetWorkspaceInfo),
        "folio_list_workspace_files" => Ok(AppControlCommand::ListWorkspaceFiles {
            filter: opt_str("filter"),
        }),
        "folio_get_open_tabs" => Ok(AppControlCommand::GetOpenTabs),
        "folio_get_active_document" => Ok(AppControlCommand::GetActiveDocument),
        "folio_open_file" => Ok(AppControlCommand::OpenFile {
            path: req_str("path")?,
            line: opt_usize("line"),
            switch_to_editor: opt_bool("switch_to_editor"),
        }),
        "folio_switch_view" => Ok(AppControlCommand::SwitchView {
            mode: req_str("mode")?,
        }),
        "folio_edit_buffer" => Ok(AppControlCommand::EditBuffer {
            path: req_str("path")?,
            old_text: req_str("old_text")?,
            new_text: req_str("new_text")?,
        }),
        "folio_get_diagnostics" => Ok(AppControlCommand::GetDiagnostics {
            path: opt_str("path"),
        }),
        "folio_compile_and_preview" => Ok(AppControlCommand::CompileAndPreview {
            page: opt_usize("page"),
        }),
        "folio_export_pdf" => Ok(AppControlCommand::ExportPdf {
            output_path: opt_str("output_path"),
        }),
        "folio_git_status" => Ok(AppControlCommand::GitStatus),
        "folio_git_diff" => Ok(AppControlCommand::GitDiff {
            path: opt_str("path"),
        }),
        "folio_git_checkout_branch" => Ok(AppControlCommand::GitCheckoutBranch {
            branch: req_str("branch")?,
            create: opt_bool("create"),
        }),
        "folio_list_themes_and_fonts" => Ok(AppControlCommand::ListThemesAndFonts),
        "folio_set_theme" => Ok(AppControlCommand::SetTheme {
            theme_name: req_str("theme_name")?,
        }),
        "folio_get_app_guide" => Ok(AppControlCommand::GetAppGuide {
            topic: opt_str("topic"),
        }),
        "folio_run_in_terminal" => Ok(AppControlCommand::RunInTerminal {
            command: req_str("command")?,
        }),
        _ => Err(format!("Unknown Folio tool: {name}")),
    }
}

async fn read_mcp_resource(uri: &str, bridge: &AppControlBridge) -> Result<String, String> {
    let cmd = match uri {
        "folio://workspace/info" => AppControlCommand::GetWorkspaceInfo,
        "folio://workspace/files" => AppControlCommand::ListWorkspaceFiles { filter: None },
        "folio://editor/active" => AppControlCommand::GetActiveDocument,
        "folio://diagnostics" => AppControlCommand::GetDiagnostics { path: None },
        "folio://app/guide" => AppControlCommand::GetAppGuide { topic: None },
        _ => return Err(format!("Unknown resource URI: {uri}")),
    };
    match bridge.call(cmd).await? {
        AppControlResult::Text(t) => Ok(t),
        AppControlResult::Json(v) => {
            Ok(serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string()))
        }
        AppControlResult::Image { caption, .. } => Ok(caption),
    }
}

fn mcp_resources_list() -> Vec<Value> {
    vec![
        json!({
            "uri": "folio://workspace/info",
            "name": "Active Workspace Info",
            "description": "Current project root, engine, Git branch, and UI mode.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "folio://workspace/files",
            "name": "Workspace File Tree",
            "description": "List of documents and assets in the active Folio project.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "folio://editor/active",
            "name": "Active Editor Buffer",
            "description": "Path, dirty state, and live contents of the currently focused document.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "folio://diagnostics",
            "name": "Live Diagnostics",
            "description": "Unified LSP and Folio Analyzer diagnostics across the workspace.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "folio://app/guide",
            "name": "Folio Architecture & Settings Guide",
            "description": "Folio Typst/Pandoc guide and live IDE settings (themes, fonts, LSPs, engines).",
            "mimeType": "application/json"
        }),
    ]
}

fn mcp_prompts_list() -> Vec<Value> {
    vec![
        json!({
            "name": "audit-document-layout",
            "description": "Compile the active Folio document, inspect diagnostics, and visually check page 1 of the preview."
        }),
        json!({
            "name": "fix-diagnostics",
            "description": "Read live LSP and Folio Analyzer diagnostics and fix all errors in the workspace."
        }),
        json!({
            "name": "inspect-preview-visual",
            "description": "Render the current document preview as PNG and verify typography, margins, tables, and figures."
        }),
    ]
}

fn get_mcp_prompt(name: &str) -> Option<Value> {
    let text = match name {
        "audit-document-layout" => {
            "Use `folio_get_workspace_info`, `folio_get_diagnostics`, and `folio_compile_and_preview(page: 1)` to audit the current document layout and report any visual or compiler issues."
        }
        "fix-diagnostics" => {
            "Call `folio_get_diagnostics` to list all active errors and warnings, inspect the relevant files, and fix them cleanly while preserving Folio's single-file design rules."
        }
        "inspect-preview-visual" => {
            "Call `folio_compile_and_preview(page: 1)` to inspect the rendered page image and verify there are no clipped tables, overlapping elements, or broken images."
        }
        _ => return None,
    };
    Some(json!({
        "description": name,
        "messages": [{
            "role": "user",
            "content": { "type": "text", "text": text }
        }]
    }))
}

/// Returns JSON Schema definitions for all built-in Folio App MCP tools.
#[must_use]
pub fn mcp_tool_schemas() -> Vec<Value> {
    vec![
        tool_def("folio_get_workspace_info", "Get active Folio project root, engine, Git branch, and current UI mode.", &json!({ "type": "object", "properties": {} })),
        tool_def("folio_list_workspace_files", "List workspace documents and assets.", &json!({ "type": "object", "properties": { "filter": { "type": "string", "description": "Optional case-insensitive path substring filter" } } })),
        tool_def("folio_get_open_tabs", "List all open editor tabs, active document, and unsaved dirty flags.", &json!({ "type": "object", "properties": {} })),
        tool_def("folio_get_active_document", "Read the currently focused editor buffer including unsaved changes.", &json!({ "type": "object", "properties": {} })),
        tool_def("folio_open_file", "Open a workspace file in the Folio editor.", &json!({ "type": "object", "properties": { "path": { "type": "string" }, "line": { "type": "integer" }, "switch_to_editor": { "type": "boolean" } }, "required": ["path"] })),
        tool_def("folio_switch_view", "Switch Folio UI view: chat, editor, projects, styles, agents, or settings.", &json!({ "type": "object", "properties": { "mode": { "type": "string" } }, "required": ["mode"] })),
        tool_def("folio_edit_buffer", "Perform an exact text replacement in an open buffer (or disk file) and refresh preview.", &json!({ "type": "object", "properties": { "path": { "type": "string" }, "old_text": { "type": "string" }, "new_text": { "type": "string" } }, "required": ["path", "old_text", "new_text"] })),
        tool_def("folio_get_diagnostics", "Get unified LSP and Folio Analyzer diagnostics.", &json!({ "type": "object", "properties": { "path": { "type": "string" } } })),
        tool_def("folio_compile_and_preview", "Compile the project and optionally rasterize a 1-based page as a PNG image for visual inspection.", &json!({ "type": "object", "properties": { "page": { "type": "integer", "description": "1-based page number to return as PNG" } } })),
        tool_def("folio_export_pdf", "Export the project PDF.", &json!({ "type": "object", "properties": { "output_path": { "type": "string" } } })),
        tool_def("folio_git_status", "Get current Git branch and working tree file statuses.", &json!({ "type": "object", "properties": {} })),
        tool_def("folio_git_diff", "Get Git working tree diff.", &json!({ "type": "object", "properties": { "path": { "type": "string" } } })),
        tool_def("folio_git_checkout_branch", "Checkout or create a Git branch in the active project.", &json!({ "type": "object", "properties": { "branch": { "type": "string" }, "create": { "type": "boolean" } }, "required": ["branch"] })),
        tool_def("folio_list_themes_and_fonts", "List installed Folio UI themes and available font families.", &json!({ "type": "object", "properties": {} })),
        tool_def("folio_set_theme", "Apply an installed Folio UI theme by name.", &json!({ "type": "object", "properties": { "theme_name": { "type": "string" } }, "required": ["theme_name"] })),
        tool_def("folio_get_app_guide", "Get Folio IDE documentation (Typst & Pandoc specialization) and live settings/LSP/font configuration.", &json!({ "type": "object", "properties": { "topic": { "type": "string", "description": "Optional topic: overview, typst, pandoc, settings, lsp, or pdf" } } })),
        tool_def("folio_run_in_terminal", "Run a command in the active workspace directory and return output.", &json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })),
    ]
}

fn tool_def(name: &str, description: &str, input_schema: &Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mcp_server_handles_initialize_tools_list_and_call() {
        let (bridge, mut rx) = AppControlBridge::channel();
        tokio::spawn(async move {
            while let Some(env) = rx.recv().await {
                let res = match env.command {
                    AppControlCommand::GetWorkspaceInfo => {
                        Ok(AppControlResult::Json(json!({ "name": "demo" })))
                    }
                    _ => Err("unused".to_owned()),
                };
                let _ = env.reply.send(res);
            }
        });

        let init = dispatch_mcp_rpc(&json!(1), "initialize", &Value::Null, &bridge).await;
        assert_eq!(init["result"]["serverInfo"]["name"], "folio-app");

        let list = dispatch_mcp_rpc(&json!(2), "tools/list", &Value::Null, &bridge).await;
        let Some(tools) = list["result"]["tools"].as_array() else {
            panic!("tools array missing");
        };
        assert!(tools.iter().any(|t| t["name"] == "folio_compile_and_preview"));

        let call = dispatch_mcp_rpc(
            &json!(3),
            "tools/call",
            &json!({ "name": "folio_get_workspace_info", "arguments": {} }),
            &bridge,
        )
        .await;
        assert_eq!(call["result"]["isError"], false);
        let text = call["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains("demo"));
    }
}
