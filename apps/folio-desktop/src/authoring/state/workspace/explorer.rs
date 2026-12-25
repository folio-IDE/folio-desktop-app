//! Presentation/application state for the Authoring bounded context.

use crate::authoring::file_tree::FileTree;
use crate::authoring::views::editor_area::is_orderable_doc_path;
use crate::shell::{FolioShell, SidebarMode};
use folio_authoring::workspace::WorkspaceError;
use folio_settings::config::PdfProjectConfig;
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, WindowExt as _};
use gpui_kit::gpui::{
    Anchor, ClickEvent, Context, Focusable as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, div, px,
};
use std::path::{Path, PathBuf};


impl FolioShell {
    pub(crate) fn show_search(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.sidebar_open && self.sidebar_mode == SidebarMode::Search {
            self.sidebar_open = false;
        } else {
            let placeholder = self.t(&LocalizedMessage::new(keys::SEARCH_PLACEHOLDER));
            self.sidebar_open = true;
            self.sidebar_mode = SidebarMode::Search;
            self.search_input.update(cx, |state, cx| {
                state.set_placeholder(placeholder, window, cx);
                state.focus_handle(cx).focus(window, cx);
            });
            self.run_project_search();
        }
        cx.notify();
    }

    pub(crate) fn sync_explorer_tree(&mut self, cx: &mut Context<Self>) {
        let items = self.file_tree.to_tree_items(&self.expanded_dirs);
        self.explorer_tree.update(cx, |tree, cx| {
            tree.set_items(items, cx);
        });
    }

    pub(crate) fn show_explorer(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.sidebar_open && self.sidebar_mode == SidebarMode::Explorer {
            self.sidebar_open = false;
        } else {
            self.sidebar_open = true;
            self.sidebar_mode = SidebarMode::Explorer;
        }
        cx.notify();
    }

    pub(crate) fn collapse_all_explorer_dirs(&mut self, cx: &mut Context<Self>) {
        self.expanded_dirs.clear();
        self.sync_explorer_tree(cx);
        cx.notify();
    }

    pub(crate) fn open_explorer_prompt(
        &mut self,
        kind: crate::shell::ExplorerPromptKind,
        initial: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.explorer_context_menu = None;
        self.sidebar_open = true;
        self.sidebar_mode = SidebarMode::Explorer;
        if let crate::shell::ExplorerPromptKind::NewFile { parent_dir }
        | crate::shell::ExplorerPromptKind::NewFolder { parent_dir } = &kind
            && !parent_dir.as_os_str().is_empty()
        {
            self.expanded_dirs.insert(parent_dir.clone());
        }
        self.explorer_prompt = Some(kind);
        self.explorer_input.update(cx, |state, cx| {
            state.set_placeholder(placeholder.to_owned(), window, cx);
            state.set_value(initial.to_owned(), window, cx);
            state.focus_handle(cx).focus(window, cx);
        });
        cx.notify();
    }

    pub(crate) fn cancel_explorer_prompt(&mut self, cx: &mut Context<Self>) {
        self.explorer_prompt = None;
        cx.notify();
    }

    fn close_tabs_matching_path(
        &mut self,
        rel_path: &Path,
        is_dir: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pane_tree.close_tabs_for_path(rel_path, is_dir);
        self.sync_pane_editors(window, cx);
    }

    #[expect(clippy::too_many_lines)]
    pub(crate) fn confirm_explorer_prompt(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(prompt) = self.explorer_prompt.clone() else {
            return;
        };
        let raw_name = self.explorer_input.read(cx).value().trim().to_owned();
        let Some(ws) = &mut self.workspace else {
            return;
        };

        match prompt {
            crate::shell::ExplorerPromptKind::NewFile { parent_dir } => {
                if raw_name.is_empty() {
                    return;
                }
                let rel = if parent_dir.as_os_str().is_empty() {
                    std::path::PathBuf::from(&raw_name)
                } else {
                    parent_dir.join(&raw_name)
                };
                match ws.create_file(&rel) {
                    Ok(_) => {
                        let ws_root = ws.root().to_path_buf();
                        let rel_str = rel.to_string_lossy().replace('\\', "/");
                        let manual_added = sync_manifest_on_create(&ws_root, &rel_str);
                        self.file_tree = FileTree::from_workspace(ws);
                        self.explorer_prompt = None;
                        self.status_error = None;
                        self.sync_explorer_tree(cx);
                        self.reload_project_order_items();
                        self.prepare_pdf_bundle_state();
                        self.expand_ancestors_of(&rel);
                        self.open_document_path(&rel, window, cx);
                        self.refresh_git_data(cx);
                        if let Some((file_name, folder_name)) = manual_added {
                            self.notify_manual_order_added(&file_name, &folder_name, window, cx);
                        }
                    }
                    Err(err) => {
                        let err_msg = err.to_string();
                        let is_dup = is_already_exists_error(&err);
                        self.status_error = Some(err_msg);
                        if is_dup {
                            self.notify_duplicate_name(&raw_name, window, cx);
                        }
                    }
                }
            }
            crate::shell::ExplorerPromptKind::NewFolder { parent_dir } => {
                if raw_name.is_empty() {
                    return;
                }
                let rel = if parent_dir.as_os_str().is_empty() {
                    std::path::PathBuf::from(&raw_name)
                } else {
                    parent_dir.join(&raw_name)
                };
                match ws.create_dir(&rel) {
                    Ok(()) => {
                        self.file_tree = FileTree::from_workspace(ws);
                        self.explorer_prompt = None;
                        self.status_error = None;
                        self.sync_explorer_tree(cx);
                        self.expand_ancestors_of(&rel);
                        self.expanded_dirs.insert(rel);
                        self.refresh_git_data(cx);
                    }
                    Err(err) => {
                        let err_msg = err.to_string();
                        let is_dup = is_already_exists_error(&err);
                        self.status_error = Some(err_msg);
                        if is_dup {
                            self.notify_duplicate_name(&raw_name, window, cx);
                        }
                    }
                }
            }
            crate::shell::ExplorerPromptKind::Rename { target, is_dir } => {
                if raw_name.is_empty() {
                    return;
                }
                let new_rel = match target.parent() {
                    Some(p) if !p.as_os_str().is_empty() => p.join(&raw_name),
                    _ => std::path::PathBuf::from(&raw_name),
                };
                if new_rel == target {
                    self.explorer_prompt = None;
                    cx.notify();
                    return;
                }
                match ws.rename_path(&target, &new_rel) {
                    Ok(()) => {
                        let ws_root = ws.root().to_path_buf();
                        sync_manifest_on_rename(&ws_root, &target, &new_rel, is_dir);
                        self.file_tree = FileTree::from_workspace(ws);
                        self.explorer_prompt = None;
                        self.status_error = None;
                        self.sync_explorer_tree(cx);
                        self.reload_project_order_items();
                        self.prepare_pdf_bundle_state();
                        self.close_tabs_matching_path(&target, is_dir, window, cx);
                        if !is_dir {
                            self.open_document_path(&new_rel, window, cx);
                        }
                        self.refresh_git_data(cx);
                    }
                    Err(err) => {
                        let err_msg = err.to_string();
                        let is_dup = is_already_exists_error(&err);
                        self.status_error = Some(err_msg);
                        if is_dup {
                            self.notify_duplicate_name(&raw_name, window, cx);
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn duplicate_explorer_file(
        &mut self,
        rel_path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.explorer_context_menu = None;
        let Some(ws) = &mut self.workspace else {
            return;
        };
        let stem = rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("copy");
        let ext = rel_path.extension().and_then(|e| e.to_str());
        let parent = rel_path.parent().unwrap_or_else(|| Path::new(""));
        let mut candidate = std::path::PathBuf::new();
        for n in 1..=99 {
            let suffix = if n == 1 {
                "copy".to_owned()
            } else {
                format!("copy-{n}")
            };
            let fname = match ext {
                Some(e) => format!("{stem}-{suffix}.{e}"),
                None => format!("{stem}-{suffix}"),
            };
            let rel = if parent.as_os_str().is_empty() {
                std::path::PathBuf::from(fname)
            } else {
                parent.join(fname)
            };
            if !ws.root().join(&rel).exists() {
                candidate = rel;
                break;
            }
        }
        if candidate.as_os_str().is_empty() {
            return;
        }
        let Ok(bytes) = std::fs::read(ws.root().join(rel_path)) else {
            return;
        };
        if let Err(err) = std::fs::write(ws.root().join(&candidate), bytes) {
            self.status_error = Some(err.to_string());
            cx.notify();
            return;
        }
        let _ = ws.refresh_index();
        self.file_tree = FileTree::from_workspace(ws);
        self.sync_explorer_tree(cx);
        self.open_document_path(&candidate, window, cx);
        self.refresh_git_data(cx);
        cx.notify();
    }

    pub(crate) fn reveal_in_file_manager(&mut self, rel_path: &Path, cx: &mut Context<Self>) {
        self.explorer_context_menu = None;
        if let Some(ws) = &self.workspace {
            let abs = ws.root().join(rel_path);
            let dir = if abs.is_dir() {
                abs
            } else {
                abs.parent().map_or_else(|| ws.root().to_path_buf(), Path::to_path_buf)
            };
            cx.open_url(&folio_kernel::path_to_file_uri(&dir));
        }
        cx.notify();
    }

    pub(crate) fn move_explorer_path(
        &mut self,
        from_rel: &Path,
        from_is_dir: bool,
        target_dir: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = from_rel.file_name() else {
            return;
        };
        let to_rel = if target_dir.as_os_str().is_empty() {
            PathBuf::from(name)
        } else {
            target_dir.join(name)
        };
        if to_rel == from_rel || (from_is_dir && target_dir.starts_with(from_rel)) {
            return;
        }
        let Some(ws) = &mut self.workspace else {
            return;
        };
        match ws.rename_path(from_rel, &to_rel) {
            Ok(()) => {
                let ws_root = ws.root().to_path_buf();
                sync_manifest_on_rename(&ws_root, from_rel, &to_rel, from_is_dir);
                self.file_tree = FileTree::from_workspace(ws);
                self.status_error = None;
                self.sync_explorer_tree(cx);
                self.reload_project_order_items();
                self.prepare_pdf_bundle_state();
                self.expand_ancestors_of(&to_rel);
                self.close_tabs_matching_path(from_rel, from_is_dir, window, cx);
                if !from_is_dir {
                    self.open_document_path(&to_rel, window, cx);
                }
                self.refresh_git_data(cx);
            }
            Err(err) => {
                let err_msg = err.to_string();
                let is_dup = is_already_exists_error(&err);
                self.status_error = Some(err_msg);
                if is_dup {
                    self.notify_duplicate_name(&name.to_string_lossy(), window, cx);
                }
            }
        }
        cx.notify();
    }

    #[expect(clippy::too_many_lines)]
    pub(crate) fn request_delete_explorer_path(
        &mut self,
        target: &Path,
        is_dir: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.explorer_context_menu = None;
        if !self.config.general.confirm_before_delete {
            self.execute_delete_with_undo(target, is_dir, window, cx);
            cx.notify();
            return;
        }

        self.explorer_delete_skip_confirm = false;
        let shell_for_dialog = cx.entity();
        let target_for_dialog = target.to_path_buf();
        window.open_dialog(cx, move |dialog, _, cx| {
            let shell = shell_for_dialog.clone();
            let this = shell.read(cx);
            let name = target_for_dialog.file_name().map_or_else(
                || target_for_dialog.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            let confirm_msg = if is_dir {
                let count = this
                    .workspace
                    .as_ref()
                    .and_then(|ws| std::fs::read_dir(ws.root().join(&target_for_dialog)).ok())
                    .map_or(0, Iterator::count);
                this.t(
                    &LocalizedMessage::new(keys::EXPLORER_DELETE_FOLDER_MSG)
                        .with_arg("name", name)
                        .with_arg("count", i64::try_from(count).unwrap_or(i64::MAX)),
                )
            } else {
                this.t(&LocalizedMessage::new(keys::EXPLORER_DELETE_FILE_MSG).with_arg("name", name))
            };
            let desc = this.t(&LocalizedMessage::new(keys::EXPLORER_DELETED_DESC));
            let skip_lbl = this.t(&LocalizedMessage::new(keys::EXPLORER_DELETE_SKIP_CONFIRM));
            let cancel_lbl = this.t(&LocalizedMessage::new(keys::EXPLORER_CANCEL_BTN));
            let delete_lbl = this.t(&LocalizedMessage::new(keys::EXPLORER_DELETE_BTN));
            let skip_checked = this.explorer_delete_skip_confirm;

            let shell_check = shell.clone();
            let shell_confirm = shell.clone();
            let target_confirm = target_for_dialog.clone();

            dialog
                .w(px(420.0))
                .title(confirm_msg)
                .child(
                    div()
                        .w_full()
                        .v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(desc),
                        )
                        .child(
                            Checkbox::new("explorer-delete-skip-confirm")
                                .checked(skip_checked)
                                .label(skip_lbl)
                                .on_click(move |checked: &bool, _, app| {
                                    shell_check.update(app, |s, cx| {
                                        s.explorer_delete_skip_confirm = *checked;
                                        cx.notify();
                                    });
                                }),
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
                            Button::new("explorer-delete-cancel")
                                .ghost()
                                .small()
                                .label(cancel_lbl)
                                .on_click(move |_, win, app| {
                                    win.close_dialog(app);
                                }),
                        )
                        .child(
                            Button::new("explorer-delete-confirm")
                                .danger()
                                .small()
                                .label(delete_lbl)
                                .on_click(move |_, win, app| {
                                    let target_del = target_confirm.clone();
                                    shell_confirm.update(app, |s, cx| {
                                        if s.explorer_delete_skip_confirm {
                                            s.config.general.confirm_before_delete = false;
                                            s.explorer_delete_skip_confirm = false;
                                            s.persist_config();
                                        }
                                        s.execute_delete_with_undo(&target_del, is_dir, win, cx);
                                        cx.notify();
                                    });
                                    win.close_dialog(app);
                                }),
                        ),
                )
        });
        cx.notify();
    }

    fn execute_delete_with_undo(
        &mut self,
        target: &Path,
        is_dir: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ws) = &mut self.workspace else {
            return;
        };
        let ws_root = ws.root().to_path_buf();
        let abs_src = ws_root.join(target);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let backup_root = std::env::temp_dir().join(format!(
            "folio-trash-{}-{stamp}",
            std::process::id()
        ));
        let backup_path = backup_root.join(
            target
                .file_name()
                .unwrap_or_else(|| std::ffi::OsStr::new("item")),
        );
        let backed_up = copy_path_recursively(&abs_src, &backup_path).is_ok();
        let prev_manifest_files = PdfProjectConfig::load_for_workspace(&ws_root)
            .ok()
            .map(|c| c.files);

        match ws.delete_path(target) {
            Ok(()) => {
                sync_manifest_on_delete(&ws_root, target, is_dir);
                self.file_tree = FileTree::from_workspace(ws);
                self.explorer_prompt = None;
                self.status_error = None;
                self.sync_explorer_tree(cx);
                self.reload_project_order_items();
                self.prepare_pdf_bundle_state();
                self.close_tabs_matching_path(target, is_dir, window, cx);
                self.refresh_git_data(cx);

                if backed_up {
                    self.push_undo_delete_notification(
                        target.to_path_buf(),
                        backup_path,
                        prev_manifest_files,
                        window,
                        cx,
                    );
                }
            }
            Err(err) => {
                let _ = std::fs::remove_dir_all(&backup_root);
                self.status_error = Some(err.to_string());
            }
        }
    }

    fn push_undo_delete_notification(
        &self,
        rel_target: PathBuf,
        backup_path: PathBuf,
        prev_manifest_files: Option<Vec<String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        struct UndoDeleteNotification;
        let name = rel_target
            .file_name()
            .map_or_else(|| rel_target.display().to_string(), |n| n.to_string_lossy().into_owned());
        let title = self
            .t(&LocalizedMessage::new(keys::EXPLORER_DELETED_TITLE).with_arg("name", name))
            .to_string();
        let desc = self
            .t(&LocalizedMessage::new(keys::EXPLORER_DELETED_DESC))
            .to_string();
        let undo_lbl = self
            .t(&LocalizedMessage::new(keys::EXPLORER_UNDO_DELETE))
            .to_string();
        let shell_weak = cx.entity().downgrade();

        let notification = Notification::new()
            .id::<UndoDeleteNotification>()
            .with_type(NotificationType::Info)
            .placement(Anchor::BottomRight)
            .title(title)
            .message(desc)
            .content(move |_, _, cx| {
                let shell_weak = shell_weak.clone();
                let rel_target = rel_target.clone();
                let backup_path = backup_path.clone();
                let prev_files = prev_manifest_files.clone();
                let notif_entity = cx.entity();
                Button::new("explorer-undo-delete-btn")
                    .outline()
                    .xsmall()
                    .label(undo_lbl.clone())
                    .on_click(move |_, win, app| {
                        let rel = rel_target.clone();
                        let bak = backup_path.clone();
                        let prev = prev_files.clone();
                        let _ = shell_weak.update(app, |shell, cx| {
                            if let Some(ws) = &mut shell.workspace {
                                let restored_abs = ws.root().join(&rel);
                                if copy_path_recursively(&bak, &restored_abs).is_ok() {
                                    if let Some(files) = prev {
                                        let mut cfg =
                                            PdfProjectConfig::load_for_workspace(ws.root())
                                                .unwrap_or_default();
                                        cfg.files = files;
                                        let _ = cfg.save_for_workspace(ws.root());
                                    }
                                    let _ = ws.refresh_index();
                                    shell.file_tree = FileTree::from_workspace(ws);
                                    shell.sync_explorer_tree(cx);
                                    shell.reload_project_order_items();
                                    shell.prepare_pdf_bundle_state();
                                    shell.expand_ancestors_of(&rel);
                                    if restored_abs.is_file() {
                                        shell.open_document_path(&rel, win, cx);
                                    }
                                    shell.refresh_git_data(cx);
                                    cx.notify();
                                }
                            }
                            if let Some(parent) = bak.parent() {
                                let _ = std::fs::remove_dir_all(parent);
                            }
                        });
                        notif_entity.update(app, |notif, cx| notif.dismiss(win, cx));
                    })
                    .into_any_element()
            });
        window.push_notification(notification, cx);
    }

    fn notify_manual_order_added(
        &self,
        file_name: &str,
        folder_name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        struct ManualOrderAddedNotification;
        let title = self
            .t(
                &LocalizedMessage::new(keys::EXPLORER_MANUAL_ORDER_ADDED_TITLE)
                    .with_arg("folder", folder_name.to_owned()),
            )
            .to_string();
        let desc = self
            .t(
                &LocalizedMessage::new(keys::EXPLORER_MANUAL_ORDER_ADDED_DESC)
                    .with_arg("name", file_name.to_owned()),
            )
            .to_string();
        let view_lbl = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_VIEW_ORDER))
            .to_string();
        let shell_weak = cx.entity().downgrade();
        let notification = Notification::new()
            .id::<ManualOrderAddedNotification>()
            .with_type(NotificationType::Info)
            .placement(Anchor::BottomRight)
            .title(title)
            .message(desc)
            .content(move |_, _, cx| {
                let shell_weak = shell_weak.clone();
                let notif_entity = cx.entity();
                Button::new("explorer-manual-order-view-btn")
                    .outline()
                    .xsmall()
                    .label(view_lbl.clone())
                    .on_click(move |_, win, app| {
                        let _ = shell_weak.update(app, |shell, cx| {
                            shell.open_project_settings(cx);
                        });
                        notif_entity.update(app, |notif, cx| notif.dismiss(win, cx));
                    })
                    .into_any_element()
            });
        window.push_notification(notification, cx);
    }

    fn notify_duplicate_name(&self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        struct DuplicateNameNotification;
        let title = self
            .t(&LocalizedMessage::new(keys::EXPLORER_DUPLICATE_NAME_TITLE))
            .to_string();
        let desc = self
            .t(
                &LocalizedMessage::new(keys::EXPLORER_DUPLICATE_NAME_DESC)
                    .with_arg("name", name.to_owned()),
            )
            .to_string();
        let notification = Notification::new()
            .id::<DuplicateNameNotification>()
            .with_type(NotificationType::Warning)
            .placement(Anchor::BottomRight)
            .title(title)
            .message(desc);
        window.push_notification(notification, cx);
    }
}

fn is_already_exists_error(err: &WorkspaceError) -> bool {
    matches!(
        err,
        WorkspaceError::Io(io_err) if io_err.kind() == std::io::ErrorKind::AlreadyExists
    )
}

fn copy_path_recursively(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            copy_path_recursively(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(src, dst)?;
        Ok(())
    }
}

fn sync_manifest_on_create(ws_root: &Path, rel_str: &str) -> Option<(String, String)> {
    if !is_orderable_doc_path(rel_str) {
        return None;
    }
    let mut cfg = PdfProjectConfig::load_for_workspace(ws_root).unwrap_or_default();
    if cfg.files.is_empty() || cfg.files.iter().any(|f| f == rel_str) {
        return None;
    }
    let p = Path::new(rel_str);
    let folder = p
        .parent()
        .and_then(|d| d.to_str())
        .unwrap_or("")
        .to_owned();
    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(rel_str)
        .to_owned();

    let is_manual = cfg.files.windows(2).any(|w| {
        let f0 = Path::new(&w[0]).parent().and_then(|d| d.to_str()).unwrap_or("");
        let f1 = Path::new(&w[1]).parent().and_then(|d| d.to_str()).unwrap_or("");
        f0 == f1 && w[0] > w[1]
    });

    let folder_indices: Vec<usize> = cfg
        .files
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let f_dir = Path::new(f).parent().and_then(|d| d.to_str()).unwrap_or("");
            (f_dir == folder).then_some(i)
        })
        .collect();

    let insert_idx = if is_manual {
        folder_indices
            .last()
            .map_or(cfg.files.len(), |&last| last + 1)
    } else if folder_indices.is_empty() {
        cfg.files.len()
    } else {
        folder_indices
            .iter()
            .copied()
            .find(|&i| cfg.files[i].as_str() > rel_str)
            .unwrap_or_else(|| folder_indices[folder_indices.len() - 1] + 1)
    };

    cfg.files.insert(insert_idx, rel_str.to_owned());
    let _ = cfg.save_for_workspace(ws_root);

    if is_manual {
        let folder_label = if folder.is_empty() {
            "root".to_owned()
        } else {
            folder
        };
        Some((file_name, folder_label))
    } else {
        None
    }
}

fn sync_manifest_on_rename(ws_root: &Path, from_rel: &Path, to_rel: &Path, is_dir: bool) {
    let Ok(mut cfg) = PdfProjectConfig::load_for_workspace(ws_root) else {
        return;
    };
    if cfg.files.is_empty() {
        return;
    }
    let from_str = from_rel.to_string_lossy().replace('\\', "/");
    let to_str = to_rel.to_string_lossy().replace('\\', "/");
    let mut changed = false;
    for entry in &mut cfg.files {
        if is_dir {
            let prefix = format!("{from_str}/");
            if let Some(rest) = entry.strip_prefix(&prefix) {
                *entry = format!("{to_str}/{rest}");
                changed = true;
            }
        } else if *entry == from_str {
            entry.clone_from(&to_str);
            changed = true;
        }
    }
    if changed {
        let _ = cfg.save_for_workspace(ws_root);
    }
}

fn sync_manifest_on_delete(ws_root: &Path, target: &Path, is_dir: bool) {
    let Ok(mut cfg) = PdfProjectConfig::load_for_workspace(ws_root) else {
        return;
    };
    if cfg.files.is_empty() {
        return;
    }
    let target_str = target.to_string_lossy().replace('\\', "/");
    let prev_len = cfg.files.len();
    if is_dir {
        let prefix = format!("{target_str}/");
        cfg.files.retain(|f| !f.starts_with(&prefix));
    } else {
        cfg.files.retain(|f| f != &target_str);
    }
    if cfg.files.len() != prev_len {
        let _ = cfg.save_for_workspace(ws_root);
    }
}
