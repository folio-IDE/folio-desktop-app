//! Project Settings: Files & Order (`Archivos y orden`) backed by `.folio/pdf.toml`.

use std::collections::HashSet;
use std::path::Path;

use folio_settings::config::PdfProjectConfig;
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, WindowExt as _};
use gpui_kit::gpui::{
    Anchor, AnyElement, AppContext as _, Context, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};

use crate::shell::FolioShell;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectOrderFileItem {
    pub rel_path: String,
    pub file_name: String,
    pub folder: String,
    pub display_title: String,
    pub included: bool,
}

#[derive(Clone)]
struct DraggedOrderFile {
    index: usize,
    file_name: String,
    display_title: String,
}

struct DraggedOrderFilePreview {
    file_name: String,
    display_title: String,
}

impl Render for DraggedOrderFilePreview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().primary)
            .bg(cx.theme().background)
            .shadow_md()
            .h_flex()
            .items_center()
            .gap_2()
            .child(
                Icon::new(LucideIcon::GripVertical)
                    .xsmall()
                    .text_color(cx.theme().primary),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(cx.theme().foreground)
                    .child(self.file_name.clone()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.display_title.clone()),
            )
    }
}

impl FolioShell {
    /// Opens Project Settings (`Archivos y orden`).
    pub(crate) fn open_project_settings(&mut self, cx: &mut Context<Self>) {
        self.project_settings_open = true;
        self.diagrams_studio_open = false;
        self.assets_catalog_open = false;
        self.doc_viewer_open = false;
        self.pdf_studio.open = false;
        self.settings_open = false;
        self.app_menu_open = false;
        self.active_diff = None;
        self.selected_commit = None;

        self.reload_project_order_items();
        cx.notify();
    }

    pub(crate) fn reload_project_order_items(&mut self) {
        self.project_files_dirty = false;
        self.project_files_highlight = None;
        self.project_files_pending_note = None;

        let Some(ws) = self.workspace.as_ref() else {
            self.project_files_items.clear();
            return;
        };

        let root = ws.root();
        let manifest = PdfProjectConfig::load_for_workspace(root).unwrap_or_default();
        let has_manifest_files = !manifest.files.is_empty();
        let mut seen = HashSet::new();
        let mut items = Vec::new();

        for rel in &manifest.files {
            let norm = rel.replace('\\', "/");
            if seen.insert(norm.clone()) && root.join(&norm).is_file() {
                items.push(build_order_item(root, &norm, true));
            }
        }

        let mut discovered: Vec<String> = ws
            .entries()
            .filter_map(|entry| {
                let rel = entry.relative_path().to_string_lossy().replace('\\', "/");
                if is_orderable_doc_path(&rel) && !seen.contains(&rel) {
                    Some(rel)
                } else {
                    None
                }
            })
            .collect();
        discovered.sort_by(|a, b| compare_by_part_and_name(a, b));

        for rel in discovered {
            if seen.insert(rel.clone()) {
                items.push(build_order_item(root, &rel, !has_manifest_files));
            }
        }

        self.project_files_items = items;
    }

    fn move_project_order_item(&mut self, from_idx: usize, to_idx: usize, cx: &mut Context<Self>) {
        if from_idx >= self.project_files_items.len()
            || to_idx >= self.project_files_items.len()
            || from_idx == to_idx
        {
            return;
        }
        let item = self.project_files_items.remove(from_idx);
        let moved_title = item.display_title.clone();
        let moved_rel = item.rel_path.clone();
        self.project_files_items.insert(to_idx, item);

        let next_title = self
            .project_files_items
            .get(to_idx + 1)
            .map(|n| n.display_title.clone());

        self.project_files_dirty = true;
        self.project_files_highlight = Some(moved_rel);
        self.project_files_pending_note = Some(if let Some(target) = next_title {
            self.t(
                &LocalizedMessage::new(keys::PROJ_FILES_PENDING_BEFORE)
                    .with_arg("moved", moved_title)
                    .with_arg("target", target),
            )
            .to_string()
        } else {
            self.t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_TITLE))
                .to_string()
        });
        cx.notify();
    }

    fn toggle_project_order_item(&mut self, idx: usize, included: bool, cx: &mut Context<Self>) {
        let Some(item) = self.project_files_items.get_mut(idx) else {
            return;
        };
        item.included = included;
        self.project_files_highlight = Some(item.rel_path.clone());
        self.project_files_dirty = true;
        if self.project_files_pending_note.is_none() {
            self.project_files_pending_note = Some(
                self.t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_TITLE))
                    .to_string(),
            );
        }
        cx.notify();
    }

    fn apply_project_file_order(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let root = ws.root().to_path_buf();
        let mut manifest = PdfProjectConfig::load_for_workspace(&root).unwrap_or_default();
        let prev_files = manifest.files.clone();
        let summary = self.project_files_pending_note.clone().unwrap_or_else(|| {
            self.t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_TITLE))
                .to_string()
        });
        manifest.files = self
            .project_files_items
            .iter()
            .filter(|item| item.included)
            .map(|item| item.rel_path.clone())
            .collect();
        let _ = manifest.save_for_workspace(&root);

        self.project_files_dirty = false;
        self.project_files_pending_note = None;
        self.project_files_highlight = None;
        self.prepare_pdf_bundle_state();
        self.push_order_applied_notification(&summary, prev_files, window, cx);
        cx.notify();
    }

    fn reset_project_order_to_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let root = ws.root().to_path_buf();
        let mut manifest = PdfProjectConfig::load_for_workspace(&root).unwrap_or_default();
        let prev_files = manifest.files.clone();

        self.project_files_items
            .sort_by(|a, b| compare_by_part_and_name(&a.rel_path, &b.rel_path));
        manifest.files = self
            .project_files_items
            .iter()
            .filter(|item| item.included)
            .map(|item| item.rel_path.clone())
            .collect();
        let _ = manifest.save_for_workspace(&root);

        self.project_files_dirty = false;
        self.project_files_pending_note = None;
        self.project_files_highlight = None;
        self.prepare_pdf_bundle_state();
        let summary = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_RESET_ALPHA))
            .to_string();
        self.push_order_applied_notification(&summary, prev_files, window, cx);
        cx.notify();
    }

    fn push_order_applied_notification(
        &self,
        title: &str,
        prev_files: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        struct OrderAppliedNotification;
        let sub = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_APPLIED_SUBTITLE))
            .to_string();
        let undo_lbl = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_UNDO))
            .to_string();
        let shell_weak = cx.entity().downgrade();

        let notification = Notification::new()
            .id::<OrderAppliedNotification>()
            .with_type(NotificationType::Success)
            .placement(Anchor::BottomRight)
            .title(title.to_owned())
            .message(sub)
            .content(move |_, _, cx| {
                let shell_weak = shell_weak.clone();
                let prev = prev_files.clone();
                let notif_entity = cx.entity();
                Button::new("project-order-undo-btn")
                    .outline()
                    .xsmall()
                    .label(undo_lbl.clone())
                    .on_click(move |_, win, app| {
                        let prev = prev.clone();
                        let _ = shell_weak.update(app, |shell, cx| {
                            if let Some(ws) = shell.workspace.as_ref() {
                                let root = ws.root().to_path_buf();
                                let mut manifest =
                                    PdfProjectConfig::load_for_workspace(&root).unwrap_or_default();
                                manifest.files = prev;
                                let _ = manifest.save_for_workspace(&root);
                                shell.reload_project_order_items();
                                shell.prepare_pdf_bundle_state();
                                cx.notify();
                            }
                        });
                        notif_entity.update(app, |notif, cx| notif.dismiss(win, cx));
                    })
                    .into_any_element()
            });
        window.push_notification(notification, cx);
    }

    /// Checks for multiple files sharing a leading numeric prefix in the same folder and warns via `Notification`.
    pub(crate) fn notify_duplicate_numbered_files(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        struct DuplicateOrderNumberNotification;

        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let mut entries: Vec<String> = ws
            .entries()
            .filter_map(|e| {
                let rel = e.relative_path().to_string_lossy().replace('\\', "/");
                is_orderable_doc_path(&rel).then_some(rel)
            })
            .collect();
        entries.sort();

        let Some((num, first, second)) = find_duplicate_numbered_pair(&entries) else {
            return;
        };

        let title = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_DUP_TITLE).with_arg("num", num))
            .to_string();
        let desc = self
            .t(
                &LocalizedMessage::new(keys::PROJ_FILES_DUP_DESC)
                    .with_arg("first", first)
                    .with_arg("second", second),
            )
            .to_string();
        let btn_lbl = self
            .t(&LocalizedMessage::new(keys::PROJ_FILES_VIEW_ORDER))
            .to_string();
        let shell_weak = cx.entity().downgrade();

        let notification = Notification::new()
            .id::<DuplicateOrderNumberNotification>()
            .with_type(NotificationType::Warning)
            .placement(Anchor::BottomRight)
            .title(title)
            .message(desc)
            .content(move |_, _, cx| {
                let shell_weak = shell_weak.clone();
                let notif_entity = cx.entity();
                Button::new("project-order-dup-view-btn")
                    .outline()
                    .xsmall()
                    .label(btn_lbl.clone())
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

    fn prompt_add_order_file(window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let _ = this.update_in(cx, |shell, _, cx| {
                let Some(ws) = shell.workspace.as_ref() else {
                    return;
                };
                let root = ws.root().to_path_buf();
                let mut added_any = false;
                for abs in paths {
                    if let Ok(rel_path) = abs.strip_prefix(&root) {
                        let rel = rel_path.to_string_lossy().replace('\\', "/");
                        if is_orderable_doc_path(&rel) {
                            if let Some(existing) = shell
                                .project_files_items
                                .iter_mut()
                                .find(|item| item.rel_path == rel)
                            {
                                existing.included = true;
                            } else {
                                shell
                                    .project_files_items
                                    .push(build_order_item(&root, &rel, true));
                            }
                            shell.project_files_highlight = Some(rel);
                            added_any = true;
                        }
                    }
                }
                if added_any {
                    shell.project_files_dirty = true;
                    shell.project_files_pending_note = Some(
                        shell
                            .t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_TITLE))
                            .to_string(),
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn render_project_settings(
        &self,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let breadcrumb = format!(
            "{} > {}",
            self.t(&LocalizedMessage::new(keys::IDE_NAV_PROJECT_SETTINGS)),
            self.t(&LocalizedMessage::new(keys::PROJ_FILES_HEADING))
        );
        let heading = self.t(&LocalizedMessage::new(keys::PROJ_FILES_HEADING));
        let subtitle = self.t(&LocalizedMessage::new(keys::PROJ_FILES_SUBTITLE));
        let add_lbl = self.t(&LocalizedMessage::new(keys::PROJ_FILES_ADD_FILE));

        let pending_banner = self.project_files_dirty.then(|| {
            let note = self
                .project_files_pending_note
                .clone()
                .unwrap_or_else(|| {
                    self.t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_TITLE))
                        .to_string()
                });
            let pending_sub = self.t(&LocalizedMessage::new(keys::PROJ_FILES_PENDING_SUBTITLE));
            let apply_lbl = self.t(&LocalizedMessage::new(keys::PROJ_FILES_APPLY_ORDER));
            let cancel_lbl = self.t(&LocalizedMessage::new(keys::PROJ_FILES_CANCEL));
            div()
                .w_full()
                .p_4()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted.opacity(0.6))
                .h_flex()
                .items_start()
                .gap_3()
                .child(
                    div().pt_0p5().child(
                        Icon::new(LucideIcon::Info)
                            .small()
                            .text_color(cx.theme().primary),
                    ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .v_flex()
                        .gap_3()
                        .child(
                            div()
                                .v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(cx.theme().foreground)
                                        .child(note),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(pending_sub),
                                ),
                        )
                        .child(
                            div()
                                .h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("project-files-apply-btn")
                                        .primary()
                                        .small()
                                        .label(apply_lbl)
                                        .on_click(cx.listener(|this, _, win, cx| {
                                            this.apply_project_file_order(win, cx);
                                        })),
                                )
                                .child(
                                    Button::new("project-files-cancel-btn")
                                        .ghost()
                                        .small()
                                        .label(cancel_lbl)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reload_project_order_items();
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
        });

        let mut groups: Vec<(String, Vec<(usize, &ProjectOrderFileItem)>)> = Vec::new();
        for (idx, item) in self.project_files_items.iter().enumerate() {
            if let Some((_, list)) = groups.iter_mut().find(|(f, _)| f == &item.folder) {
                list.push((idx, item));
            } else {
                groups.push((item.folder.clone(), vec![(idx, item)]));
            }
        }

        let mut active_pos = 0_usize;

        let mut sections_col = div().w_full().v_flex().gap_4();
        for (folder, rows) in groups {
            let section_title = folder_section_label(&folder);
            let count_lbl = self.t(
                &LocalizedMessage::new(keys::PROJ_FILES_COUNT)
                    .with_arg("count", i64::try_from(rows.len()).unwrap_or(i64::MAX)),
            );

            let mut card = div()
                .w_full()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted.opacity(0.35))
                .p_3()
                .v_flex()
                .gap_2()
                .child(
                    div()
                        .w_full()
                        .px_1()
                        .pb_1()
                        .h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(cx.theme().foreground)
                                        .child(section_title),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(folder),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(count_lbl),
                        ),
                );

            for (idx, item) in rows {
                if item.included {
                    active_pos += 1;
                }
                let pos_lbl = if item.included {
                    self.t(
                        &LocalizedMessage::new(keys::PROJ_FILES_POS)
                            .with_arg("pos", i64::try_from(active_pos).unwrap_or(i64::MAX)),
                    )
                } else {
                    SharedString::from("—")
                };
                let is_highlighted =
                    self.project_files_highlight.as_deref() == Some(item.rel_path.as_str());
                let drag_payload = DraggedOrderFile {
                    index: idx,
                    file_name: item.file_name.clone(),
                    display_title: item.display_title.clone(),
                };

                let mut row_div = div()
                    .id(("project-order-row", idx))
                    .w_full()
                    .px_3()
                    .py_2()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(if is_highlighted {
                        cx.theme().primary
                    } else {
                        cx.theme().border
                    })
                    .bg(if is_highlighted {
                        cx.theme().primary.opacity(0.08)
                    } else {
                        cx.theme().background
                    })
                    .h_flex()
                    .items_center()
                    .gap_3()
                    .cursor_grab()
                    .on_drag(drag_payload, |dragged, _, _, cx| {
                        let file_name = dragged.file_name.clone();
                        let display_title = dragged.display_title.clone();
                        cx.new(|_| DraggedOrderFilePreview {
                            file_name,
                            display_title,
                        })
                    })
                    .drag_over::<DraggedOrderFile>(|style, _, _, cx| {
                        style
                            .border_color(cx.theme().primary)
                            .bg(cx.theme().primary.opacity(0.06))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DraggedOrderFile, _, cx| {
                        this.move_project_order_item(dragged.index, idx, cx);
                    }))
                    .child(
                        Icon::new(LucideIcon::GripVertical)
                            .xsmall()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(
                        div()
                            .w(px(210.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .truncate()
                            .child(item.file_name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(item.display_title.clone()),
                    )
                    .child(
                        div()
                            .w(px(44.0))
                            .text_right()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(pos_lbl),
                    )
                    .child(
                        Switch::new(("project-order-include", idx))
                            .checked(item.included)
                            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                this.toggle_project_order_item(idx, *checked, cx);
                            })),
                    );

                if !item.included {
                    row_div = row_div.opacity(0.55);
                }

                card = card.child(row_div);
            }

            sections_col = sections_col.child(card);
        }

        let manual_order_card = (!self.project_files_dirty
            && is_manual_order(&self.project_files_items))
        .then(|| {
            let order_title = self.t(&LocalizedMessage::new(keys::PROJ_FILES_MANUAL_ORDER_TITLE));
            let order_desc = self.t(&LocalizedMessage::new(keys::PROJ_FILES_MANUAL_ORDER_DESC));
            let reset_lbl = self.t(&LocalizedMessage::new(keys::PROJ_FILES_RESET_ALPHA));
            div()
                .w_full()
                .p_4()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted.opacity(0.45))
                .h_flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .child(order_title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(order_desc),
                        ),
                )
                .child(
                    Button::new("project-files-reset-alpha-btn")
                        .outline()
                        .small()
                        .label(reset_lbl)
                        .on_click(cx.listener(|this, _, win, cx| {
                            this.reset_project_order_to_name(win, cx);
                        })),
                )
        });

        div()
            .id("project-settings-files-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .bg(cx.theme().background)
            .p_6()
            .child(
                div()
                    .w_full()
                    .max_w(px(860.0))
                    .mx_auto()
                    .v_flex()
                    .gap_5()
                    .child(
                        div()
                            .w_full()
                            .h_flex()
                            .items_start()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(breadcrumb),
                                    )
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(cx.theme().foreground)
                                            .child(heading),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(subtitle),
                                    ),
                            )
                            .child(
                                Button::new("project-files-add-btn")
                                    .outline()
                                    .small()
                                    .icon(LucideIcon::Plus)
                                    .label(add_lbl)
                                    .on_click(cx.listener(|_, _, win, cx| {
                                        Self::prompt_add_order_file(win, cx);
                                    })),
                            ),
                    )
                    .children(pending_banner)
                    .child(sections_col)
                    .children(manual_order_card),
            )
            .into_any_element()
    }
}

pub(crate) fn is_orderable_doc_path(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    if lower.starts_with(".folio/")
        || lower.starts_with("templates/")
        || lower.starts_with("typst/templates/")
        || lower.starts_with("assets/")
        || lower.starts_with("dist/")
        || lower.starts_with("outputs/")
        || lower.starts_with(".agents/")
    {
        return false;
    }
    Path::new(&lower)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| matches!(ext, "md" | "markdown" | "typ"))
}

fn build_order_item(root: &Path, rel: &str, included: bool) -> ProjectOrderFileItem {
    let p = Path::new(rel);
    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(rel)
        .to_owned();
    let folder = p
        .parent()
        .and_then(|d| d.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("root")
        .to_owned();
    let display_title = extract_doc_title(&root.join(rel), &file_name);
    ProjectOrderFileItem {
        rel_path: rel.to_owned(),
        file_name,
        folder,
        display_title,
        included,
    }
}

fn extract_doc_title(abs_path: &Path, fallback_name: &str) -> String {
    if let Ok(raw) = std::fs::read_to_string(abs_path) {
        for line in raw.lines().take(40) {
            let trimmed = line.trim();
            if let Some(h) = trimmed.strip_prefix("# ") {
                let clean = h.trim();
                if !clean.is_empty() {
                    return clean.to_owned();
                }
            }
            if let Some(h) = trimmed.strip_prefix("= ") {
                let clean = h.trim();
                if !clean.is_empty() {
                    return clean.to_owned();
                }
            }
            if let Some(rest) = trimmed.strip_prefix("title:") {
                let clean = rest.trim().trim_end_matches(',').trim_matches('"');
                if !clean.is_empty() {
                    return clean.to_owned();
                }
            }
        }
    }
    Path::new(fallback_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(fallback_name)
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '_')
        .replace(['-', '_'], " ")
}

fn folder_section_label(folder: &str) -> &'static str {
    match folder {
        "front-matter" => "Portada y resumen",
        "chapters" => "Capítulos",
        "content" => "Contenido",
        "markdown" => "Markdown",
        "typst" => "Typst",
        "back-matter" => "Conclusiones y referencias",
        "annexes" => "Anexos",
        _ => "Documentos",
    }
}

fn is_manual_order(items: &[ProjectOrderFileItem]) -> bool {
    items.windows(2).any(|w| {
        w[0].folder == w[1].folder && w[0].file_name > w[1].file_name
    })
}

fn find_duplicate_numbered_pair(sorted_rel_paths: &[String]) -> Option<(String, String, String)> {
    let mut prev: Option<(&str, String, &str)> = None;
    for rel in sorted_rel_paths {
        let p = Path::new(rel);
        let folder = p.parent().and_then(|d| d.to_str()).unwrap_or("");
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or(rel);
        let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            continue;
        }
        if let Some((pf, ref pd, pn)) = prev
            && pf == folder
            && pd == &digits
        {
            return Some((digits, pn.to_owned(), name.to_owned()));
        }
        prev = Some((folder, digits, name));
    }
    None
}

fn part_priority(rel: &str) -> u8 {
    let norm = rel.replace('\\', "/");
    if norm.starts_with("front-matter/") {
        0
    } else if norm.starts_with("chapters/")
        || norm.starts_with("content/")
        || norm.starts_with("markdown/")
        || norm.starts_with("typst/")
        || !norm.contains('/')
    {
        1
    } else if norm.starts_with("back-matter/") {
        2
    } else if norm.starts_with("annexes/") {
        3
    } else {
        4
    }
}

/// Compares two workspace-relative document paths by style part order first, then alphabetically.
pub(crate) fn compare_by_part_and_name(a: &str, b: &str) -> std::cmp::Ordering {
    part_priority(a)
        .cmp(&part_priority(b))
        .then_with(|| a.cmp(b))
}

/// Returns a human-readable summary of files whose order changed in `.folio/pdf.toml` relative to `HEAD`.
pub(crate) fn describe_uncommitted_order_change(ws_root: &Path) -> Option<String> {
    let head_out = std::process::Command::new("git")
        .args(["show", "HEAD:.folio/pdf.toml"])
        .current_dir(ws_root)
        .output()
        .ok()?;
    if !head_out.status.success() {
        return None;
    }
    let head_raw = String::from_utf8(head_out.stdout).ok()?;
    let head_cfg: PdfProjectConfig = toml::from_str(&head_raw).ok()?;
    let cur_cfg = PdfProjectConfig::load_for_workspace(ws_root).ok()?;
    if head_cfg.files == cur_cfg.files {
        return None;
    }

    let moved: Vec<String> = cur_cfg
        .files
        .iter()
        .enumerate()
        .filter_map(|(cur_idx, path)| {
            let old_idx = head_cfg.files.iter().position(|p| p == path);
            if old_idx == Some(cur_idx) {
                None
            } else {
                Some(
                    Path::new(path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(path)
                        .to_owned(),
                )
            }
        })
        .take(4)
        .collect();

    if moved.is_empty() {
        Some(String::new())
    } else {
        Some(moved.join(", "))
    }
}
