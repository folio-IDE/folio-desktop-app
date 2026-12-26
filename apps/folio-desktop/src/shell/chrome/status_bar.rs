//! Minimalist, theme-aware desktop App Shell with workspace explorer, editor, and live preview.


use std::time::Duration;

use folio_settings::config::DockSide;
use folio_settings::i18n::locales::keys;
use folio_settings::i18n::LocalizedMessage;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div, px,
};



use super::{FolioShell, SidebarMode};

impl FolioShell {
    #[expect(clippy::too_many_lines)]
    pub(crate) fn render_status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_doc = self.active_doc();
        let has_conflict = active_doc
            .as_ref()
            .is_some_and(|id| self.external_conflicts.contains_key(id));
        let state_label = if has_conflict {
            self.t(&LocalizedMessage::new(keys::EDITOR_STATUS_CONFLICT))
        } else if let Some(err) = &self.status_error {
            SharedString::from(err.clone())
        } else if active_doc.is_some() {
            if self.autosave_task.is_some() && self.active_is_dirty() {
                self.t(&LocalizedMessage::new(keys::EDITOR_STATUS_SAVING))
            } else {
                let key = if self.active_is_dirty() {
                    keys::EDITOR_UNSAVED
                } else {
                    keys::EDITOR_SAVED
                };
                self.t(&LocalizedMessage::new(key))
            }
        } else {
            self.t(&LocalizedMessage::new(keys::SHELL_STATUS_READY))
        };
        let format_label: Option<SharedString> = self.active_format_label().map(Into::into);
        let blame_badge = || {
            if !self.config.general.inline_blame_enabled {
                return None;
            }
            let active_doc = self.active_doc()?;
            let blame = self
                .active_blame
                .as_ref()
                .filter(|b| b.doc_id == active_doc.as_str())?;
            let label = format!("{}, {}", blame.author, blame.relative_time);
            let tooltip = if blame.uncommitted {
                "Uncommitted changes on this line".to_owned()
            } else {
                format!("{} ({})", blame.summary, blame.short_sha)
            };
            Some(
                Button::new("status-bar-git-blame")
                    .ghost()
                    .xsmall()
                    .icon(LucideIcon::GitBranch)
                    .label(SharedString::from(label))
                    .tooltip(tooltip),
            )
        };
        let diag_count = self.unified_diagnostics().len();
        let git_count = self.git_change_count();
        let explorer_active = self.sidebar_open && self.sidebar_mode == SidebarMode::Explorer;
        let git_active = self.sidebar_open && self.sidebar_mode == SidebarMode::SourceControl;
        let settings_active = self.settings_open;

        let tools_dock = div()
            .h_flex()
            .items_center()
            .gap_1()
            .child(
                Button::new("status-dock-explorer")
                    .ghost()
                    .xsmall()
                    .selected(explorer_active)
                    .icon(LucideIcon::FolderTree)
                    .tooltip(self.t(&LocalizedMessage::new(keys::SHELL_EXPLORER_TITLE)))
                    .on_click(cx.listener(Self::show_explorer)),
            )
            .child(
                Button::new("status-dock-terminal")
                    .ghost()
                    .xsmall()
                    .selected(self.terminal_open)
                    .icon(LucideIcon::Terminal)
                    .tooltip(self.t(&LocalizedMessage::new(keys::TERMINAL_ACTION_TOGGLE)))
                    .on_click(cx.listener(Self::toggle_terminal)),
            )
            .child(
                Button::new("status-dock-edit-prediction")
                    .ghost()
                    .xsmall()
                    .selected(self.config.editor.edit_prediction_enabled)
                    .icon(LucideIcon::Sparkles)
                    .label(if self.config.editor.edit_prediction_enabled {
                        "Pred: On"
                    } else {
                        "Pred: Off"
                    })
                    .tooltip("Toggle AI Edit Prediction (Alt+\\ on demand)")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.config.editor.edit_prediction_enabled =
                            !this.config.editor.edit_prediction_enabled;
                        if !this.config.editor.edit_prediction_enabled {
                            this.edit_prediction_suggestion = None;
                            this.edit_prediction_loading = false;
                        }
                        this.persist_config();
                        cx.notify();
                    })),
            )
            .child({
                let diag_hint =
                    self.t(&LocalizedMessage::new(keys::DIAGNOSTICS_ACTION_TOGGLE));
                HoverCard::new("status-dock-diagnostics-hover")
                    .anchor(Anchor::TopLeft)
                    .open_delay(Duration::from_millis(350))
                    .close_delay(Duration::from_millis(150))
                    .trigger(
                        div()
                            .relative()
                            .h_flex()
                            .items_center()
                            .child(
                                Button::new("status-dock-diagnostics")
                                    .ghost()
                                    .xsmall()
                                    .selected(self.diagnostics_open)
                                    .icon(LucideIcon::Bug)
                                    .on_click(cx.listener(Self::toggle_diagnostics)),
                            )
                            .children((diag_count > 0).then(|| {
                                div()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(cx.theme().danger)
                            })),
                    )
                    .content(move |_, _, cx| {
                        div()
                            .v_flex()
                            .gap_1()
                            .min_w(px(170.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().popover_foreground)
                                    .child(format!("{diag_count} active diagnostic(s)")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(diag_hint.clone()),
                            )
                    })
            })
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .child(
                        Button::new("status-dock-git")
                            .ghost()
                            .xsmall()
                            .selected(git_active)
                            .icon(LucideIcon::GitBranch)
                            .tooltip(self.t(&LocalizedMessage::new(keys::GIT_TITLE)))
                            .on_click(cx.listener(Self::toggle_git_view)),
                    )
                    .children((git_count > 0).then(|| {
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().primary)
                            .child(git_count.to_string())
                    })),
            )
            .child(
                Button::new("status-dock-settings")
                    .ghost()
                    .xsmall()
                    .selected(settings_active)
                    .icon(LucideIcon::Settings)
                    .tooltip(self.t(&LocalizedMessage::new(keys::SETTINGS_TITLE)))
                    .on_click(cx.listener(Self::toggle_settings)),
            );

        let cursor_label: Option<SharedString> = self
            .pane_tree
            .focused()
            .and_then(|pid| self.pane_editors.get(&pid))
            .map(|pe| {
                let pos = pe.editor.read(cx).cursor_position();
                self.t(
                    &LocalizedMessage::new(keys::IDE_STATUS_CURSOR)
                        .with_arg("line", pos.line.saturating_add(1).to_string())
                        .with_arg("col", pos.character.saturating_add(1).to_string()),
                )
            });
        let issues_label: Option<SharedString> = (diag_count > 0).then(|| {
            self.t(
                &LocalizedMessage::new(keys::IDE_STATUS_ISSUES)
                    .with_plural_count(i64::try_from(diag_count).unwrap_or(i64::MAX))
                    .with_arg("count", diag_count.to_string()),
            )
        });
        let preview_status = match &self.preview {
            crate::authoring::preview::PreviewContent::Compiling => Some((
                false,
                self.t(&LocalizedMessage::new(keys::IDE_STATUS_PREVIEW_COMPILING)),
            )),
            crate::authoring::preview::PreviewContent::Pages(_)
            | crate::authoring::preview::PreviewContent::LazyPdf { .. }
            | crate::authoring::preview::PreviewContent::Markdown(_) => Some((
                true,
                self.t(
                    &LocalizedMessage::new(keys::IDE_STATUS_PREVIEW_OK).with_arg("ms", "18"),
                ),
            )),
            _ => None,
        };
        let branch_label: Option<SharedString> =
            self.git_branch.as_deref().map(|b| b.to_owned().into());

        let agent_dock_btns = self.workspace.is_some().then(|| {
            div()
                .h_flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new("status-dock-agent-threads")
                        .ghost()
                        .xsmall()
                        .selected(self.agent_panel.threads_open)
                        .icon(LucideIcon::PanelLeft)
                        .tooltip("Threads sidebar")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.agent_panel.threads_open = !this.agent_panel.threads_open;
                            if this.agent_panel.threads_open {
                                this.agent_panel.open = true;
                            }
                            this.agent_panel.new_thread_menu_open = false;
                            this.agent_panel.settings_menu_open = false;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("status-dock-agent")
                        .ghost()
                        .xsmall()
                        .selected(self.agent_panel.open)
                        .icon(LucideIcon::Sparkles)
                        .tooltip(self.t(&LocalizedMessage::new(keys::AGENT_PANEL_TITLE)))
                        .on_click(cx.listener(Self::toggle_agent_panel)),
                )
        });

        let doc_stats_left = self.doc_viewer_open.then(|| {
            let pages = self.pdf_studio.page_count;
            let chapters = self.pdf_studio.entries.iter().filter(|e| e.included).count();
            let words: usize = self.workspace.as_ref().map_or(0, |ws| {
                self.pdf_studio
                    .entries
                    .iter()
                    .filter(|e| e.included)
                    .filter_map(|e| {
                        let id = folio_kernel::DocumentId::from_path(&e.relative_path);
                        ws.buffer(&id)
                            .map(folio_authoring::workspace::DocumentBuffer::text)
                            .or_else(|| {
                                std::fs::read_to_string(ws.root().join(&e.relative_path)).ok()
                            })
                    })
                    .map(|txt| txt.split_whitespace().count())
                    .sum()
            });
            let pages_lbl = self.t(
                &LocalizedMessage::new(keys::IDE_STATUS_PAGES)
                    .with_plural_count(i64::try_from(pages).unwrap_or(i64::MAX))
                    .with_arg("count", pages.to_string()),
            );
            let chapters_lbl = self.t(
                &LocalizedMessage::new(keys::IDE_STATUS_CHAPTERS)
                    .with_plural_count(i64::try_from(chapters).unwrap_or(i64::MAX))
                    .with_arg("count", chapters.to_string()),
            );
            let words_lbl = self.t(
                &LocalizedMessage::new(keys::IDE_STATUS_WORDS)
                    .with_plural_count(i64::try_from(words).unwrap_or(i64::MAX))
                    .with_arg("count", words.to_string()),
            );
            div()
                .h_flex()
                .items_center()
                .gap_3()
                .child(pages_lbl)
                .child(chapters_lbl)
                .child(words_lbl)
        });

        let status_left_meta = div()
            .h_flex()
            .items_center()
            .gap_3()
            .when_some(doc_stats_left, gpui_kit::ParentElement::child)
            .when(!self.doc_viewer_open, |el| {
                el.children(format_label)
                    .children(cursor_label)
                    .child(state_label)
            })
            .children(issues_label.map(|lbl| {
                Button::new("status-issues-pill")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(LucideIcon::TriangleAlert).text_color(cx.theme().warning))
                    .label(lbl)
                    .on_click(cx.listener(Self::toggle_diagnostics))
            }))
            .children((!self.doc_viewer_open).then(blame_badge).flatten());

        let status_right_meta = div()
            .h_flex()
            .items_center()
            .gap_3()
            .children(preview_status.map(|(ok, lbl)| {
                div()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Icon::new(if ok {
                            IconName::Check
                        } else {
                            IconName::Loader
                        })
                        .xsmall()
                        .text_color(if ok {
                            cx.theme().success
                        } else {
                            cx.theme().muted_foreground
                        }),
                    )
                    .child(lbl)
            }))
            .children(branch_label.map(|br| {
                div()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    .child(Icon::new(LucideIcon::GitBranch).xsmall())
                    .child(br)
            }));

        let (left_group, right_group) = match self.config.agent.dock_side {
            DockSide::Right => (
                div()
                    .h_flex()
                    .items_center()
                    .gap_3()
                    .child(tools_dock)
                    .child(status_left_meta),
                div()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(status_right_meta)
                    .children(agent_dock_btns),
            ),
            DockSide::Left => (
                div()
                    .h_flex()
                    .items_center()
                    .gap_3()
                    .children(agent_dock_btns)
                    .child(status_left_meta),
                div()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(status_right_meta)
                    .child(tools_dock),
            ),
        };

        StatusBar::new()
            .h(px(28.0))
            .w_full()
            .px_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().sidebar)
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .left(left_group)
            .right(right_group)
    }
}
