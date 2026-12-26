use folio_agent::application::proposal::parse_document_proposal;
use folio_agent::infrastructure::threads::ThreadKind;
use folio_authoring::workspace::{
    DocumentLanguage, ProjectArchitecture, ProjectLayout, StylePreset,
};
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    PathPromptOptions, Styled as _, Window, div, px,
};

use crate::agent::panel::AgentChatEntry;
use crate::shell::{FolioShell, HomeSection};

use super::{slugify_prompt_project, unique_project_dir_name};

impl FolioShell {
    pub(crate) fn open_document_proposal(
        &mut self,
        prompt: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let style_pairs: Vec<(String, String)> = self
            .available_style_packs
            .iter()
            .map(|p| (p.id.clone(), p.label.clone()))
            .collect();
        let parsed = parse_document_proposal(&prompt, &style_pairs);

        self.proposal_prompt_text = prompt.clone();
        self.proposal_layout = self.new_project_layout;
        self.proposal_error = None;

        if let Some(matched_id) = parsed.matched_style_id {
            self.proposal_preset_id = matched_id;
            self.proposal_style_detected = true;
            self.proposal_missing_style = None;
        } else {
            self.proposal_preset_id = if self
                .available_style_packs
                .iter()
                .any(|p| p.id == self.new_project_preset_id)
            {
                self.new_project_preset_id.clone()
            } else {
                self.available_style_packs
                    .first()
                    .map_or_else(|| "default".to_owned(), |p| p.id.clone())
            };
            self.proposal_style_detected = false;
            self.proposal_missing_style = parsed.missing_requested_style;
        }

        if let Some(lang_code) = parsed.detected_language {
            self.proposal_language = if lang_code == "en" {
                DocumentLanguage::En
            } else {
                DocumentLanguage::Es
            };
            self.proposal_language_detected = true;
        } else {
            self.proposal_language = self.default_document_language();
            self.proposal_language_detected = false;
        }

        self.proposal_parent_dir = self.new_project_parent_dir.clone();
        let suggested_name =
            unique_project_dir_name(&self.proposal_parent_dir, &slugify_prompt_project(&prompt));
        self.proposal_name_input.update(cx, |state, cx| {
            state.set_value(suggested_name, window, cx);
        });

        self.sync_proposal_preview_tree(cx);
        self.home_section = HomeSection::DocumentProposal;
        cx.notify();
    }

    pub(crate) fn sync_proposal_preview_tree(&mut self, cx: &mut Context<Self>) {
        let labels = self.new_project_preview_labels();
        let items = crate::authoring::new_project_modal::build_new_project_preview_items(
            ProjectArchitecture::Hybrid,
            self.proposal_layout,
            &labels,
        );
        self.proposal_preview_tree.update(cx, |tree_state, cx| {
            tree_state.set_items(items, cx);
        });
    }

    pub(crate) fn prompt_proposal_parent_dir(
        &mut self,
        _: &gpui_kit::gpui::ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt_title = self.t(&LocalizedMessage::new(keys::PROPOSAL_CHANGE));
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt_title),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |shell, cx| {
                shell.proposal_parent_dir = path;
                cx.notify();
            });
        })
        .detach();
    }

    fn connected_proposal_agent_label(&self) -> Option<String> {
        let kind = self
            .agent_panel
            .current_thread()
            .map(|t| t.kind.clone())
            .unwrap_or(ThreadKind::FolioAgent);

        match kind {
            ThreadKind::AcpAgent { id, name } => {
                let installed = self.agent_panel.installed_acp_ids.contains(&id)
                    || self.agent_panel.acp_registry.iter().any(|a| {
                        a.id == id
                            && folio_extensions::infrastructure::acp_registry::resolve_installed_acp_command(a)
                                .is_some()
                    });
                installed.then_some(name)
            }
            ThreadKind::ExternalAgent { command, name } => self
                .agent_panel
                .external_agents
                .iter()
                .any(|a| a.command == command && a.installed)
                .then_some(name),
            ThreadKind::FolioAgent => {
                let provider = self.config.agent.provider.trim();
                let has_creds = !provider.is_empty()
                    && (provider.eq_ignore_ascii_case("ollama")
                        || self
                            .config
                            .agent
                            .api_key
                            .as_deref()
                            .is_some_and(|k| !k.trim().is_empty()));
                has_creds.then(|| "Folio AI".to_owned())
            }
            ThreadKind::Terminal => None,
        }
    }

    pub(crate) fn accept_document_proposal(
        &mut self,
        with_agent: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let raw_name = self.proposal_name_input.read(cx).value().trim().to_owned();
        let project_name = if raw_name.is_empty() {
            unique_project_dir_name(
                &self.proposal_parent_dir,
                &slugify_prompt_project(&self.proposal_prompt_text),
            )
        } else {
            raw_name
        };
        let preset = self
            .available_style_packs
            .iter()
            .find(|p| p.id == self.proposal_preset_id)
            .or_else(|| self.available_style_packs.first())
            .cloned()
            .unwrap_or_else(|| StylePreset {
                id: "default".to_owned(),
                label: "Default".to_owned(),
                style_typ_source: None,
                paper: "a4".to_owned(),
                margin: "normal".to_owned(),
            });

        match folio_authoring::workspace::scaffold_preset_project(
            &self.proposal_parent_dir,
            &project_name,
            &preset,
            self.proposal_language,
            self.proposal_layout,
            true,
        ) {
            Ok(result) => {
                self.new_project_preset_id = preset.id.clone();
                self.new_project_layout = self.proposal_layout;
                self.new_project_parent_dir = self.proposal_parent_dir.clone();
                self.proposal_error = None;
                let prompt_to_send = self.proposal_prompt_text.clone();

                self.load_workspace(&result.root, window, cx);
                self.open_document_path(&result.entry_file, window, cx);
                self.editor_workspace_mode = true;
                self.home_section = HomeSection::Compose;

                // Criterion 6: Associate the starting conversation with the new project and persist it.
                {
                    let thread = self.agent_panel.current_thread_mut();
                    thread.workspace_root = result.root.clone();
                    if !with_agent && !prompt_to_send.trim().is_empty() {
                        thread.entries.push(AgentChatEntry::User {
                            text: prompt_to_send.clone(),
                            files: Vec::new(),
                        });
                    }
                }
                self.persist_active_agent_thread();

                if with_agent {
                    self.agent_panel.open = true;
                    self.agent_prompt_input.update(cx, |state, cx| {
                        state.set_value(prompt_to_send, window, cx);
                    });
                    self.send_agent_prompt(window, cx);
                } else {
                    self.agent_prompt_input.update(cx, |state, cx| {
                        state.set_value("", window, cx);
                    });
                }
                cx.notify();
            }
            Err(err) => {
                self.proposal_error = Some(err.to_string());
                cx.notify();
            }
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn render_home_document_proposal(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let connected_agent = self.connected_proposal_agent_label();
        let style_sub_key = if self.proposal_style_detected {
            keys::PROPOSAL_STYLE_DETECTED
        } else {
            keys::PROPOSAL_STYLE_LAST_USED
        };
        let lang_sub_key = if self.proposal_language_detected {
            keys::PROPOSAL_LANGUAGE_DETECTED
        } else {
            keys::PROPOSAL_LANGUAGE_FOLIO
        };

        let missing_style_reveal = super::motion::reveal_presence(
            "proposal-missing-style-reveal",
            self.proposal_missing_style.is_some(),
            |_cx| {
                let missing = self.proposal_missing_style.clone().unwrap_or_default();
                let msg = self.t(
                    &LocalizedMessage::new(keys::PROPOSAL_STYLE_MISSING_ALERT)
                        .with_arg("style", missing),
                );
                Alert::warning("proposal-missing-style-alert", msg).into_any_element()
            },
            window,
            cx,
        );
        let err_reveal = super::motion::reveal_presence(
            "proposal-err-reveal",
            self.proposal_error.is_some(),
            |_| {
                let err = self.proposal_error.clone().unwrap_or_default();
                Alert::error("proposal-err-alert", err).into_any_element()
            },
            window,
            cx,
        );
        let no_ai_reveal = super::motion::reveal_presence(
            "proposal-no-ai-reveal",
            connected_agent.is_none(),
            |_cx| {
                Alert::info(
                    "proposal-no-ai-alert",
                    self.t(&LocalizedMessage::new(keys::PROPOSAL_NO_AI_DESC)),
                )
                .title(self.t(&LocalizedMessage::new(keys::PROPOSAL_NO_AI_TITLE)))
                .into_any_element()
            },
            window,
            cx,
        );

        let right_col = self.render_proposal_structure_panel(cx);

        div()
            .w_full()
            .max_w(px(960.0))
            .h_full()
            .min_h_0()
            .v_flex()
            .gap_4()
            .child(
                div()
                    .v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().foreground)
                            .child(self.t(&LocalizedMessage::new(keys::PROPOSAL_TITLE))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.t(&LocalizedMessage::new(keys::PROPOSAL_SUBTITLE))),
                    ),
            )
            .child(
                div()
                    .id("proposal-scroll")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .h_flex()
                    .items_start()
                    .gap_6()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .v_flex()
                            .gap_4()
                            .child(
                        div()
                            .w_full()
                            .v_flex()
                            .gap_1p5()
                            .p_3()
                            .rounded(cx.theme().radius_lg)
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().secondary)
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(cx.theme().muted_foreground)
                                            .child(self.t(&LocalizedMessage::new(
                                                keys::PROPOSAL_REQUEST_LABEL,
                                            ))),
                                    )
                                    .child(
                                        Button::new("proposal-change-prompt")
                                            .ghost()
                                            .xsmall()
                                            .label(self.t(&LocalizedMessage::new(
                                                keys::PROPOSAL_CHANGE,
                                            )))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let draft = this.proposal_prompt_text.clone();
                                                this.agent_prompt_input.update(cx, |state, cx| {
                                                    state.set_value(draft, window, cx);
                                                });
                                                this.home_section = HomeSection::Compose;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().foreground)
                                    .child(self.proposal_prompt_text.clone()),
                            ),
                    )
                    .children(missing_style_reveal)
                    .child(
                        div()
                            .w_full()
                            .v_flex()
                            .gap_3()
                            .p_4()
                            .rounded(cx.theme().radius_lg)
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().secondary)
                            .child(
                                div()
                                    .h_flex()
                                    .items_start()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .w(px(170.0))
                                            .flex_shrink_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_STYLE_LABEL,
                                                    ))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        style_sub_key,
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div().flex_1().h_flex().flex_wrap().gap_1p5().children(
                                            self.available_style_packs.iter().enumerate().map(
                                                |(ix, preset)| {
                                                    let pid = preset.id.clone();
                                                    let selected =
                                                        self.proposal_preset_id == preset.id;
                                                    let btn = Button::new(("proposal-style", ix))
                                                        .small();
                                                    let btn = if selected {
                                                        btn.primary()
                                                    } else {
                                                        btn.outline()
                                                    };
                                                    btn.label(preset.label.clone()).on_click(
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.proposal_preset_id = pid.clone();
                                                            this.proposal_style_detected = false;
                                                            cx.notify();
                                                        }),
                                                    )
                                                },
                                            ),
                                        ),
                                    ),
                            )
                            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                            .child(
                                div()
                                    .h_flex()
                                    .items_start()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .w(px(170.0))
                                            .flex_shrink_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::CONVERT_LAYOUT_LABEL,
                                                    ))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        match self.proposal_layout {
                                                            ProjectLayout::Academic => {
                                                                keys::CONVERT_LAYOUT_ACADEMIC_DESC
                                                            }
                                                            ProjectLayout::Simple => {
                                                                keys::CONVERT_LAYOUT_SIMPLE_DESC
                                                            }
                                                        },
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div().flex_1().h_flex().gap_2().children(
                                            ProjectLayout::ALL.into_iter().enumerate().map(
                                                |(ix, layout)| {
                                                    let selected = self.proposal_layout == layout;
                                                    let label_key = match layout {
                                                        ProjectLayout::Academic => {
                                                            keys::CONVERT_LAYOUT_ACADEMIC
                                                        }
                                                        ProjectLayout::Simple => {
                                                            keys::CONVERT_LAYOUT_SIMPLE
                                                        }
                                                    };
                                                    let btn = Button::new(("proposal-layout", ix))
                                                        .small();
                                                    let btn = if selected {
                                                        btn.primary()
                                                    } else {
                                                        btn.outline()
                                                    };
                                                    btn.label(
                                                        self.t(&LocalizedMessage::new(label_key)),
                                                    )
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.proposal_layout = layout;
                                                            this.sync_proposal_preview_tree(cx);
                                                            cx.notify();
                                                        },
                                                    ))
                                                },
                                            ),
                                        ),
                                    ),
                            )
                            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .w(px(170.0))
                                            .flex_shrink_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_LANGUAGE_LABEL,
                                                    ))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        lang_sub_key,
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .h_flex()
                                            .gap_2()
                                            .child({
                                                let btn = Button::new("proposal-lang-es").small();
                                                let btn = if self.proposal_language
                                                    == DocumentLanguage::Es
                                                {
                                                    btn.primary()
                                                } else {
                                                    btn.outline()
                                                };
                                                btn.label(self.t(&LocalizedMessage::new(
                                                    keys::CONVERT_DOC_LANG_ES,
                                                )))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.proposal_language = DocumentLanguage::Es;
                                                    this.proposal_language_detected = false;
                                                    cx.notify();
                                                }))
                                            })
                                            .child({
                                                let btn = Button::new("proposal-lang-en").small();
                                                let btn = if self.proposal_language
                                                    == DocumentLanguage::En
                                                {
                                                    btn.primary()
                                                } else {
                                                    btn.outline()
                                                };
                                                btn.label(self.t(&LocalizedMessage::new(
                                                    keys::CONVERT_DOC_LANG_EN,
                                                )))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.proposal_language = DocumentLanguage::En;
                                                    this.proposal_language_detected = false;
                                                    cx.notify();
                                                }))
                                            }),
                                    ),
                            )
                            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .w(px(170.0))
                                            .flex_shrink_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_NAME_LABEL,
                                                    ))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_NAME_HINT,
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(Input::new(&self.proposal_name_input).small()),
                                    ),
                            )
                            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .w(px(170.0))
                                            .flex_shrink_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_LOCATION_LABEL,
                                                    ))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_LOCATION_HINT,
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .h_flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .h_flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .px_2p5()
                                                    .py_1p5()
                                                    .rounded(cx.theme().radius)
                                                    .border_1()
                                                    .border_color(cx.theme().border)
                                                    .bg(cx.theme().background)
                                                    .child(
                                                        Icon::new(IconName::FolderOpen)
                                                            .xsmall()
                                                            .text_color(
                                                                cx.theme().muted_foreground,
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .truncate()
                                                            .text_xs()
                                                            .text_color(cx.theme().foreground)
                                                            .child(
                                                                self.proposal_parent_dir
                                                                    .display()
                                                                    .to_string(),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                Button::new("proposal-change-dir")
                                                    .outline()
                                                    .small()
                                                    .label(self.t(&LocalizedMessage::new(
                                                        keys::PROPOSAL_CHANGE,
                                                    )))
                                                    .on_click(
                                                        cx.listener(Self::prompt_proposal_parent_dir),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .children(err_reveal)
                    .children(no_ai_reveal),
                    )
                    .child(right_col),
            )
            .child(if let Some(agent_name) = connected_agent {
                let footer_msg = self.t(
                    &LocalizedMessage::new(keys::PROPOSAL_AGENT_FOOTER)
                        .with_arg("agent", agent_name),
                );
                div()
                    .w_full()
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .pt_2()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(Icon::new(LucideIcon::Sparkles).xsmall())
                            .child(footer_msg),
                    )
                    .child(
                        div()
                            .h_flex()
                            .gap_2()
                            .child(
                                Button::new("proposal-cancel")
                                    .ghost()
                                    .small()
                                    .label(self.t(&LocalizedMessage::new(keys::CONVERT_BTN_CANCEL)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.home_section = HomeSection::Compose;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("proposal-accept")
                                    .primary()
                                    .small()
                                    .label(self.t(&LocalizedMessage::new(
                                        keys::PROPOSAL_CREATE_AND_START,
                                    )))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.accept_document_proposal(true, window, cx);
                                    })),
                            ),
                    )
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .h_flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(
                        Button::new("proposal-cancel-no-ai")
                            .ghost()
                            .small()
                            .label(self.t(&LocalizedMessage::new(keys::CONVERT_BTN_CANCEL)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.home_section = HomeSection::Compose;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("proposal-connect-ai")
                            .outline()
                            .small()
                            .label(self.t(&LocalizedMessage::new(keys::PROPOSAL_NO_AI_CONNECT)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                let draft = this.proposal_prompt_text.clone();
                                this.agent_prompt_input.update(cx, |state, cx| {
                                    state.set_value(draft, window, cx);
                                });
                                this.home_section = HomeSection::Agents;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("proposal-create-manual")
                            .primary()
                            .small()
                            .label(self.t(&LocalizedMessage::new(keys::PROPOSAL_CREATE_MANUAL)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.accept_document_proposal(false, window, cx);
                            })),
                    )
                    .into_any_element()
            })
    }

    fn render_proposal_structure_panel(&self, cx: &gpui_kit::gpui::App) -> impl IntoElement {
        div()
            .w(px(320.0))
            .flex_shrink_0()
            .child(
                crate::authoring::new_project_modal::render_project_structure_tree_box(
                    &self.proposal_preview_tree,
                    "proposal-tree-row",
                    self.t(&LocalizedMessage::new(keys::CONVERT_LAYOUT_LABEL)),
                    self.t(&LocalizedMessage::new(keys::PROJECT_NEW_PREVIEW_HINT)),
                    cx,
                ),
            )
    }
}
