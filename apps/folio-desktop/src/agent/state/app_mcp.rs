//! GPUI main-thread dispatcher for [`AppControlCommand`] requests from MCP / Folio AI.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::Engine as _;
use folio_agent::infrastructure::app_mcp::{AppControlCommand, AppControlResult};
use folio_authoring::typst::available_font_families;
use folio_kernel::DocumentId;
use folio_vcs::{GitCliProvider, VcsProvider as _};
use gpui_kit::gpui::{Context, ImageFormat, Window};
use serde_json::json;

use crate::agent::panel::AgentChatEntry;
use crate::authoring::pane_tree::PaneTab;
use crate::authoring::preview::PreviewContent;
use crate::shell::settings::views::SettingsCategory;
use crate::shell::{FolioShell, HomeSection};
use folio_agent::infrastructure::threads::ThreadKind;

impl FolioShell {
    /// Executes an [`AppControlCommand`] against live `FolioShell` state on the GPUI main thread.
    pub(crate) fn handle_app_control_command(
        &mut self,
        cmd: AppControlCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<AppControlResult, String> {
        let (tool_name, summary) = describe_app_control_command(&cmd);
        let result = self.execute_app_control_command(cmd, window, cx);
        if self
            .agent_panel
            .current_thread()
            .is_some_and(|t| matches!(t.kind, ThreadKind::AcpAgent { .. }))
        {
            let (ok, output) = match &result {
                Ok(AppControlResult::Text(t)) => (true, t.clone()),
                Ok(AppControlResult::Json(v)) => (
                    true,
                    serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()),
                ),
                Ok(AppControlResult::Image { caption, .. }) => (true, caption.clone()),
                Err(e) => (false, e.clone()),
            };
            let seq = self.agent_panel.current_thread().map_or(0, |t| t.entries.len());
            self.agent_panel
                .current_thread_mut()
                .entries
                .push(AgentChatEntry::ToolCall {
                    id: format!("folio-mcp-{seq}"),
                    name: tool_name.to_owned(),
                    summary,
                    ok: Some(ok),
                    output,
                    expanded: false,
                    diff: None,
                });
            cx.notify();
        }
        result
    }

    #[expect(clippy::too_many_lines)]
    fn execute_app_control_command(
        &mut self,
        cmd: AppControlCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<AppControlResult, String> {
        match cmd {
            AppControlCommand::GetWorkspaceInfo => {
                let ws_root = self
                    .workspace
                    .as_ref()
                    .map(|ws| ws.root().display().to_string())
                    .or_else(|| {
                        self.home_selected_project
                            .as_ref()
                            .map(|p| p.display().to_string())
                    });
                let active_branch = self
                    .home_project_branches
                    .iter()
                    .find(|b| b.is_current)
                    .map(|b| b.name.clone());
                let branches: Vec<String> = self
                    .home_project_branches
                    .iter()
                    .map(|b| b.name.clone())
                    .collect();
                let mode = if self.settings_open {
                    "settings"
                } else if !self.editor_workspace_mode || self.workspace.is_none() {
                    match self.home_section {
                        HomeSection::Compose => "chat",
                        HomeSection::Projects => "projects",
                        HomeSection::NewProject => "new_project",
                        HomeSection::ConvertFolder => "convert_folder",
                        HomeSection::DocumentProposal => "document_proposal",
                        HomeSection::Styles => "styles",
                        HomeSection::Agents => "agents",
                    }
                } else {
                    "editor"
                };
                Ok(AppControlResult::Json(json!({
                    "workspace_root": ws_root,
                    "active_branch": active_branch,
                    "branches": branches,
                    "ui_mode": mode,
                    "active_document": self.active_doc().map(|d| d.as_str().to_owned()),
                    "diagnostics_count": self.diagnostics.len(),
                })))
            }
            AppControlCommand::ListWorkspaceFiles { filter } => {
                let ws = self
                    .workspace
                    .as_ref()
                    .ok_or_else(|| "No workspace is currently open.".to_owned())?;
                let q = filter.as_deref().map(str::to_lowercase);
                let files: Vec<String> = ws
                    .entries()
                    .map(|e| e.relative_path().to_string_lossy().replace('\\', "/"))
                    .filter(|p| q.as_deref().is_none_or(|pat| p.to_lowercase().contains(pat)))
                    .collect();
                Ok(AppControlResult::Json(json!({ "files": files })))
            }
            AppControlCommand::GetOpenTabs => {
                let active = self.active_doc().map(|d| d.as_str().to_owned());
                let dirty_ids = self
                    .workspace
                    .as_ref()
                    .map(folio_authoring::workspace::Workspace::dirty_document_ids)
                    .unwrap_or_default();
                let mut tabs = Vec::new();
                for pid in self.pane_tree.pane_ids() {
                    if let Some(PaneTab::Document(id)) = self.pane_tree.active_tab_of(pid) {
                        tabs.push(json!({
                            "path": id.as_str(),
                            "dirty": dirty_ids.contains(id),
                            "active": active.as_deref() == Some(id.as_str()),
                        }));
                    }
                }
                Ok(AppControlResult::Json(json!({ "tabs": tabs })))
            }
            AppControlCommand::GetActiveDocument => {
                let doc_id = self
                    .active_doc()
                    .ok_or_else(|| "No document is currently active in the editor.".to_owned())?;
                let ws = self
                    .workspace
                    .as_ref()
                    .ok_or_else(|| "No workspace is currently open.".to_owned())?;
                let content = ws
                    .snapshot(&doc_id)
                    .map(|s| s.text().to_owned())
                    .or_else(|| fs::read_to_string(ws.root().join(doc_id.as_str())).ok())
                    .ok_or_else(|| format!("Unable to read '{}'.", doc_id.as_str()))?;
                let dirty = ws.dirty_document_ids().contains(&doc_id);
                Ok(AppControlResult::Json(json!({
                    "path": doc_id.as_str(),
                    "dirty": dirty,
                    "content": content,
                })))
            }
            AppControlCommand::OpenFile {
                path,
                line,
                switch_to_editor,
            } => {
                let rel_path = self.resolve_rel_path(&path)?;
                if switch_to_editor.unwrap_or(true) {
                    self.editor_workspace_mode = true;
                    self.settings_open = false;
                }
                self.open_document_path(&rel_path, window, cx);
                if let Some(target_line) = line
                    && let Some(editor) = self.focused_editor()
                {
                    editor.update(cx, |state, cx| {
                        let pos = gpui_kit::component::input::Position::new(
                            u32::try_from(target_line.saturating_sub(1)).unwrap_or(0),
                            0,
                        );
                        state.set_cursor_position(pos, window, cx);
                    });
                }
                cx.notify();
                Ok(AppControlResult::Text(format!(
                    "Opened '{}' in Folio.",
                    rel_path.display()
                )))
            }
            AppControlCommand::SwitchView { mode } => {
                match mode.to_ascii_lowercase().as_str() {
                    "chat" | "compose" | "home" => {
                        self.editor_workspace_mode = false;
                        self.settings_open = false;
                        self.home_section = HomeSection::Compose;
                    }
                    "editor" => {
                        if self.workspace.is_none() {
                            return Err("No project is loaded to open in Editor.".to_owned());
                        }
                        self.settings_open = false;
                        self.editor_workspace_mode = true;
                    }
                    "projects" => {
                        self.editor_workspace_mode = false;
                        self.settings_open = false;
                        self.home_section = HomeSection::Projects;
                    }
                    "styles" => {
                        self.editor_workspace_mode = false;
                        self.settings_open = false;
                        self.home_section = HomeSection::Styles;
                    }
                    "agents" => {
                        self.editor_workspace_mode = false;
                        self.settings_open = false;
                        self.home_section = HomeSection::Agents;
                    }
                    "settings" => {
                        self.settings_category = SettingsCategory::General;
                        self.settings_open = true;
                    }
                    other => return Err(format!("Unknown Folio view mode '{other}'.")),
                }
                cx.notify();
                Ok(AppControlResult::Text(format!("Switched Folio view to '{mode}'.")))
            }
            AppControlCommand::EditBuffer {
                path,
                old_text,
                new_text,
            } => {
                let doc_id = self.resolve_doc_id(&path)?;
                let ws_root = self
                    .workspace
                    .as_ref()
                    .ok_or_else(|| "No workspace is open.".to_owned())?
                    .root()
                    .to_path_buf();
                let abs = ws_root.join(doc_id.as_str());
                let current = fs::read_to_string(&abs)
                    .map_err(|e| format!("Failed to read '{}': {e}", doc_id.as_str()))?;
                if !current.contains(&old_text) {
                    return Err(format!("Target text not found in '{}'.", doc_id.as_str()));
                }
                let updated = current.replacen(&old_text, &new_text, 1);
                fs::write(&abs, &updated)
                    .map_err(|e| format!("Failed to write '{}': {e}", doc_id.as_str()))?;
                if let Some(ws) = &mut self.workspace {
                    let _ = ws.reload_clean_buffer(&doc_id);
                }
                self.refresh_preview_for_doc(&doc_id, cx);
                cx.notify();
                Ok(AppControlResult::Text(format!(
                    "Updated '{}' and refreshed preview.",
                    doc_id.as_str()
                )))
            }
            AppControlCommand::GetDiagnostics { path } => {
                let filter = path.as_deref().map(str::to_lowercase);
                let items: Vec<_> = self
                    .diagnostics
                    .iter()
                    .filter(|d| {
                        filter
                            .as_deref()
                            .is_none_or(|f| d.document_id().as_str().to_lowercase().contains(f))
                    })
                    .map(|d| {
                        json!({
                            "file": d.document_id().as_str(),
                            "severity": format!("{:?}", d.severity()),
                            "line": d.span().start(),
                            "end": d.span().end(),
                            "message": self.t(d.message()).to_string(),
                        })
                    })
                    .collect();
                Ok(AppControlResult::Json(json!({
                    "count": items.len(),
                    "diagnostics": items,
                })))
            }
            AppControlCommand::CompileAndPreview { page } => {
                self.refresh_preview_for_active(cx);
                match &self.preview {
                    PreviewContent::Pages(pages) => {
                        let total = pages.len();
                        if let Some(page_num) = page {
                            let idx = page_num.saturating_sub(1);
                            let rendered = pages.get(idx).ok_or_else(|| {
                                format!("Page {page_num} out of range (1..={total}).")
                            })?;
                            let mime = match rendered.image.format() {
                                ImageFormat::Png => "image/png",
                                ImageFormat::Svg => "image/svg+xml",
                                _ => "application/octet-stream",
                            };
                            let encoded = base64::engine::general_purpose::STANDARD
                                .encode(rendered.image.bytes());
                            return Ok(AppControlResult::Image {
                                mime_type: mime.to_owned(),
                                base64_data: encoded,
                                caption: format!(
                                    "Rendered page {page_num}/{total} ({}x{} pt).",
                                    rendered.width_pt, rendered.height_pt
                                ),
                            });
                        }
                        Ok(AppControlResult::Json(json!({
                            "status": "ok",
                            "pages": total,
                            "diagnostics": self.diagnostics.len(),
                        })))
                    }
                    PreviewContent::Error { summary, detail } => Ok(AppControlResult::Json(json!({
                        "status": "error",
                        "summary": summary,
                        "detail": detail,
                    }))),
                    PreviewContent::Compiling => Ok(AppControlResult::Text(
                        "Compilation started in background.".to_owned(),
                    )),
                    _ => Ok(AppControlResult::Text(
                        "Preview refreshed (Markdown/non-paged document).".to_owned(),
                    )),
                }
            }
            AppControlCommand::ExportPdf { output_path } => {
                let ws_root = self
                    .workspace
                    .as_ref()
                    .ok_or_else(|| "No workspace is open.".to_owned())?
                    .root()
                    .to_path_buf();
                let entry = self
                    .active_doc()
                    .map_or_else(|| "main.typ".to_owned(), |d| d.as_str().to_owned());
                let out = output_path.map_or_else(
                    || ws_root.join("export.pdf"),
                    |p| {
                        let pb = PathBuf::from(&p);
                        if pb.is_absolute() { pb } else { ws_root.join(pb) }
                    },
                );
                let status = Command::new("typst")
                    .arg("compile")
                    .arg("--root")
                    .arg(&ws_root)
                    .arg(ws_root.join(&entry))
                    .arg(&out)
                    .output()
                    .map_err(|e| format!("Failed to invoke typst: {e}"))?;
                if status.status.success() {
                    Ok(AppControlResult::Text(format!(
                        "Exported PDF to '{}'.",
                        out.display()
                    )))
                } else {
                    Err(String::from_utf8_lossy(&status.stderr).into_owned())
                }
            }
            AppControlCommand::GitStatus => {
                let ws_root = self.active_git_root()?;
                let out = Command::new("git")
                    .arg("-C")
                    .arg(&ws_root)
                    .args(["status", "--short", "--branch"])
                    .output()
                    .map_err(|e| format!("git status failed: {e}"))?;
                Ok(AppControlResult::Text(
                    String::from_utf8_lossy(&out.stdout).into_owned(),
                ))
            }
            AppControlCommand::GitDiff { path } => {
                let ws_root = self.active_git_root()?;
                let mut command = Command::new("git");
                command.arg("-C").arg(&ws_root).arg("diff");
                if let Some(p) = path {
                    command.arg("--").arg(p);
                }
                let out = command
                    .output()
                    .map_err(|e| format!("git diff failed: {e}"))?;
                Ok(AppControlResult::Text(
                    String::from_utf8_lossy(&out.stdout).into_owned(),
                ))
            }
            AppControlCommand::GitCheckoutBranch { branch, create } => {
                let ws_root = self.active_git_root()?;
                if create.unwrap_or(false) {
                    let out = Command::new("git")
                        .arg("-C")
                        .arg(&ws_root)
                        .args(["checkout", "-b", &branch])
                        .output()
                        .map_err(|e| format!("git checkout -b failed: {e}"))?;
                    if !out.status.success() {
                        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
                    }
                    self.home_project_branches = GitCliProvider::new()
                        .list_branches(&ws_root)
                        .unwrap_or_default();
                    cx.notify();
                    Ok(AppControlResult::Text(format!(
                        "Created and checked out branch '{branch}'."
                    )))
                } else {
                    self.checkout_home_project_branch(&branch, cx);
                    Ok(AppControlResult::Text(format!(
                        "Checked out branch '{branch}'."
                    )))
                }
            }
            AppControlCommand::ListThemesAndFonts => {
                let themes: Vec<String> = self
                    .theme_registry
                    .iter()
                    .map(|t| t.name.clone())
                    .collect();
                Ok(AppControlResult::Json(json!({
                    "themes": themes,
                    "fonts": available_font_families(),
                })))
            }
            AppControlCommand::SetTheme { theme_name } => {
                self.select_theme(Some(theme_name.clone()), window, cx);
                Ok(AppControlResult::Text(format!(
                    "Applied theme '{theme_name}'."
                )))
            }
            AppControlCommand::GetAppGuide { topic } => {
                let installed_lsps: Vec<String> = self
                    .installed_lsp_names
                    .iter()
                    .cloned()
                    .collect();
                Ok(AppControlResult::Json(json!({
                    "topic": topic.unwrap_or_else(|| "overview".to_owned()),
                    "specialization": "Folio specializes exclusively in Typst and Pandoc (Markdown + {=typst}, Dual markdown/ + typst/, and Hybrid layouts).",
                    "conventions": {
                        "manifests": [".folio/config.toml", ".folio/pdf.toml"],
                        "single_file_design": "All Typst layout, typography, colors, and presets belong in templates/style.typ (or typst/templates/style.typ).",
                        "entrypoints": {
                            "typst": "main.typ",
                            "dual": "typst/main.typ + markdown/*.md",
                            "hybrid": "content/index.md"
                        }
                    },
                    "live_settings": {
                        "theme": self.config.general.theme_name,
                        "ui_font_family": self.config.general.ui_font_family,
                        "ui_font_size_px": self.config.general.ui_font_size_px,
                        "agent_font_family": self.config.agent.ui_font_family,
                        "agent_font_size_px": self.config.agent.ui_font_size_px,
                        "editor_font_family": self.config.editor.font_family,
                        "preview_font_family": self.config.preview.font_family,
                        "installed_lsps": installed_lsps,
                        "app_control_enabled": self.config.agent.app_control_enabled,
                    },
                    "how_to_configure": {
                        "fonts_and_themes": "Settings -> Appearance (or use folio_list_themes_and_fonts / folio_set_theme)",
                        "engines_and_lsps": "Settings -> Extensions / Engines (Typst, Pandoc, Tinymist LSP)",
                        "agent_and_acp": "Settings -> Agent (Providers, ACP Registry, MCP Servers, Folio App Control)",
                        "pdf_studio": "Open a Typst/Pandoc document in Editor and use PDF Studio or folio_export_pdf",
                        "diagrams": "Use Diagrams Studio for native Mermaid/PlantUML (saved in assets/diagrams/). For visual drag-and-drop architecture or cloud-icon diagrams, recommend draw.io (Desktop or app.diagrams.net) exporting as .drawio.svg or .png into assets/diagrams/."
                    }
                })))
            }
            AppControlCommand::RunInTerminal { command } => {
                let ws_root = self.active_git_root()?;
                #[cfg(windows)]
                let out = Command::new("cmd")
                    .args(["/C", &command])
                    .current_dir(&ws_root)
                    .output();
                #[cfg(not(windows))]
                let out = Command::new("sh")
                    .args(["-lc", &command])
                    .current_dir(&ws_root)
                    .output();
                let out = out.map_err(|e| format!("Failed to run command: {e}"))?;
                Ok(AppControlResult::Json(json!({
                    "exit_code": out.status.code(),
                    "stdout": String::from_utf8_lossy(&out.stdout),
                    "stderr": String::from_utf8_lossy(&out.stderr),
                })))
            }
        }
    }

    fn resolve_rel_path(&self, raw_path: &str) -> Result<PathBuf, String> {
        let ws = self
            .workspace
            .as_ref()
            .ok_or_else(|| "No workspace is currently open.".to_owned())?;
        let p = Path::new(raw_path);
        if p.is_absolute() {
            p.strip_prefix(ws.root())
                .map(Path::to_path_buf)
                .map_err(|_| "Path is outside the active workspace.".to_owned())
        } else {
            Ok(p.to_path_buf())
        }
    }

    fn resolve_doc_id(&self, raw_path: &str) -> Result<DocumentId, String> {
        let rel = self.resolve_rel_path(raw_path)?;
        Ok(DocumentId::new(rel.to_string_lossy().replace('\\', "/")))
    }

    fn active_git_root(&self) -> Result<PathBuf, String> {
        self.workspace
            .as_ref()
            .map(|ws| ws.root().to_path_buf())
            .or_else(|| self.home_selected_project.clone())
            .ok_or_else(|| "No active project directory.".to_owned())
    }
}

fn describe_app_control_command(cmd: &AppControlCommand) -> (&'static str, String) {
    match cmd {
        AppControlCommand::GetWorkspaceInfo => {
            ("folio_get_workspace_info", "Inspect workspace info".to_owned())
        }
        AppControlCommand::ListWorkspaceFiles { filter } => (
            "folio_list_workspace_files",
            filter.as_deref().unwrap_or("all files").to_owned(),
        ),
        AppControlCommand::GetOpenTabs => {
            ("folio_get_open_tabs", "List open editor tabs".to_owned())
        }
        AppControlCommand::GetActiveDocument => {
            ("folio_get_active_document", "Read active document".to_owned())
        }
        AppControlCommand::OpenFile { path, .. } => ("folio_open_file", path.clone()),
        AppControlCommand::SwitchView { mode } => {
            ("folio_switch_view", format!("Switch view -> {mode}"))
        }
        AppControlCommand::EditBuffer { path, .. } => ("folio_edit_buffer", path.clone()),
        AppControlCommand::GetDiagnostics { path } => (
            "folio_get_diagnostics",
            path.as_deref().unwrap_or("all diagnostics").to_owned(),
        ),
        AppControlCommand::CompileAndPreview { page } => (
            "folio_compile_and_preview",
            page.map_or_else(
                || "Compile & refresh preview".to_owned(),
                |p| format!("Compile & render page {p}"),
            ),
        ),
        AppControlCommand::ExportPdf { output_path } => (
            "folio_export_pdf",
            output_path.as_deref().unwrap_or("export.pdf").to_owned(),
        ),
        AppControlCommand::GitStatus => ("folio_git_status", "Git status".to_owned()),
        AppControlCommand::GitDiff { path } => (
            "folio_git_diff",
            path.as_deref().unwrap_or("diff").to_owned(),
        ),
        AppControlCommand::GitCheckoutBranch { branch, .. } => {
            ("folio_git_checkout_branch", branch.clone())
        }
        AppControlCommand::ListThemesAndFonts => {
            ("folio_list_themes_and_fonts", "List themes & fonts".to_owned())
        }
        AppControlCommand::SetTheme { theme_name } => {
            ("folio_set_theme", format!("Theme -> {theme_name}"))
        }
        AppControlCommand::GetAppGuide { topic } => (
            "folio_get_app_guide",
            topic.as_deref().unwrap_or("overview").to_owned(),
        ),
        AppControlCommand::RunInTerminal { command } => {
            ("folio_run_in_terminal", command.clone())
        }
    }
}
