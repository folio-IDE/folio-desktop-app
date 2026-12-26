use folio_agent::application::guardrails::{
    PromptLocale, WorkspaceGuardSnapshot, build_convert_folder_prompt,
};
use folio_agent::application::migration::{
    FolderEntryKind, FolderScanReport, scan_folder_for_conversion,
};
use folio_agent::infrastructure::skills::ensure_essential_folio_skills;
use folio_authoring::workspace::{
    DocumentLanguage, ProjectLayout, StylePreset, prepare_style_structure_in_folder,
};
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{Disableable as _, StyledExt as _};
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, WindowExt as _};
use gpui_kit::gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    PathPromptOptions, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_kit::prelude::FluentBuilder as _;

use crate::shell::{FolioShell, HomeSection};

impl FolioShell {
    pub(crate) fn open_convert_folder_view(&mut self, cx: &mut Context<Self>) {
        self.convert_folder_offline_files.clear();
        if !self
            .available_style_packs
            .iter()
            .any(|p| p.id == self.convert_folder_preset_id)
            && let Some(first) = self.available_style_packs.first()
        {
            self.convert_folder_preset_id = first.id.clone();
        }
        self.home_section = HomeSection::ConvertFolder;
        cx.notify();
    }

    pub(crate) fn prompt_convert_folder_pick(
        &mut self,
        _: &gpui_kit::gpui::ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt_title = self.t(&LocalizedMessage::new(keys::CONVERT_FOLDER_CHOOSE));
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
            let scan = scan_folder_for_conversion(&path);
            let _ = this.update(cx, |shell, cx| {
                shell.convert_folder_path = Some(path);
                shell.convert_folder_scan = Some(scan);
                shell.convert_folder_offline_files.clear();
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delegate_convert_folder_to_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder_path) = self.convert_folder_path.clone() else {
            return;
        };
        let scan = self
            .convert_folder_scan
            .clone()
            .unwrap_or_else(|| scan_folder_for_conversion(&folder_path));
        let preset = self.selected_convert_preset();

        // Automatically install essential Folio skills (AGENTS.md, folio-project-migration,
        // folio-design-system, etc.) into the target folder before delegating to the agent.
        let _ = ensure_essential_folio_skills(&folder_path);

        self.external_agent_snapshot = Some(WorkspaceGuardSnapshot::capture(&folder_path));

        let lang_code = match self.convert_folder_language {
            DocumentLanguage::Es => "es",
            DocumentLanguage::En => "en",
        };
        let prompt = build_convert_folder_prompt(
            &preset.id,
            &preset.label,
            self.convert_folder_layout == ProjectLayout::Academic,
            lang_code,
            self.adapt_prompt_locale,
            &scan,
        );

        self.select_home_project(Some(folder_path), cx);
        self.agent_panel.active_skill = Some("folio-project-migration".to_owned());
        self.agent_prompt_input.update(cx, |state, cx| {
            state.set_value(prompt, window, cx);
        });
        self.home_section = HomeSection::Compose;
        cx.notify();
    }

    pub(crate) fn prepare_convert_folder_offline(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder_path) = self.convert_folder_path.clone() else {
            return;
        };
        let scan = self
            .convert_folder_scan
            .clone()
            .unwrap_or_else(|| scan_folder_for_conversion(&folder_path));
        let preset = self.selected_convert_preset();

        self.external_agent_snapshot = Some(WorkspaceGuardSnapshot::capture(&folder_path));

        match prepare_style_structure_in_folder(
            &folder_path,
            &preset,
            self.convert_folder_language,
            self.convert_folder_layout,
        ) {
            Ok(_) => {
                self.convert_folder_offline_files = scan.markdown_files.clone();
                self.convert_folder_scan = Some(scan_folder_for_conversion(&folder_path));
                let title = self.t(&LocalizedMessage::new(keys::CONVERT_OFFLINE_TITLE));
                let desc = self.t(&LocalizedMessage::new(keys::CONVERT_OFFLINE_DESC));
                window.push_notification(Notification::info(desc).title(title), cx);
            }
            Err(err) => {
                self.status_error = Some(err.to_string());
                window.push_notification(Notification::error(err.to_string()), cx);
            }
        }
        cx.notify();
    }

    fn selected_convert_preset(&self) -> StylePreset {
        self.available_style_packs
            .iter()
            .find(|p| p.id == self.convert_folder_preset_id)
            .or_else(|| self.available_style_packs.first())
            .cloned()
            .unwrap_or_else(|| StylePreset {
                id: "apa7".to_owned(),
                label: "APA 7".to_owned(),
                style_typ_source: None,
                paper: "letter".to_owned(),
                margin: "normal".to_owned(),
            })
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn render_home_convert_folder(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let path_display = self.convert_folder_path.as_ref().map_or_else(
            || self.t(&LocalizedMessage::new(keys::CONVERT_FOLDER_NONE)).to_string(),
            |p| p.display().to_string(),
        );
        let scan = self.convert_folder_scan.as_ref();
        let can_convert = self.convert_folder_path.is_some();

        let left_col = div()
            .flex_1()
            .min_w_0()
            .v_flex()
            .gap_4()
            .child(
                div()
                    .v_flex()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_FOLDER_LABEL))),
                    )
                    .child(
                        div()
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
                                    .px_3()
                                    .py_2()
                                    .rounded(cx.theme().radius)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .bg(cx.theme().background)
                                    .child(
                                        Icon::new(IconName::FolderOpen)
                                            .small()
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .truncate()
                                            .text_sm()
                                            .text_color(if self.convert_folder_path.is_some() {
                                                cx.theme().foreground
                                            } else {
                                                cx.theme().muted_foreground
                                            })
                                            .child(path_display),
                                    ),
                            )
                            .child(
                                Button::new("convert-folder-pick")
                                    .outline()
                                    .small()
                                    .label(self.t(&LocalizedMessage::new(
                                        keys::CONVERT_FOLDER_CHOOSE,
                                    )))
                                    .on_click(cx.listener(Self::prompt_convert_folder_pick)),
                            ),
                    )
                    .when_some(scan, |el, report| {
                        let compliant = report.structure.is_folio_compliant;
                        let badge = if compliant {
                            Tag::success().xsmall().outline().child(
                                self.t(&LocalizedMessage::new(keys::CONVERT_FOLDER_COMPLIANT)),
                            )
                        } else {
                            Tag::warning().xsmall().outline().child(
                                self.t(&LocalizedMessage::new(
                                    keys::CONVERT_FOLDER_NEEDS_ADAPTATION,
                                )),
                            )
                        };
                        el.child(div().h_flex().items_center().gap_2().pt_0p5().child(badge))
                    }),
            )
            .child(
                div()
                    .v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_STYLE_LABEL))),
                    )
                    .child(
                        div().v_flex().gap_2().children(
                            self.available_style_packs.iter().enumerate().map(|(ix, preset)| {
                                let pid = preset.id.clone();
                                let selected = self.convert_folder_preset_id == preset.id;
                                let desc = self.t(
                                    &LocalizedMessage::new(keys::CONVERT_STYLE_META)
                                        .with_arg("label", preset.label.clone())
                                        .with_arg("paper", preset.paper.to_uppercase())
                                        .with_arg("margin", preset.margin.clone()),
                                );
                                div()
                                    .id(("convert-style", ix))
                                    .w_full()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .px_3()
                                    .py_2p5()
                                    .rounded(cx.theme().radius)
                                    .border_1()
                                    .border_color(if selected {
                                        cx.theme().primary
                                    } else {
                                        cx.theme().border
                                    })
                                    .bg(if selected {
                                        cx.theme().primary.opacity(0.08)
                                    } else {
                                        cx.theme().background
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.convert_folder_preset_id = pid.clone();
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .h_flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                Icon::new(LucideIcon::FileText)
                                                    .small()
                                                    .text_color(cx.theme().muted_foreground),
                                            )
                                            .child(
                                                div()
                                                    .v_flex()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(cx.theme().foreground)
                                                            .child(preset.label.clone()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(desc),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Icon::new(if selected {
                                            LucideIcon::CircleCheck
                                        } else {
                                            LucideIcon::Circle
                                        })
                                        .small()
                                        .text_color(if selected {
                                            cx.theme().primary
                                        } else {
                                            cx.theme().muted_foreground
                                        }),
                                    )
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_LAYOUT_LABEL))),
                    )
                    .child(
                        div().h_flex().gap_2().children(
                            ProjectLayout::ALL.into_iter().enumerate().map(|(ix, layout)| {
                                let selected = self.convert_folder_layout == layout;
                                let (title_key, desc_key) = match layout {
                                    ProjectLayout::Academic => (
                                        keys::CONVERT_LAYOUT_ACADEMIC,
                                        keys::CONVERT_LAYOUT_ACADEMIC_DESC,
                                    ),
                                    ProjectLayout::Simple => (
                                        keys::CONVERT_LAYOUT_SIMPLE,
                                        keys::CONVERT_LAYOUT_SIMPLE_DESC,
                                    ),
                                };
                                div()
                                    .id(("convert-layout", ix))
                                    .flex_1()
                                    .min_w_0()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_3()
                                    .py_2()
                                    .rounded(cx.theme().radius)
                                    .border_1()
                                    .border_color(if selected {
                                        cx.theme().primary
                                    } else {
                                        cx.theme().border
                                    })
                                    .bg(if selected {
                                        cx.theme().primary.opacity(0.08)
                                    } else {
                                        cx.theme().background
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.convert_folder_layout = layout;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .v_flex()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(cx.theme().foreground)
                                                    .child(self.t(&LocalizedMessage::new(title_key))),
                                            )
                                            .child(
                                                div()
                                                    .truncate()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(self.t(&LocalizedMessage::new(desc_key))),
                                            ),
                                    )
                                    .child(
                                        Icon::new(if selected {
                                            LucideIcon::CircleCheck
                                        } else {
                                            LucideIcon::Circle
                                        })
                                        .small()
                                        .text_color(if selected {
                                            cx.theme().primary
                                        } else {
                                            cx.theme().muted_foreground
                                        }),
                                    )
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .h_flex()
                    .flex_wrap()
                    .items_start()
                    .gap_6()
                    .child(
                        div()
                            .v_flex()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(cx.theme().foreground)
                                    .child(
                                        self.t(&LocalizedMessage::new(keys::CONVERT_DOC_LANG_LABEL)),
                                    ),
                            )
                            .child(
                                div()
                                    .h_flex()
                                    .gap_2()
                                    .child({
                                        let btn = Button::new("convert-lang-es").small();
                                        let btn = if self.convert_folder_language == DocumentLanguage::Es {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        };
                                        btn.label(
                                            self.t(&LocalizedMessage::new(keys::CONVERT_DOC_LANG_ES)),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.convert_folder_language = DocumentLanguage::Es;
                                            cx.notify();
                                        }))
                                    })
                                    .child({
                                        let btn = Button::new("convert-lang-en").small();
                                        let btn = if self.convert_folder_language == DocumentLanguage::En {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        };
                                        btn.label(
                                            self.t(&LocalizedMessage::new(keys::CONVERT_DOC_LANG_EN)),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.convert_folder_language = DocumentLanguage::En;
                                            cx.notify();
                                        }))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .v_flex()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(cx.theme().foreground)
                                    .child(
                                        self.t(&LocalizedMessage::new(
                                            keys::CONVERT_PROMPT_LANG_LABEL,
                                        )),
                                    ),
                            )
                            .child(
                                div()
                                    .h_flex()
                                    .gap_2()
                                    .child({
                                        let btn = Button::new("convert-prompt-en").small();
                                        let btn = if self.adapt_prompt_locale == PromptLocale::En {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        };
                                        btn.label("EN")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.adapt_prompt_locale = PromptLocale::En;
                                                cx.notify();
                                            }))
                                    })
                                    .child({
                                        let btn = Button::new("convert-prompt-es").small();
                                        let btn = if self.adapt_prompt_locale == PromptLocale::Es {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        };
                                        btn.label("ES")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.adapt_prompt_locale = PromptLocale::Es;
                                                cx.notify();
                                            }))
                                    }),
                            ),
                    ),
            )
            .when(!self.convert_folder_offline_files.is_empty(), |el| {
                let files = self.convert_folder_offline_files.clone();
                let open_path = self.convert_folder_path.clone();
                el.child(
                    div()
                        .v_flex()
                        .gap_2()
                        .p_3()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().secondary)
                        .child(
                            Alert::info(
                                "convert-offline-guide",
                                self.t(&LocalizedMessage::new(keys::CONVERT_OFFLINE_DESC)),
                            )
                            .title(self.t(&LocalizedMessage::new(keys::CONVERT_OFFLINE_TITLE))),
                        )
                        .child(
                            div().v_flex().gap_1().children(files.into_iter().map(|f| {
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().foreground)
                                    .child(format!("• {}", f.display()))
                            })),
                        )
                        .when_some(open_path, |box_el, ws_root| {
                            box_el.child(
                                Button::new("convert-open-prepared")
                                    .primary()
                                    .small()
                                    .label(self.t(&LocalizedMessage::new(
                                        keys::CONVERT_OFFLINE_OPEN_PROJECT,
                                    )))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.load_workspace(&ws_root, window, cx);
                                        this.home_section = HomeSection::Compose;
                                        cx.notify();
                                    })),
                            )
                        }),
                )
            })
            .child(
                div()
                    .h_flex()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(
                        Button::new("convert-folder-cancel")
                            .outline()
                            .small()
                            .label(self.t(&LocalizedMessage::new(keys::CONVERT_BTN_CANCEL)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.home_section = HomeSection::Projects;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("convert-folder-offline")
                            .outline()
                            .small()
                            .disabled(!can_convert)
                            .label(self.t(&LocalizedMessage::new(
                                keys::CONVERT_BTN_PREPARE_OFFLINE,
                            )))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.prepare_convert_folder_offline(window, cx);
                            })),
                    )
                    .child(
                        Button::new("convert-folder-submit")
                            .primary()
                            .small()
                            .disabled(!can_convert)
                            .icon(Icon::new(LucideIcon::Sparkles).xsmall())
                            .label(self.t(&LocalizedMessage::new(
                                keys::CONVERT_BTN_DELEGATE_AGENT,
                            )))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.delegate_convert_folder_to_home(window, cx);
                            })),
                    ),
            );

        let right_col = self.render_scan_summary_panel(scan, window, cx);

        div()
            .w_full()
            .max_w(px(880.0))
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
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_BREADCRUMB))),
                    )
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_TITLE))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_SUBTITLE))),
                    ),
            )
            .child(
                div()
                    .id("convert-folder-scroll")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .h_flex()
                    .items_start()
                    .gap_6()
                    .child(left_col)
                    .child(right_col),
            )
    }

    fn render_scan_summary_panel(
        &self,
        scan: Option<&FolderScanReport>,
        window: &mut Window,
        cx: &mut gpui_kit::gpui::App,
    ) -> impl IntoElement + use<> {
        let total_files = scan.map_or(0, |s| s.total_files);
        let unsupported_count = scan.map_or(0, |s| s.unsupported_files.len());
        let files_count_label = self.t(
            &LocalizedMessage::new(keys::CONVERT_SCAN_FILES_COUNT)
                .with_arg("count", total_files.to_string()),
        );
        let unsupported_reveal = super::motion::reveal_presence(
            "convert-unsupported-reveal",
            unsupported_count > 0,
            |_cx| {
                let msg = self.t(
                    &LocalizedMessage::new(keys::CONVERT_UNSUPPORTED_DESC)
                        .with_arg("count", unsupported_count.to_string()),
                );
                Alert::info("convert-unsupported-alert", msg)
                    .title(self.t(&LocalizedMessage::new(keys::CONVERT_UNSUPPORTED_TITLE)))
                    .into_any_element()
            },
            window,
            cx,
        );

        div()
            .w(px(300.0))
            .flex_shrink_0()
            .v_flex()
            .gap_3()
            .child(
                div()
                    .w_full()
                    .v_flex()
                    .gap_2()
                    .p_3()
                    .rounded(cx.theme().radius)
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
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().foreground)
                                    .child(self.t(&LocalizedMessage::new(keys::CONVERT_SCAN_TITLE))),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(files_count_label),
                            ),
                    )
                    .child(if let Some(report) = scan {
                        if report.entries.is_empty() {
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(self.t(&LocalizedMessage::new(keys::CONVERT_SCAN_EMPTY)))
                                .into_any_element()
                        } else {
                            div()
                                .v_flex()
                                .gap_1p5()
                                .children(report.entries.iter().take(12).map(|entry| {
                                    let (icon, meta_text) = match &entry.kind {
                                        FolderEntryKind::Markdown { words } => (
                                            LucideIcon::FileText,
                                            self.t(
                                                &LocalizedMessage::new(keys::CONVERT_SCAN_WORDS)
                                                    .with_arg("count", words.to_string()),
                                            )
                                            .to_string(),
                                        ),
                                        FolderEntryKind::ImageFolder { image_count } => (
                                            LucideIcon::Image,
                                            self.t(
                                                &LocalizedMessage::new(keys::CONVERT_SCAN_IMAGES)
                                                    .with_arg("count", image_count.to_string()),
                                            )
                                            .to_string(),
                                        ),
                                        FolderEntryKind::UnsupportedDoc { .. } => (
                                            LucideIcon::FileCode,
                                            self.t(&LocalizedMessage::new(
                                                keys::CONVERT_SCAN_NOT_CONVERTED,
                                            ))
                                            .to_string(),
                                        ),
                                        FolderEntryKind::OtherFile => {
                                            (LucideIcon::File, String::new())
                                        }
                                    };
                                    div()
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
                                                .gap_1p5()
                                                .child(
                                                    Icon::new(icon)
                                                        .xsmall()
                                                        .text_color(cx.theme().muted_foreground),
                                                )
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_xs()
                                                        .text_color(cx.theme().foreground)
                                                        .child(entry.name.clone()),
                                                ),
                                        )
                                        .when(!meta_text.is_empty(), |el| {
                                            el.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(meta_text),
                                            )
                                        })
                                }))
                                .into_any_element()
                        }
                    } else {
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.t(&LocalizedMessage::new(keys::CONVERT_SCAN_PICK_HINT)))
                            .into_any_element()
                    }),
            )
            .children(unsupported_reveal)
    }
}
