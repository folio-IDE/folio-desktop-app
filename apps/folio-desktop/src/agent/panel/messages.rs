//! Zed-inspired right-docked Agent Panel with threads, tool-call cards, permissions,
//! `@file` context mentions, workspace skills, and checkpoint restore.

use std::rc::Rc;
use std::time::Duration;

use crate::icons::acp_agent_icon_element;
use folio_agent::infrastructure::threads::now_epoch_secs;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::bubble::{Bubble, BubbleVariant};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::message::{
    Message, MessageAlignment, MessageContent, MessageFooter, MessageHeader,
};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::shimmer::ShimmerText;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::pickers::model_provider_icon;
use super::types::{AgentChatEntry, AgentDiffCb, AgentArgCb};

fn render_assistant_icon(
    active_acp_id: Option<&str>,
    display_model: &str,
    cx: &App,
) -> gpui_kit::AnyElement {
    if let Some(acp_id) = active_acp_id {
        acp_agent_icon_element(acp_id, 13.0, cx)
    } else {
        model_provider_icon(display_model, cx)
    }
}

#[expect(clippy::too_many_lines, clippy::too_many_arguments)]
pub(super) fn render_chat_entry(
    idx: usize,
    entry: &AgentChatEntry,
    assistant_label: &str,
    active_acp_id: Option<&str>,
    on_open_diff: &Rc<AgentDiffCb>,
    on_toggle_expand: &Rc<AgentArgCb<usize>>,
    on_copy: &Rc<AgentArgCb<String>>,
    cx: &App,
) -> gpui_kit::AnyElement {
    match entry {
        AgentChatEntry::User { text, files } => {
            let bubble = Bubble::new()
                .with_variant(BubbleVariant::Secondary)
                .max_w(px(280.0))
                .overflow_hidden()
                .px_3()
                .py_1p5()
                .rounded(px(14.0))
                .children((!files.is_empty()).then(|| {
                    div()
                        .w_full()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(cx.theme().primary)
                        .child(
                            files
                                .iter()
                                .map(|p| {
                                    let name = p
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or_default();
                                    if name.is_empty() {
                                        format!("@{}", p.display())
                                    } else {
                                        format!("@{name}")
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(" "),
                        )
                }))
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_color(cx.theme().foreground)
                        .child(text.clone()),
                );

            Message::new()
                .id(ElementId::Name(format!("agent-msg-{idx}").into()))
                .alignment(MessageAlignment::End)
                .content(MessageContent::new().bubble(bubble))
                .into_any_element()
        }
        AgentChatEntry::Assistant(text) => {
            let cb_copy = Rc::clone(on_copy);
            let text_owned = text.clone();
            let display_model = if assistant_label.trim().is_empty() {
                "Assistant"
            } else {
                assistant_label
            };
            let model_hover_name = display_model.to_owned();
            let acp_id_owned = active_acp_id.map(str::to_owned);
            let model_badge = div()
                .h_flex()
                .items_center()
                .gap_1p5()
                .cursor_default()
                .child(render_assistant_icon(active_acp_id, display_model, cx))
                .child(div().truncate().child(display_model.to_owned()));
            let model_hover = HoverCard::new(ElementId::Name(
                format!("agent-msg-model-hover-{idx}").into(),
            ))
            .anchor(Anchor::TopLeft)
            .open_delay(Duration::from_millis(350))
            .close_delay(Duration::from_millis(150))
            .trigger(model_badge)
            .content(move |_, _, cx| {
                div()
                    .v_flex()
                    .gap_1()
                    .max_w(px(240.0))
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().popover_foreground)
                            .child(render_assistant_icon(
                                acp_id_owned.as_deref(),
                                &model_hover_name,
                                cx,
                            ))
                            .child(model_hover_name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Assistant response · Select text or use Copy."),
                    )
            });

            let header = MessageHeader::new()
                .content_inset(false)
                .items_center()
                .child(model_hover);
            let md_view = TextView::markdown(
                ElementId::Name(format!("agent-md-{idx}").into()),
                SharedString::from(text.clone()),
            )
            .selectable(true)
            .on_link_click(|url, _, _, app| {
                app.open_url(url);
            });
            let body = Bubble::new()
                .with_variant(BubbleVariant::Ghost)
                .w_full()
                .child(div().w_full().min_w_0().child(md_view));
            let footer = MessageFooter::new()
                .content_inset(false)
                .child(
                    Button::new(ElementId::Name(format!("agent-copy-{idx}").into()))
                        .ghost()
                        .xsmall()
                        .icon(LucideIcon::Copy)
                        .on_click(move |_, win, app| {
                            cb_copy(text_owned.clone(), win, app);
                        }),
                );

            Message::new()
                .id(ElementId::Name(format!("agent-msg-{idx}").into()))
                .alignment(MessageAlignment::Start)
                .py_0p5()
                .header(header)
                .content(MessageContent::new().bubble(body))
                .footer(footer)
                .into_any_element()
        }
        AgentChatEntry::Thought { text, collapsed } => {
            let cb = Rc::clone(on_toggle_expand);
            let line_count = text.lines().count().max(1);
            let header = div()
                .w_full()
                .h_flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .h_flex()
                        .items_center()
                        .gap_1p5()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(Icon::new(LucideIcon::Sparkles).xsmall())
                        .child(format!("Thought · {line_count} lines")),
                )
                .child(
                    Icon::new(if *collapsed {
                        IconName::ChevronRight
                    } else {
                        IconName::ChevronDown
                    })
                    .xsmall()
                    .text_color(cx.theme().muted_foreground),
                );

            div()
                .id(ElementId::Name(format!("agent-msg-{idx}").into()))
                .w_full()
                .v_flex()
                .gap_1p5()
                .px_2()
                .py_1()
                .rounded(cx.theme().radius)
                .when(!*collapsed, |el| {
                    el.border_1()
                        .border_color(cx.theme().border.opacity(0.6))
                        .bg(cx.theme().background.opacity(0.4))
                })
                .hover(|s| s.bg(cx.theme().list_hover))
                .cursor_pointer()
                .on_click(move |_, win, app| cb(idx, win, app))
                .child(header)
                .children((!*collapsed).then(|| {
                    div()
                        .id(ElementId::Name(format!("agent-thought-body-{idx}").into()))
                        .w_full()
                        .max_h(px(220.0))
                        .overflow_y_scrollbar()
                        .pt_1()
                        .border_t_1()
                        .border_color(cx.theme().border.opacity(0.5))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(
                            TextView::markdown(
                                ElementId::Name(format!("agent-thought-md-{idx}").into()),
                                SharedString::from(text.clone()),
                            )
                            .selectable(true),
                        )
                }))
                .into_any_element()
        }
        AgentChatEntry::ToolCall {
            name,
            summary,
            ok,
            output,
            expanded,
            diff,
            ..
        } => {
            let status_icon: gpui_kit::AnyElement = match ok {
                None => Spinner::new()
                    .xsmall()
                    .color(cx.theme().primary)
                    .into_any_element(),
                Some(true) => Icon::new(tool_action_icon(name, diff.is_some()))
                    .xsmall()
                    .text_color(cx.theme().muted_foreground)
                    .into_any_element(),
                Some(false) => Icon::new(LucideIcon::TriangleAlert)
                    .xsmall()
                    .text_color(cx.theme().danger)
                    .into_any_element(),
            };
            let display_detail = if summary.is_empty() {
                name.clone()
            } else {
                summary.clone()
            };
            let is_multiline = display_detail.contains('\n');
            let first_line = display_detail
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("Command")
                .to_owned();
            let status_el: gpui_kit::AnyElement = match ok {
                None => ShimmerText::new("Running")
                    .id(ElementId::Name(format!("agent-tool-run-{idx}").into()))
                    .text_xs()
                    .into_any_element(),
                Some(true) => div().into_any_element(),
                Some(false) => div()
                    .text_xs()
                    .text_color(cx.theme().danger)
                    .child("Error")
                    .into_any_element(),
            };
            let expand_cb = Rc::clone(on_toggle_expand);
            let copy_cb = Rc::clone(on_copy);
            let detail_for_copy = display_detail.clone();
            let diff_stats = diff.as_ref().map(|(_, before, after)| {
                let b_lines = before.lines().count();
                let a_lines = after.lines().count();
                let added = a_lines.saturating_sub(b_lines);
                let removed = b_lines.saturating_sub(a_lines);
                format!("+{added} -{removed}")
            });
            let diff_btn = diff.clone().map(|(rel, before, after)| {
                let cb = Rc::clone(on_open_diff);
                Button::new(ElementId::Name(format!("agent-diff-{idx}").into()))
                    .ghost()
                    .xsmall()
                    .icon(LucideIcon::FileDiff)
                    .label("Diff")
                    .on_click(move |_, win, app| {
                        cb(rel.clone(), before.clone(), after.clone(), win, app);
                    })
            });
            let copy_btn = is_multiline.then(|| {
                Button::new(ElementId::Name(format!("agent-tool-copy-{idx}").into()))
                    .ghost()
                    .xsmall()
                    .icon(LucideIcon::Copy)
                    .tooltip("Copy script")
                    .on_click(move |_, win, app| {
                        copy_cb(detail_for_copy.clone(), win, app);
                    })
            });
            let code_lang = if first_line.contains("python") {
                "python"
            } else {
                "bash"
            };
            let code_md = is_multiline
                .then(|| format!("```{code_lang}\n{}\n```", display_detail.trim()));
            div()
                .id(ElementId::Name(format!("agent-msg-{idx}").into()))
                .w_full()
                .v_flex()
                .gap_1p5()
                .px_2()
                .py_1()
                .when(is_multiline, |el| {
                    el.py_1p5()
                        .border_1()
                        .border_color(cx.theme().border.opacity(0.6))
                        .bg(cx.theme().background.opacity(0.5))
                })
                .rounded(cx.theme().radius)
                .when(!is_multiline && (ok.is_none() || *expanded), |el| {
                    el.border_1().border_color(if ok.is_none() {
                        cx.theme().primary.opacity(0.35)
                    } else {
                        cx.theme().border.opacity(0.6)
                    })
                })
                .hover(|s| s.bg(cx.theme().list_hover))
                .cursor_pointer()
                .on_click(move |_, win, app| expand_cb(idx, win, app))
                .child(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .h_flex()
                                .items_center()
                                .gap_1p5()
                                .min_w_0()
                                .flex_1()
                                .overflow_hidden()
                                .text_xs()
                                .text_color(if *ok == Some(false) {
                                    cx.theme().danger
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .child(div().flex_shrink_0().child(status_icon))
                                .child(div().flex_1().min_w_0().truncate().child(if is_multiline {
                                    first_line
                                } else {
                                    display_detail
                                })),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .h_flex()
                                .items_center()
                                .gap_1()
                                .when_some(diff_stats, |el, stats| {
                                    el.child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(stats),
                                    )
                                })
                                .children(diff_btn)
                                .children(copy_btn)
                                .when(ok.is_none() || *ok == Some(false), |el| {
                                    el.child(status_el)
                                }),
                        ),
                )
                .when_some(code_md, |el, md| {
                    el.child(
                        div()
                            .id(ElementId::Name(format!("agent-tool-code-{idx}").into()))
                            .w_full()
                            .max_h(px(220.0))
                            .overflow_y_scrollbar()
                            .p_2()
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().secondary.opacity(0.35))
                            .text_xs()
                            .child(
                                TextView::markdown(
                                    ElementId::Name(format!("agent-tool-code-md-{idx}").into()),
                                    SharedString::from(md),
                                )
                                .selectable(true),
                            ),
                    )
                })
                .children((*expanded && !output.is_empty()).then(|| {
                    div()
                        .id(ElementId::Name(format!("agent-tool-out-{idx}").into()))
                        .w_full()
                        .max_h(px(180.0))
                        .overflow_y_scrollbar()
                        .pt_1()
                        .border_t_1()
                        .border_color(cx.theme().border.opacity(0.5))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(output.clone())
                }))
                .into_any_element()
        }
        AgentChatEntry::Error(err) => {
            let cb_copy = Rc::clone(on_copy);
            let err_owned = err.clone();
            div()
                .id(ElementId::Name(format!("agent-msg-{idx}").into()))
                .w_full()
                .v_flex()
                .gap_1p5()
                .p_2()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().danger)
                .child(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .h_flex()
                                .items_center()
                                .gap_1()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(cx.theme().danger)
                                .child(
                                    Icon::new(LucideIcon::TriangleAlert)
                                        .xsmall()
                                        .text_color(cx.theme().danger),
                                )
                                .child("Error"),
                        )
                        .child(
                            Button::new(ElementId::Name(format!("agent-err-copy-{idx}").into()))
                                .ghost()
                                .xsmall()
                                .icon(LucideIcon::Copy)
                                .tooltip("Copy error")
                                .on_click(move |_, win, app| {
                                    cb_copy(err_owned.clone(), win, app);
                                }),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child(err.clone()),
                )
                .into_any_element()
        }
    }
}

pub(super) fn render_running_indicator(
    pulse_tick: u64,
    started_epoch: Option<u64>,
    active_tool: Option<&str>,
    cx: &App,
) -> impl IntoElement {
    let dots = match pulse_tick % 4 {
        0 => "",
        1 => ".",
        2 => "..",
        _ => "...",
    };
    let elapsed = started_epoch.map_or(0, |s| now_epoch_secs().saturating_sub(s));
    let label = match active_tool {
        Some(tool) => format!("Running {tool}{dots}"),
        None => format!("Thinking{dots}"),
    };

    div()
        .w_full()
        .v_flex()
        .gap_2()
        .px_2()
        .py_1()
        .child(
            div()
                .w_full()
                .h_flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .h_flex()
                        .items_center()
                        .gap_2()
                        .child(Spinner::new().xsmall().color(cx.theme().primary))
                        .child(
                            ShimmerText::new(label)
                                .id("agent-running-shimmer")
                                .duration(Duration::from_secs_f32(1.4))
                                .text_xs(),
                        ),
                )
                .children((elapsed > 0).then(|| {
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{elapsed}s"))
                })),
        )
        .children(active_tool.is_none().then(|| {
            div()
                .w_full()
                .v_flex()
                .gap_1p5()
                .pt_0p5()
                .child(Skeleton::new().w_4_5().h(px(10.0)).rounded(cx.theme().radius))
                .child(
                    Skeleton::new()
                        .secondary()
                        .w_full()
                        .h(px(10.0))
                        .rounded(cx.theme().radius),
                )
                .child(Skeleton::new().w_3_5().h(px(10.0)).rounded(cx.theme().radius))
        }))
}

fn tool_action_icon(name: &str, has_diff: bool) -> LucideIcon {
    if has_diff {
        return LucideIcon::FileDiff;
    }
    match name {
        "folio_compile_and_preview" | "folio_export_pdf" => LucideIcon::Eye,
        "folio_switch_view" => LucideIcon::PanelLeft,
        "folio_set_theme" | "folio_list_themes_and_fonts" => LucideIcon::Palette,
        "folio_get_app_guide" => LucideIcon::BookOpen,
        "folio_git_status" | "folio_git_diff" | "folio_git_checkout_branch" => {
            LucideIcon::GitBranch
        }
        "folio_get_diagnostics" => LucideIcon::TriangleAlert,
        _ => {
            let lower = name.to_ascii_lowercase();
            if lower.contains("search") || lower.contains("grep") || lower.contains("find") {
                LucideIcon::Search
            } else if lower.contains("compile")
                || lower.contains("run")
                || lower.contains("cmd")
                || lower.contains("bash")
                || lower.contains("sh")
                || lower.contains("cargo")
                || lower.contains("typst")
                || lower.contains("terminal")
            {
                LucideIcon::Terminal
            } else {
                LucideIcon::FileText
            }
        }
    }
}

