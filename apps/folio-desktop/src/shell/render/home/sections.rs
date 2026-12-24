use super::super::*;
use crate::shell::HomeSection;
use folio_agent::infrastructure::threads::format_relative_age;
use folio_settings::i18n::locales::keys;
use gpui_kit::component::Icon;
use gpui_kit::component::badge::Badge;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::gpui::ClickEvent;

impl FolioShell {
    pub(super) fn render_home_projects(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_PROJECTS));
        let empty = self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_EMPTY));
        let open_label = self.t(&LocalizedMessage::new(keys::HOME_QUICK_OPEN_FOLDER));
        let new_label = self.t(&LocalizedMessage::new(keys::HOME_QUICK_NEW_PROJECT));
        let recents = self.config.general.recent_workspaces.clone();

        let actions = div()
            .h_flex()
            .gap_2()
            .child(
                Button::new("home-projects-open")
                    .outline()
                    .small()
                    .icon(IconName::FolderOpen)
                    .label(open_label)
                    .on_click(cx.listener(Self::prompt_open_folder)),
            )
            .child(
                Button::new("home-projects-new")
                    .primary()
                    .small()
                    .icon(IconName::Plus)
                    .label(new_label)
                    .on_click(cx.listener(Self::open_new_project_modal)),
            );

        let list = div()
            .id("home-projects-scroll")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .v_flex()
            .gap_3()
            .when(recents.is_empty(), |el| {
                el.child(
                    div()
                        .w_full()
                        .rounded(cx.theme().radius_lg)
                        .border_1()
                        .border_color(cx.theme().border)
                        .p_6()
                        .text_sm()
                        .text_center()
                        .text_color(cx.theme().muted_foreground)
                        .child(empty),
                )
            })
            .children(recents.into_iter().enumerate().map(|(ix, path)| {
                self.render_home_project_card(ix, &path, cx)
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .h_full()
            .min_h_0()
            .v_flex()
            .gap_4()
            .child(render_section_header(title, actions, cx))
            .child(list)
    }

    fn render_home_project_card(
        &self,
        ix: usize,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_selected = self.home_selected_project.as_deref() == Some(path);
        let header = Self::render_home_project_card_header(ix, path, is_selected, cx);
        let status_label = if is_selected && self.agent_panel.running {
            "Running"
        } else {
            "Idle"
        };

        div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            .overflow_hidden()
            .v_flex()
            .child(header)
            .child(
                div()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(status_label),
            )
            .child(self.render_home_project_card_rows(ix, path, cx))
    }

    fn render_home_project_card_header(
        ix: usize,
        path: &std::path::Path,
        is_selected: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = path.file_name().map_or_else(
            || path.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        let full = path.display().to_string();
        let path_select = path.to_path_buf();
        let path_new = path.to_path_buf();

        div()
            .w_full()
            .px_3()
            .py_2p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .h_flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(Icon::new(IconName::FolderOpen).small())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .v_flex()
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(name),
                                    )
                                    .when(is_selected, |el| el.child(Badge::new().dot())),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(full),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new(("home-proj-card-new", ix))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Plus)
                            .label("New Conversation")
                            .on_click(cx.listener(move |this, _, win, cx| {
                                this.select_home_project(Some(path_new.clone()), cx);
                                let kind = this.agent_panel.current_thread().map_or(
                                    folio_agent::infrastructure::threads::ThreadKind::FolioAgent,
                                    |t| t.kind.clone(),
                                );
                                this.start_new_agent_thread_kind(&kind, win, cx);
                                this.home_section = HomeSection::Compose;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(("home-proj-card-open", ix))
                            .outline()
                            .xsmall()
                            .label("Open")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select_home_project(Some(path_select.clone()), cx);
                                this.home_section = HomeSection::Compose;
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_home_project_card_rows(
        &self,
        ix: usize,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        const INITIAL_VISIBLE: usize = 5;
        let active_thread_id = self.agent_panel.current_thread().map(|t| t.id.as_str());
        let threads: Vec<_> = self
            .agent_panel
            .thread_store
            .threads
            .iter()
            .filter(|t| t.workspace_root == path)
            .collect();
        let total = threads.len();
        if total == 0 {
            return div()
                .px_3()
                .pb_2p5()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("No conversations yet");
        }

        let expanded = self.home_history_expanded_ws.contains(path);
        let visible_count = if expanded {
            total
        } else {
            INITIAL_VISIBLE.min(total)
        };
        let hidden_count = total.saturating_sub(visible_count);
        let path_toggle = path.to_path_buf();

        let mut rows = div().w_full().px_1p5().pb_1p5().v_flex().gap_0p5();
        for (t_ix, thread) in threads.into_iter().take(visible_count).enumerate() {
            let is_active = active_thread_id == Some(thread.id.as_str());
            let tid = thread.id.clone();
            let ws_click = path.to_path_buf();
            let age = format_relative_age(thread.updated_epoch_secs);
            rows = rows.child(
                ListItem::new(("home-proj-thread", ix * 1000 + t_ix))
                    .rounded(cx.theme().radius)
                    .selected(is_active)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        if this.home_selected_project.as_ref() != Some(&ws_click) {
                            this.select_home_project(Some(ws_click.clone()), cx);
                        }
                        this.select_persisted_agent_thread(&tid, win, cx);
                        this.home_section = HomeSection::Compose;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w_full()
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .child(thread.title.clone()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(age),
                            ),
                    ),
            );
        }

        if total > INITIAL_VISIBLE {
            let label = if expanded {
                "Show Less".to_owned()
            } else {
                format!("Show {hidden_count} More")
            };
            rows = rows.child(
                ListItem::new(("home-proj-more", ix))
                    .rounded(cx.theme().radius)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.home_history_expanded_ws.remove(&path_toggle) {
                            this.home_history_expanded_ws.insert(path_toggle.clone());
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(label),
                    ),
            );
        }

        rows
    }

    pub(super) fn render_home_styles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_STYLES));
        let lang = self.default_document_language();

        let action = Button::new("home-styles-settings")
            .outline()
            .small()
            .label(self.t(&LocalizedMessage::new(keys::HOME_NAV_SETTINGS)))
            .on_click(cx.listener(|this, _, win, cx| {
                this.settings_category = SettingsCategory::Appearance;
                this.toggle_settings(&ClickEvent::default(), win, cx);
            }));

        let list = div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .overflow_hidden()
            .v_flex()
            .children(self.available_style_packs.iter().map(|preset| {
                let pid = preset.id.clone();
                let subtitle = format!("{} · {}", preset.paper.to_uppercase(), preset.margin);
                ListItem::new(SharedString::from(format!("home-style-{pid}")))
                    .py_2p5()
                    .px_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.open_home_style_pack(&pid, lang, win, cx);
                    }))
                    .child(render_section_row(preset.label.clone(), subtitle, false, cx))
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .v_flex()
            .gap_4()
            .child(render_section_header(title, action, cx))
            .child(list)
    }

    pub(super) fn render_home_agents(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_AGENTS));
        let options = self.collect_available_agent_options();
        let active_kind = self
            .agent_panel
            .current_thread()
            .map(|t| t.kind.clone());

        let action = Button::new("home-agents-settings")
            .outline()
            .small()
            .icon(IconName::Settings)
            .label(self.t(&LocalizedMessage::new(keys::HOME_NAV_SETTINGS)))
            .on_click(cx.listener(|this, _, win, cx| {
                this.settings_category = SettingsCategory::Agent;
                this.toggle_settings(&ClickEvent::default(), win, cx);
            }));

        let list = div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .overflow_hidden()
            .v_flex()
            .children(options.into_iter().enumerate().map(|(ix, opt)| {
                let active = active_kind.as_ref() == Some(&opt.kind);
                let kind = opt.kind;
                ListItem::new(("home-agent-row", ix))
                    .py_2p5()
                    .px_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .selected(active)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.start_new_agent_thread_kind(&kind, win, cx);
                        this.home_section = HomeSection::Compose;
                        cx.notify();
                    }))
                    .child(render_section_row(opt.label, opt.badge.to_owned(), active, cx))
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .v_flex()
            .gap_4()
            .child(render_section_header(title, action, cx))
            .child(list)
    }
}

fn render_section_header(
    title: SharedString,
    right: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    div()
        .h_flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(cx.theme().foreground)
                .child(title),
        )
        .child(right)
}

fn render_section_row(
    title: String,
    subtitle: String,
    checked: bool,
    cx: &App,
) -> impl IntoElement {
    div()
        .w_full()
        .h_flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .v_flex()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(subtitle),
                ),
        )
        .child(Icon::new(if checked { IconName::Check } else { IconName::ChevronRight }).small())
}
