//! Presentation/application state for the Authoring bounded context.

use crate::authoring::file_tree::FileTree;
use crate::authoring::project_search::search_workspace;
use crate::shell::FolioShell;
use folio_agent::application::migration::inspect_workspace_structure;
use folio_authoring::typst::{
    inspect_style_typ, parse_style_typ,
};
use folio_authoring::workspace::WorkspaceEvent;
use folio_kernel::DocumentId;
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, WindowExt as _};
use gpui_kit::gpui::{
    Context, FontWeight, InteractiveElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use gpui_kit::prelude::FluentBuilder as _;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};


impl FolioShell {
    pub(crate) fn poll_workspace_watcher(&mut self, cx: &mut Context<Self>) {
        let Some(watcher) = &self.workspace_watcher else {
            return;
        };
        let events: Vec<WorkspaceEvent> = watcher.events().try_iter().collect();
        if events.is_empty() {
            return;
        }

        let mut needs_tree_refresh = false;
        let mut changed_paths = BTreeSet::new();
        for event in events {
            match event {
                WorkspaceEvent::Created(p) | WorkspaceEvent::Removed(p) => {
                    needs_tree_refresh = true;
                    changed_paths.insert(p);
                }
                WorkspaceEvent::Modified(p) => {
                    changed_paths.insert(p);
                }
            }
        }

        let mut reloaded_docs = Vec::new();
        let mut pdf_needs_recompile = false;
        let mut newly_compliant_root = None;
        if let Some(ws) = &mut self.workspace {
            if needs_tree_refresh {
                let _ = ws.refresh_index();
                self.file_tree = FileTree::from_workspace(ws);
                let report = inspect_workspace_structure(ws.root());
                self.migration_banner_visible = !report.is_folio_compliant;
                if report.is_folio_compliant
                    && !ws.root().join(".folio/hooks/guard-structure.sh").exists()
                {
                    newly_compliant_root = Some(ws.root().to_path_buf());
                }
            }

            for rel in &changed_paths {
                if Self::workspace_file_violates_policy(ws.root(), rel) {
                    self.migration_banner_visible = true;
                }
                let doc_id = DocumentId::from_path(rel);
                let is_self_save = self
                    .recent_self_saved
                    .get(&doc_id)
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
                if ws.reload_clean_buffer(&doc_id) {
                    reloaded_docs.push(doc_id.clone());
                    self.pending_editor_reloads.insert(doc_id.clone());
                    if !is_self_save {
                        let fname = rel
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or_else(|| doc_id.as_str())
                            .to_owned();
                        self.pending_external_notices.push_back((doc_id.clone(), fname));
                    }
                } else if !is_self_save
                    && let Some(buf) = ws.buffer(&doc_id)
                    && buf.is_dirty()
                    && let Ok(disk_text) = std::fs::read_to_string(ws.root().join(rel))
                    && disk_text != buf.text()
                {
                    let already_same = self
                        .external_conflicts
                        .get(&doc_id)
                        .is_some_and(|prev| prev == &disk_text);
                    if !already_same {
                        self.external_conflicts.insert(doc_id.clone(), disk_text);
                        if !self.pending_conflict_dialogs.contains(&doc_id) {
                            self.pending_conflict_dialogs.push_back(doc_id.clone());
                        }
                    }
                }
                let ext = rel
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_ascii_lowercase);
                let is_studio_input = matches!(
                    ext.as_deref(),
                    Some("typ" | "md" | "markdown" | "tex" | "bib" | "png" | "jpg" | "jpeg" | "svg")
                );
                if (self.pdf_studio.open || self.doc_viewer_open) && is_studio_input {
                    pdf_needs_recompile = true;
                    if self.pdf_studio.style_template.as_deref() == Some(rel.as_path()) {
                        let style_src = ws
                            .buffer(&DocumentId::from_path(rel))
                            .map(folio_authoring::workspace::DocumentBuffer::text)
                            .or_else(|| std::fs::read_to_string(ws.root().join(rel)).ok());
                        if let Some(src) = style_src {
                            self.pdf_studio.style_caps = inspect_style_typ(&src);
                            parse_style_typ(&src, &mut self.pdf_studio.config);
                        }
                    }
                }
            }
        }

        if needs_tree_refresh {
            self.sync_explorer_tree(cx);
            self.refresh_assets_catalog_if_open();
        }
        let has_preview_tab = self.pane_tree.pane_ids().into_iter().any(|pid| {
            self.pane_tree
                .active_tab_of(pid)
                .is_some_and(crate::authoring::pane_tree::PaneTab::is_preview)
        });
        for doc_id in &reloaded_docs {
            if self.preview_open || has_preview_tab {
                self.refresh_preview_for_doc(doc_id, cx);
            }
        }
        if reloaded_docs.is_empty() && (self.preview_open || has_preview_tab) {
            self.refresh_preview_for_active(cx);
        }
        if let Some(ws_root) = newly_compliant_root
            && self.is_workspace_trusted(&ws_root)
        {
            let custom_agents = self.config.agent.external_agents.clone();
            Self::provision_workspace_guardrails(ws_root, custom_agents, cx);
        }
        if pdf_needs_recompile {
            self.recompile_pdf_studio(cx);
        }
        self.refresh_git_data(cx);
        cx.notify();
    }

    fn workspace_file_violates_policy(ws_root: &Path, rel: &Path) -> bool {
        let abs = ws_root.join(rel);
        let Ok(content) = std::fs::read_to_string(&abs) else {
            return false;
        };
        match folio_agent::application::guardrails::validate_workspace_write(
            ws_root, rel, &content,
        ) {
            folio_agent::application::guardrails::WritePolicyVerdict::Deny(_) => true,
            folio_agent::application::guardrails::WritePolicyVerdict::Allow { warnings } => {
                !warnings.is_empty()
            }
        }
    }

    pub(crate) fn flush_pending_editor_reloads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.pending_editor_reloads.is_empty() {
            let pending = std::mem::take(&mut self.pending_editor_reloads);
            if let Some(ws) = &self.workspace {
                self.syncing_editor = true;
                for doc_id in pending {
                    if let Some(text) = ws
                        .buffer(&doc_id)
                        .map(folio_authoring::workspace::DocumentBuffer::text)
                    {
                        for pe in self.pane_editors.values() {
                            if pe.doc_id.as_ref() == Some(&doc_id) {
                                pe.editor.update(cx, |state, cx| {
                                    state.set_value(&text, window, cx);
                                });
                            }
                        }
                    }
                }
                self.syncing_editor = false;
            }
        }

        while let Some((_doc_id, fname)) = self.pending_external_notices.pop_front() {
            let title = self.t(
                &LocalizedMessage::new(keys::EDITOR_EXTERNAL_UPDATED_TITLE)
                    .with_arg("file", fname),
            );
            let desc = self.t(&LocalizedMessage::new(keys::EDITOR_EXTERNAL_UPDATED_DESC));
            window.push_notification(Notification::info(desc).title(title), cx);
        }

        if let Some((err_doc, reason)) = self.pending_save_error_toast.take() {
            let fname = Path::new(err_doc.as_str())
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_else(|| err_doc.as_str())
                .to_owned();
            let title = self.t(
                &LocalizedMessage::new(keys::EDITOR_SAVE_ERROR_TITLE).with_arg("file", fname),
            );
            let desc = self.t(
                &LocalizedMessage::new(keys::EDITOR_SAVE_ERROR_DESC).with_arg("reason", reason),
            );
            let retry_lbl = self.t(&LocalizedMessage::new(keys::EDITOR_SAVE_ERROR_RETRY));
            let copy_lbl = self.t(&LocalizedMessage::new(keys::EDITOR_SAVE_ERROR_SAVE_COPY));
            let shell_retry = cx.entity();
            let shell_copy = cx.entity();
            let doc_copy = err_doc.clone();

            let notif_retry = Notification::error(desc.clone())
                .title(title.clone())
                .action(move |_, _, cx| {
                    let sh_r = shell_retry.clone();
                    let n_ent = cx.entity();
                    Button::new("save-err-retry")
                        .outline()
                        .xsmall()
                        .label(retry_lbl.clone())
                        .on_click(move |_, win, cx| {
                            sh_r.update(cx, |s, cx| {
                                s.save_all_dirty_buffers(cx);
                            });
                            n_ent.update(cx, |t, cx| t.dismiss(win, cx));
                        })
                });
            window.push_notification(notif_retry, cx);

            let notif_copy = Notification::warning(desc)
                .title(title)
                .action(move |_, _, cx| {
                    let sh_c = shell_copy.clone();
                    let dc = doc_copy.clone();
                    let n_ent = cx.entity();
                    Button::new("save-err-copy")
                        .outline()
                        .xsmall()
                        .label(copy_lbl.clone())
                        .on_click(move |_, win, cx| {
                            sh_c.update(cx, |s, cx| {
                                s.save_document_copy(dc.clone(), win, cx);
                            });
                            n_ent.update(cx, |t, cx| t.dismiss(win, cx));
                        })
                });
            window.push_notification(notif_copy, cx);
        }

        if let Some(conflict_doc) = self.pending_conflict_dialogs.pop_front() {
            self.open_external_conflict_dialog(conflict_doc, window, cx);
        }

        while let Some(diag) = self.pending_typst_block_toasts.pop_front() {
            self.push_typst_block_toast(&diag, window, cx);
        }
    }

    fn push_typst_block_toast(
        &self,
        diag: &folio_kernel::Diagnostic,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self.t(diag.message());
        let doc_path = diag.document_id().as_str().to_owned();
        let line_num = self
            .workspace
            .as_ref()
            .and_then(|ws| ws.buffer(diag.document_id()))
            .map_or(1, |b| {
                let text = b.text();
                let start = diag.span().start().min(text.len());
                text[..start].bytes().filter(|&ch| ch == b'\n').count() + 1
            });
        let hint_text = diag
            .hint()
            .map(|h| self.t(h).to_string())
            .unwrap_or_default();

        if diag.message().key() == &keys::TYPST_BLOCK_MISSING_PKG {
            let see_lbl = self.t(&LocalizedMessage::new(keys::TYPST_BLOCK_ACTION_SEE_EXAMPLE));
            let shell_ent = cx.entity();
            let notif = Notification::error(hint_text)
                .title(title)
                .action(move |_, _, cx| {
                    let sh = shell_ent.clone();
                    let n_ent = cx.entity();
                    Button::new("typst-pkg-see-example")
                        .outline()
                        .small()
                        .label(see_lbl.clone())
                        .on_click(move |_, win, cx| {
                            sh.update(cx, |s, cx| {
                                s.open_typst_table_example_dialog(win, cx);
                            });
                            n_ent.update(cx, |t, cx| t.dismiss(win, cx));
                        })
                });
            window.push_notification(notif, cx);
        } else if diag.message().key() == &keys::TYPST_BLOCK_UNKNOWN_FIELD
            && let Some(suggestion) = diag
                .hint()
                .and_then(|h| h.args().iter().find(|(k, _)| *k == "suggestion"))
                .map(|(_, v)| match v {
                    folio_kernel::i18n::MessageArg::Text(s) => s.to_string(),
                    folio_kernel::i18n::MessageArg::Integer(n) => n.to_string(),
                    folio_kernel::i18n::MessageArg::Float(f) => f.to_string(),
                })
        {
            let desc = format!("{doc_path}, línea {line_num}. {hint_text}");
            let fix_lbl = self.t(
                &LocalizedMessage::new(keys::TYPST_BLOCK_ACTION_FIX_FIELD)
                    .with_arg("suggestion", suggestion.clone()),
            );
            let shell_ent = cx.entity();
            let target_doc = diag.document_id().clone();
            let span = diag.span();
            let notif = Notification::error(desc)
                .title(title)
                .action(move |_, _, cx| {
                    let sh = shell_ent.clone();
                    let doc = target_doc.clone();
                    let repl = suggestion.clone();
                    let n_ent = cx.entity();
                    Button::new("typst-field-quick-fix")
                        .outline()
                        .small()
                        .label(fix_lbl.clone())
                        .on_click(move |_, win, cx| {
                            sh.update(cx, |s, cx| {
                                if let Some(ws) = &mut s.workspace
                                    && let Some(buf) = ws.buffer(&doc)
                                {
                                    let text = buf.text();
                                    let start = span.start().min(text.len());
                                    let end = span.end().min(text.len());
                                    let mut updated = String::with_capacity(text.len() + 8);
                                    updated.push_str(&text[..start]);
                                    updated.push_str(&repl);
                                    updated.push_str(&text[end..]);
                                    s.syncing_editor = true;
                                    for pe in s.pane_editors.values() {
                                        if pe.doc_id.as_ref() == Some(&doc) {
                                            pe.editor.update(cx, |st, cx| {
                                                st.replace_all(updated.clone(), win, cx);
                                            });
                                        }
                                    }
                                    s.syncing_editor = false;
                                }
                            });
                            n_ent.update(cx, |t, cx| t.dismiss(win, cx));
                        })
                });
            window.push_notification(notif, cx);
        } else {
            let desc = format!("{doc_path}, línea {line_num}. {hint_text}");
            let send_lbl = self.t(&LocalizedMessage::new(keys::TYPST_BLOCK_ACTION_SEND_AGENT));
            let shell_ent = cx.entity();
            let diag_summary = format!("{title} ({doc_path}:{line_num}): {hint_text}");
            let notif = Notification::error(desc)
                .title(title)
                .action(move |_, _, cx| {
                    let sh = shell_ent.clone();
                    let txt = diag_summary.clone();
                    let n_ent = cx.entity();
                    Button::new("typst-block-send-agent")
                        .outline()
                        .small()
                        .label(send_lbl.clone())
                        .on_click(move |_, win, cx| {
                            sh.update(cx, |s, cx| {
                                s.send_diagnostics_to_active_agent(&txt, win, cx);
                            });
                            n_ent.update(cx, |t, cx| t.dismiss(win, cx));
                        })
                });
            window.push_notification(notif, cx);
        }
    }

    fn open_typst_table_example_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self.t(&LocalizedMessage::new(keys::TYPST_BLOCK_EXAMPLE_TITLE));
        let close_lbl = self.t(&LocalizedMessage::new(keys::AGENT_MIGRATION_REVIEW_CLOSE));
        let example = "\
```{=typst}
#table(
  columns: 3,
  table.header([Edificio], [Cerradas], [Abiertas]),
  table.cell(colspan: 2)[Resumen combinado], [Valor],
  [Norte], [1 480], [610],
)
```";
        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .title(title.clone())
                .w(px(500.0))
                .child(
                    div()
                        .p_3()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().secondary.opacity(0.4))
                        .text_xs()
                        .text_color(cx.theme().foreground)
                        .child(example),
                )
                .footer(
                    div().w_full().h_flex().justify_end().child(
                        Button::new("typst-example-close")
                            .primary()
                            .small()
                            .label(close_lbl.clone())
                            .on_click(|_, win, cx| {
                                win.close_dialog(cx);
                            }),
                    ),
                )
        });
    }

    #[expect(clippy::too_many_lines)]
    pub(crate) fn open_external_conflict_dialog(
        &mut self,
        doc_id: DocumentId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(disk_text) = self.external_conflicts.get(&doc_id).cloned() else {
            return;
        };
        let local_text = self
            .workspace
            .as_ref()
            .and_then(|ws| ws.buffer(&doc_id))
            .map(folio_authoring::workspace::DocumentBuffer::text)
            .unwrap_or_default();

        let shell_entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let (
                title,
                desc,
                local_title,
                disk_title,
                later_lbl,
                use_disk_lbl,
                use_local_lbl,
            ) = {
                let s = shell_entity.read(cx);
                let fname = Path::new(doc_id.as_str())
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_else(|| doc_id.as_str())
                    .to_owned();
                (
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_TITLE)
                        .with_arg("file", fname)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_DESC)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_LOCAL_TITLE)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_DISK_TITLE)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_DECIDE_LATER)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_USE_DISK)),
                    s.t(&LocalizedMessage::new(keys::EDITOR_CONFLICT_USE_LOCAL)),
                )
            };

            let local_lines: Vec<String> = local_text.lines().map(str::to_owned).collect();
            let disk_lines: Vec<String> = disk_text.lines().map(str::to_owned).collect();
            let max_lines = local_lines.len().max(disk_lines.len()).min(200);

            let local_col = div()
                .flex_1()
                .min_w_0()
                .v_flex()
                .gap_1p5()
                .p_2p5()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().secondary.opacity(0.4))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().foreground)
                        .child(local_title),
                )
                .child(
                    div()
                        .id("conflict-local-scroll")
                        .max_h(px(220.0))
                        .overflow_y_scrollbar()
                        .v_flex()
                        .gap_0p5()
                        .children((0..max_lines).filter_map(|ix| {
                            let l = local_lines.get(ix)?;
                            let differs = disk_lines.get(ix) != Some(l);
                            Some(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded(px(3.0))
                                    .when(differs, |el| el.bg(cx.theme().success.opacity(0.14)))
                                    .text_xs()
                                    .text_color(cx.theme().foreground)
                                    .child(format!("{}  {l}", ix + 1)),
                            )
                        })),
                );

            let disk_col = div()
                .flex_1()
                .min_w_0()
                .v_flex()
                .gap_1p5()
                .p_2p5()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().secondary.opacity(0.4))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().foreground)
                        .child(disk_title),
                )
                .child(
                    div()
                        .id("conflict-disk-scroll")
                        .max_h(px(220.0))
                        .overflow_y_scrollbar()
                        .v_flex()
                        .gap_0p5()
                        .children((0..max_lines).filter_map(|ix| {
                            let d = disk_lines.get(ix)?;
                            let differs = local_lines.get(ix) != Some(d);
                            Some(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded(px(3.0))
                                    .when(differs, |el| el.bg(cx.theme().danger.opacity(0.14)))
                                    .text_xs()
                                    .text_color(cx.theme().foreground)
                                    .child(format!("{}  {d}", ix + 1)),
                            )
                        })),
                );

            let sh_disk = shell_entity.clone();
            let doc_disk = doc_id.clone();
            let disk_apply = disk_text.clone();
            let sh_local = shell_entity.clone();
            let doc_local = doc_id.clone();

            dialog
                .title(title)
                .w(px(640.0))
                .child(
                    div()
                        .v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(desc),
                        )
                        .child(
                            div()
                                .w_full()
                                .h_flex()
                                .items_start()
                                .gap_3()
                                .child(local_col)
                                .child(disk_col),
                        ),
                )
                .footer(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("conflict-decide-later")
                                .ghost()
                                .small()
                                .label(later_lbl)
                                .on_click(|_, win, cx| {
                                    win.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("conflict-use-disk")
                                .outline()
                                .small()
                                .label(use_disk_lbl)
                                .on_click(move |_, win, cx| {
                                    win.close_dialog(cx);
                                    sh_disk.update(cx, |s, cx| {
                                        s.external_conflicts.remove(&doc_disk);
                                        if let Some(ws) = &mut s.workspace {
                                            let _ = ws.reload_buffer_force(&doc_disk);
                                        }
                                        s.syncing_editor = true;
                                        for pe in s.pane_editors.values() {
                                            if pe.doc_id.as_ref() == Some(&doc_disk) {
                                                pe.editor.update(cx, |st, cx| {
                                                    st.set_value(&disk_apply, win, cx);
                                                });
                                            }
                                        }
                                        s.syncing_editor = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            Button::new("conflict-use-local")
                                .primary()
                                .small()
                                .label(use_local_lbl)
                                .on_click(move |_, win, cx| {
                                    win.close_dialog(cx);
                                    sh_local.update(cx, |s, cx| {
                                        s.external_conflicts.remove(&doc_local);
                                        if let Some(ws) = &mut s.workspace {
                                            if let Err(err) = ws.save_document(&doc_local) {
                                                s.pending_save_error_toast =
                                                    Some((doc_local.clone(), err.to_string()));
                                            } else {
                                                s.recent_self_saved
                                                    .insert(doc_local.clone(), Instant::now());
                                                s.status_error = None;
                                            }
                                        }
                                        cx.notify();
                                    });
                                }),
                        ),
                )
        });
    }

    pub(crate) fn sync_external_changes_on_focus(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.poll_workspace_watcher(cx);
        let reloaded_docs = if let Some(ws) = &mut self.workspace {
            let _ = ws.refresh_index();
            self.file_tree = FileTree::from_workspace(ws);
            ws.reload_all_clean_buffers()
        } else {
            Vec::new()
        };
        self.sync_explorer_tree(cx);
        for doc_id in &reloaded_docs {
            self.pending_editor_reloads.insert(doc_id.clone());
        }
        self.flush_pending_editor_reloads(window, cx);
        if !reloaded_docs.is_empty() {
            for doc_id in &reloaded_docs {
                if self.preview_open {
                    self.refresh_preview_for_doc(doc_id, cx);
                }
            }
            if self.pdf_studio.open || self.doc_viewer_open {
                self.recompile_pdf_studio(cx);
            }
            self.refresh_git_data(cx);
        }
    }

    pub(crate) fn run_project_search(&mut self) {
        let Some(workspace) = &self.workspace else {
            self.search_results.clear();
            return;
        };
        self.search_results = search_workspace(workspace, &self.search_query, 100);
    }

}
