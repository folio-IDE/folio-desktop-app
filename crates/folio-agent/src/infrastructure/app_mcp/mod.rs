//! Built-in Folio App MCP server and GPUI UI control bridge.
//!
//! Exposes Folio's live workspace, open buffers, diagnostics, Typst/Preview rendering,
//! PDF Studio export, Git operations, and UI navigation over a local Streamable HTTP MCP
//! endpoint (`http://127.0.0.1:<port>/mcp`) as well as directly to built-in Folio AI.

pub mod server;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::mpsc as std_mpsc;
use tokio::sync::{mpsc as tokio_mpsc, oneshot};

pub use server::{AppMcpServerHandle, start_app_mcp_server};

/// Typed command sent from an AI agent (via MCP or Folio AI) to `FolioShell`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppControlCommand {
    /// Returns active project root, name, engine, branch, and current UI mode.
    GetWorkspaceInfo,
    /// Lists workspace document and asset files (optionally filtered by substring).
    ListWorkspaceFiles {
        /// Optional case-insensitive path filter.
        filter: Option<String>,
    },
    /// Lists all open editor tabs and active pane/document state.
    GetOpenTabs,
    /// Returns the active document path, dirty flag, and live buffer text.
    GetActiveDocument,
    /// Opens a file in the editor, optionally jumping to a 1-based line and switching to Editor view.
    OpenFile {
        /// Workspace-relative or absolute file path.
        path: String,
        /// Optional 1-based line number to scroll/focus.
        line: Option<usize>,
        /// Whether to switch the shell into Editor view (`true` by default).
        switch_to_editor: Option<bool>,
    },
    /// Switches the main Folio view (`"chat"`, `"editor"`, `"projects"`, `"styles"`, `"agents"`, `"settings"`).
    SwitchView {
        /// Target view identifier.
        mode: String,
    },
    /// Applies a targeted search-and-replace edit on an open buffer (or workspace file).
    EditBuffer {
        /// Workspace-relative file path.
        path: String,
        /// Exact text to replace.
        old_text: String,
        /// Replacement text.
        new_text: String,
    },
    /// Returns unified LSP + Folio Analyzer diagnostics (optionally filtered by file path).
    GetDiagnostics {
        /// Optional workspace-relative path filter.
        path: Option<String>,
    },
    /// Triggers document compilation / preview refresh and optionally returns a rendered PNG page.
    CompileAndPreview {
        /// Optional 1-based page number to rasterize and return as an MCP image.
        page: Option<usize>,
    },
    /// Exports the workspace PDF via Folio's PDF Studio / Typst pipeline.
    ExportPdf {
        /// Optional output path (relative to workspace root or absolute).
        output_path: Option<String>,
    },
    /// Returns current Git branch, ahead/behind counts, and working tree status.
    GitStatus,
    /// Returns Git working tree diff (optionally scoped to one file).
    GitDiff {
        /// Optional workspace-relative path filter.
        path: Option<String>,
    },
    /// Switches to (or creates and checks out) a Git branch and updates Folio's UI.
    GitCheckoutBranch {
        /// Branch name to check out or create.
        branch: String,
        /// Create the branch if it does not exist.
        create: Option<bool>,
    },
    /// Lists installed UI themes and available fonts.
    ListThemesAndFonts,
    /// Applies an installed UI theme by name/ID.
    SetTheme {
        /// Theme name or identifier.
        theme_name: String,
    },
    /// Returns Folio's architecture guide (Typst & Pandoc only) and live app configuration.
    GetAppGuide {
        /// Optional topic (`"overview"`, `"typst"`, `"pandoc"`, `"settings"`, `"lsp"`, `"pdf"`).
        topic: Option<String>,
    },
    /// Runs a shell command in the active workspace directory and returns stdout/stderr/exit code.
    RunInTerminal {
        /// Command string to execute.
        command: String,
    },
}

/// Result returned by `FolioShell` for an [`AppControlCommand`].
#[derive(Debug, Clone)]
pub enum AppControlResult {
    /// Plain text response.
    Text(String),
    /// Structured JSON payload.
    Json(Value),
    /// Rendered image (e.g., Preview / PDF page) with an accompanying text caption.
    Image {
        /// MIME type (e.g. `"image/png"`).
        mime_type: String,
        /// Base64-encoded image bytes.
        base64_data: String,
        /// Human-readable caption/metadata.
        caption: String,
    },
}

/// Envelope queued on the GPUI main-thread bridge.
#[derive(Debug)]
pub struct AppControlEnvelope {
    /// Requested command.
    pub command: AppControlCommand,
    /// Oneshot reply channel back to the caller.
    pub reply: oneshot::Sender<Result<AppControlResult, String>>,
}

/// Cloneable handle used by both the HTTP MCP server and Folio AI to control Folio.
#[derive(Clone, Debug)]
pub struct AppControlBridge {
    tx: tokio_mpsc::UnboundedSender<AppControlEnvelope>,
}

impl AppControlBridge {
    /// Creates a new bridge and its receiver for `FolioShell`.
    #[must_use]
    pub fn channel() -> (Self, tokio_mpsc::UnboundedReceiver<AppControlEnvelope>) {
        let (tx, rx) = tokio_mpsc::unbounded_channel();
        (Self { tx }, rx)
    }

    /// Sends a command asynchronously and awaits the GPUI main thread's response.
    ///
    /// # Errors
    /// Returns an error if the Folio UI bridge has shut down or the command fails.
    pub async fn call(&self, command: AppControlCommand) -> Result<AppControlResult, String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(AppControlEnvelope {
                command,
                reply: reply_tx,
            })
            .map_err(|_| "Folio UI control bridge is closed.".to_owned())?;
        reply_rx
            .await
            .map_err(|_| "Folio UI dropped the control request.".to_owned())?
    }

    /// Sends a command from a synchronous/blocking thread (e.g., Folio AI's tool runner).
    ///
    /// # Errors
    /// Returns an error if the Folio UI bridge has shut down or times out.
    pub fn call_blocking(&self, command: AppControlCommand) -> Result<AppControlResult, String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(AppControlEnvelope {
                command,
                reply: reply_tx,
            })
            .map_err(|_| "Folio UI control bridge is closed.".to_owned())?;
        let (std_tx, std_rx) = std_mpsc::channel();
        std::thread::spawn(move || {
            let res = reply_rx.blocking_recv();
            let _ = std_tx.send(res);
        });
        std_rx
            .recv_timeout(std::time::Duration::from_secs(30))
            .map_err(|_| "Timed out waiting for Folio UI control response.".to_owned())?
            .map_err(|_| "Folio UI dropped the control request.".to_owned())?
    }
}
