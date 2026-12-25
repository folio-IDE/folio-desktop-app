//! Streamable HTTP MCP server (`127.0.0.1:<port>/mcp`) backed by `rmcp` and [`AppControlBridge`].

use std::borrow::Cow;
use std::net::SocketAddr;
use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock,
    GetPromptRequestParams, GetPromptResponse, GetPromptResult, Implementation,
    ListPromptsResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams, Prompt,
    PromptMessage, ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, Role, ServerCapabilities, ServerConfig,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ErrorData, ServerHandler};
use serde_json::{Map, Value, json};

use super::{AppControlBridge, AppControlCommand, AppControlResult};

const FOLIO_MCP_INSTRUCTIONS: &str = "Built-in Folio Docs-as-Code IDE control server. Folio specializes exclusively in Typst and Pandoc (Markdown + {=typst}, Dual markdown/ + typst/, and Hybrid). All visual styling belongs in a single `templates/style.typ` file; project manifests live in `.folio/config.toml` and `.folio/pdf.toml`. Use `folio_get_app_guide` to inspect Folio configuration and setup guides, `folio_compile_and_preview` (with `page`) to visually inspect rendered PNG pages, and `folio_*` tools to control the IDE.";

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

/// `rmcp` [`ServerHandler`] exposing Folio's built-in tools, resources, and prompts.
#[derive(Clone)]
struct FolioAppMcpServer {
    bridge: AppControlBridge,
}

impl FolioAppMcpServer {
    fn new(bridge: AppControlBridge) -> Self {
        Self { bridge }
    }
}

impl ServerHandler for FolioAppMcpServer {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        );
        info.server_info = Implementation::new("folio-app", env!("CARGO_PKG_VERSION"));
        info.instructions = Some(FOLIO_MCP_INSTRUCTIONS.to_owned());
        info
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        let tools = mcp_tool_schemas()
            .into_iter()
            .filter_map(|schema| {
                let name = schema.get("name")?.as_str()?.to_owned();
                let description = schema
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let input_obj = schema
                    .get("inputSchema")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_else(Map::new);
                Some(rmcp::model::Tool::new(
                    Cow::Owned(name),
                    Cow::Owned(description),
                    Arc::new(input_obj),
                ))
            })
            .collect();
        std::future::ready(Ok(ListToolsResult::with_all_items(tools)))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let args = Value::Object(request.arguments.unwrap_or_default());
        let cmd = parse_tool_command(&request.name, &args)
            .map_err(|err| ErrorData::invalid_params(err, None))?;
        let result = match self.bridge.call(cmd).await {
            Ok(res) => format_tool_result(res),
            Err(err) => CallToolResult::error(vec![ContentBlock::text(err)]),
        };
        Ok(result.into())
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        let resources = mcp_resources_list()
            .into_iter()
            .map(|(uri, name, desc)| {
                Resource::new(uri, name)
                    .with_description(desc)
                    .with_mime_type("application/json")
            })
            .collect();
        std::future::ready(Ok(ListResourcesResult::with_all_items(resources)))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let text = read_mcp_resource(&request.uri, &self.bridge)
            .await
            .map_err(|err| ErrorData::invalid_params(err, None))?;
        let contents = ResourceContents::text(text, request.uri).with_mime_type("application/json");
        Ok(ReadResourceResult::new(vec![contents]).into())
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListPromptsResult, ErrorData>> + Send + '_ {
        let prompts = mcp_prompts_list()
            .into_iter()
            .map(|(name, desc)| Prompt::new(name, Some(desc), None))
            .collect();
        std::future::ready(Ok(ListPromptsResult::with_all_items(prompts)))
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<GetPromptResponse, ErrorData>> + Send + '_ {
        let res = match get_mcp_prompt(&request.name) {
            Some(text) => {
                let result = GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)])
                    .with_description(request.name);
                Ok(result.into())
            }
            None => Err(ErrorData::invalid_params(
                format!("Unknown prompt: {}", request.name),
                None,
            )),
        };
        std::future::ready(res)
    }
}

/// Starts the local `rmcp` Streamable HTTP MCP server on an ephemeral loopback port.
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
                let Ok(listener) = tokio::net::TcpListener::from_std(std_listener) else {
                    return;
                };
                let service = StreamableHttpService::new(
                    move || Ok(FolioAppMcpServer::new(bridge_clone.clone())),
                    Arc::new(LocalSessionManager::default()),
                    StreamableHttpServerConfig::default(),
                );
                let router = axum::Router::new().route_service("/mcp", service);
                let _ = axum::serve(listener, router).await;
            });
        })?;

    Ok(AppMcpServerHandle { port, url, bridge })
}

fn format_tool_result(res: AppControlResult) -> CallToolResult {
    match res {
        AppControlResult::Text(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
        AppControlResult::Json(val) => {
            let text = serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string());
            CallToolResult::success(vec![ContentBlock::text(text)])
        }
        AppControlResult::Image {
            mime_type,
            base64_data,
            caption,
        } => CallToolResult::success(vec![
            ContentBlock::text(caption),
            ContentBlock::image(base64_data, mime_type),
        ]),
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

fn mcp_resources_list() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "folio://workspace/info",
            "Active Workspace Info",
            "Current project root, engine, Git branch, and UI mode.",
        ),
        (
            "folio://workspace/files",
            "Workspace File Tree",
            "List of documents and assets in the active Folio project.",
        ),
        (
            "folio://editor/active",
            "Active Editor Buffer",
            "Path, dirty state, and live contents of the currently focused document.",
        ),
        (
            "folio://diagnostics",
            "Live Diagnostics",
            "Unified LSP and Folio Analyzer diagnostics across the workspace.",
        ),
        (
            "folio://app/guide",
            "Folio Architecture & Settings Guide",
            "Folio Typst/Pandoc guide and live IDE settings (themes, fonts, LSPs, engines).",
        ),
    ]
}

fn mcp_prompts_list() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "audit-document-layout",
            "Compile the active Folio document, inspect diagnostics, and visually check page 1 of the preview.",
        ),
        (
            "fix-diagnostics",
            "Read live LSP and Folio Analyzer diagnostics and fix all errors in the workspace.",
        ),
        (
            "inspect-preview-visual",
            "Render the current document preview as PNG and verify typography, margins, tables, and figures.",
        ),
    ]
}

fn get_mcp_prompt(name: &str) -> Option<&'static str> {
    match name {
        "audit-document-layout" => Some(
            "Use `folio_get_workspace_info`, `folio_get_diagnostics`, and `folio_compile_and_preview(page: 1)` to audit the current document layout and report any visual or compiler issues.",
        ),
        "fix-diagnostics" => Some(
            "Call `folio_get_diagnostics` to list all active errors and warnings, inspect the relevant files, and fix them cleanly while preserving Folio's single-file design rules.",
        ),
        "inspect-preview-visual" => Some(
            "Call `folio_compile_and_preview(page: 1)` to inspect the rendered page image and verify there are no clipped tables, overlapping elements, or broken images.",
        ),
        _ => None,
    }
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
    async fn rmcp_server_exposes_info_tools_resources_and_prompts() {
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

        let server = FolioAppMcpServer::new(bridge.clone());
        let info = server.get_info();
        assert_eq!(info.server_info.name, "folio-app");
        assert!(info.capabilities.tools.is_some());
        assert!(info.capabilities.resources.is_some());
        assert!(info.capabilities.prompts.is_some());

        let handle = start_app_mcp_server(bridge).unwrap_or_else(|e| panic!("bind mcp: {e}"));
        assert!(handle.url.starts_with("http://127.0.0.1:"));
        assert!(handle.url.ends_with("/mcp"));

        let res = handle
            .bridge
            .call(AppControlCommand::GetWorkspaceInfo)
            .await
            .unwrap_or_else(|e| panic!("bridge call: {e}"));
        match res {
            AppControlResult::Json(v) => assert_eq!(v["name"], "demo"),
            _ => panic!("unexpected result"),
        }
    }
}
