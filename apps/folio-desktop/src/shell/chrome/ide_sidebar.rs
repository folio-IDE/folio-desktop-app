//! Document-centric IDE sidebar header, section navigation, and footer.

use std::path::Path;

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::FolioShell;

pub(super) struct IdeProjectCounts {
    pub bib_entries: usize,
    pub assets: usize,
    pub diagrams: usize,
}

impl FolioShell {
    pub(super) fn collect_ide_project_counts(&self) -> IdeProjectCounts {
        let Some(ws) = self.workspace.as_ref() else {
            return IdeProjectCounts {
                bib_entries: 0,
                assets: 0,
                diagrams: 0,
            };
        };
        let root = ws.root();
        let bib_entries = std::fs::read_to_string(root.join("references.bib")).map_or(0, |txt| {
            txt.lines()
                .filter(|l| l.trim_start().starts_with('@'))
                .count()
        });
        let assets = crate::authoring::views::editor_area::scan_workspace_assets(root).len();
        let diagrams = count_diagram_files(root);
        IdeProjectCounts {
            bib_entries,
            assets,
            diagrams,
        }
    }

    pub(super) fn render_ide_project_header(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ws_root = self.workspace.as_ref().map(|ws| ws.root().to_path_buf());
        let project_name: SharedString = ws_root
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(
                || "Folio".to_owned(),
                |n| n.to_string_lossy().into_owned(),
            )
            .into();
        let snap = ws_root
            .as_deref()
            .and_then(|root| self.project_snapshots.get(root));
        let subtitle: SharedString = match (
            snap.and_then(|s| s.preset.as_deref()),
            snap.and_then(|s| s.language.as_deref()),
        ) {
            (Some(p), Some(l)) => format!("{p}, {l}"),
            (Some(p), None) => p.to_owned(),
            (None, Some(l)) => l.to_owned(),
            (None, None) => "Typst · Pandoc".to_owned(),
        }
        .into();

        ListItem::new("ide-project-switcher-header")
            .rounded(cx.theme().radius)
            .px_2()
            .py_1p5()
            .on_click(cx.listener(Self::toggle_project_switcher))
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
                            .gap_2()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .size(px(24.0))
                                    .rounded(cx.theme().radius)
                                    .bg(cx.theme().primary.opacity(0.14))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_shrink_0()
                                    .child(
                                        gpui_kit::svg()
                                            .path("icons/folio/folio.svg")
                                            .size(px(14.0))
                                            .text_color(cx.theme().primary),
                                    ),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .v_flex()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(project_name),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .truncate()
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        Icon::new(LucideIcon::ChevronsUpDown)
                            .xsmall()
                            .text_color(cx.theme().muted_foreground),
                    ),
            )
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn render_ide_doc_nav(
        &self,
        counts: &IdeProjectCounts,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let active_rel = self
            .active_doc()
            .map(|id| id.as_str().to_owned())
            .unwrap_or_default();
        let in_bib = Path::new(&active_rel)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bib"));
        let in_style = !self.settings_open
            && !self.assets_catalog_open
            && !self.diagrams_studio_open
            && !self.project_settings_open
            && (self.pdf_studio.open || active_rel.ends_with("style.typ"));
        let in_proj_cfg = !self.settings_open
            && !self.assets_catalog_open
            && !self.diagrams_studio_open
            && (self.project_settings_open
                || active_rel == ".folio/config.toml"
                || active_rel == "doc.toml");
        let in_doc = !self.settings_open
            && !self.assets_catalog_open
            && !self.diagrams_studio_open
            && !self.project_settings_open
            && self.doc_viewer_open;
        let in_assets = !self.settings_open && !self.project_settings_open && self.assets_catalog_open;
        let in_diagrams = !self.settings_open && !self.project_settings_open && self.diagrams_studio_open;

        div()
            .w_full()
            .v_flex()
            .gap_0p5()
            .child(render_ide_nav_row(
                "ide-nav-document",
                Icon::new(LucideIcon::FileText),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_DOCUMENT)),
                None,
                in_doc,
                cx.listener(|this, _, win, cx| {
                    this.settings_open = false;
                    this.sidebar_mode = super::SidebarMode::Explorer;
                    if this.doc_viewer_open {
                        cx.notify();
                    } else {
                        this.open_document_viewer(win, cx);
                    }
                }),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-nav-bibliography",
                Icon::new(LucideIcon::BookOpen),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_BIBLIOGRAPHY)),
                (counts.bib_entries > 0).then_some(counts.bib_entries),
                in_bib,
                cx.listener(|this, _, win, cx| {
                    this.open_workspace_rel_if_exists(Path::new("references.bib"), win, cx);
                }),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-nav-assets",
                Icon::new(LucideIcon::Image),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_ASSETS)),
                (counts.assets > 0).then_some(counts.assets),
                in_assets,
                cx.listener(|this, _, _, cx| {
                    this.open_assets_catalog(cx);
                }),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-nav-diagrams",
                Icon::new(LucideIcon::GitFork),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_DIAGRAMS)),
                (counts.diagrams > 0).then_some(counts.diagrams),
                in_diagrams,
                cx.listener(|this, _, _, cx| {
                    this.open_diagrams_studio(cx);
                }),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-nav-style",
                Icon::new(LucideIcon::Palette),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_STYLE)),
                None,
                in_style,
                cx.listener(|this, ev, win, cx| {
                    this.settings_open = false;
                    this.doc_viewer_open = false;
                    if this.pdf_studio.open {
                        cx.notify();
                    } else {
                        this.open_pdf_studio(ev, win, cx);
                    }
                }),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-nav-project-settings",
                Icon::new(LucideIcon::SlidersHorizontal),
                self.t(&LocalizedMessage::new(keys::IDE_NAV_PROJECT_SETTINGS)),
                None,
                in_proj_cfg,
                cx.listener(|this, _, _, cx| {
                    this.open_project_settings(cx);
                }),
                cx,
            ))
    }

    pub(super) fn render_ide_sidebar_footer(
        &self,
        diag_count: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .w_full()
            .pt_2()
            .border_t_1()
            .border_color(cx.theme().border.opacity(0.6))
            .v_flex()
            .gap_0p5()
            .child(render_ide_toggle_row(
                "ide-footer-issues",
                Icon::new(LucideIcon::TriangleAlert),
                self.t(&LocalizedMessage::new(keys::IDE_SIDEBAR_ISSUES)),
                (diag_count > 0).then_some(diag_count),
                self.diagnostics_open,
                cx.listener(Self::toggle_diagnostics),
                cx,
            ))
            .child(render_ide_toggle_row(
                "ide-footer-agent",
                Icon::new(LucideIcon::Bot),
                self.t(&LocalizedMessage::new(keys::IDE_SIDEBAR_AGENT)),
                None,
                self.agent_panel.open,
                cx.listener(Self::toggle_agent_panel),
                cx,
            ))
            .child(render_ide_nav_row(
                "ide-footer-settings",
                Icon::new(IconName::Settings),
                self.t(&LocalizedMessage::new(keys::IDE_SIDEBAR_SETTINGS)),
                None,
                self.settings_open,
                cx.listener(Self::toggle_settings),
                cx,
            ))
    }

    fn open_workspace_rel_if_exists(
        &mut self,
        rel: &Path,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let exists = self
            .workspace
            .as_ref()
            .is_some_and(|ws| ws.root().join(rel).exists());
        if exists {
            self.settings_open = false;
            self.assets_catalog_open = false;
            self.diagrams_studio_open = false;
            self.doc_viewer_open = false;
            self.pdf_studio.open = false;
            self.open_document_path(rel, window, cx);
        }
        exists
    }
}

fn render_ide_toggle_row(
    id: &'static str,
    icon: Icon,
    label: SharedString,
    count: Option<usize>,
    active: bool,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
    cx: &gpui_kit::App,
) -> impl IntoElement {
    ListItem::new(id)
        .rounded(cx.theme().radius)
        .px_2()
        .py_1()
        .on_click(on_click)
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
                        .gap_2()
                        .min_w_0()
                        .flex_1()
                        .child(
                            icon.xsmall().text_color(if active {
                                cx.theme().foreground
                            } else {
                                cx.theme().muted_foreground
                            }),
                        )
                        .child(
                            div()
                                .text_sm()
                                .when(active, |el| el.font_weight(FontWeight::MEDIUM))
                                .text_color(if active {
                                    cx.theme().foreground
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .truncate()
                                .child(label),
                        ),
                )
                .child(
                    div()
                        .h_flex()
                        .items_center()
                        .gap_1p5()
                        .children(count.map(|n| {
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(n.to_string())
                        }))
                        .children(active.then(|| {
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(cx.theme().primary)
                        })),
                ),
        )
}

fn render_ide_nav_row(
    id: &'static str,
    icon: Icon,
    label: SharedString,
    count: Option<usize>,
    selected: bool,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
    cx: &gpui_kit::App,
) -> impl IntoElement {
    ListItem::new(id)
        .rounded(cx.theme().radius)
        .px_2()
        .py_1()
        .selected(selected)
        .on_click(on_click)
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
                        .gap_2()
                        .min_w_0()
                        .flex_1()
                        .child(
                            icon.xsmall().text_color(if selected {
                                cx.theme().foreground
                            } else {
                                cx.theme().muted_foreground
                            }),
                        )
                        .child(
                            div()
                                .text_sm()
                                .when(selected, |el| el.font_weight(FontWeight::MEDIUM))
                                .text_color(if selected {
                                    cx.theme().foreground
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .truncate()
                                .child(label),
                        ),
                )
                .children(count.map(|n| {
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(n.to_string())
                })),
        )
}

fn count_diagram_files(root: &Path) -> usize {
    let diagrams_dir = root.join("assets").join("diagrams");
    std::fs::read_dir(&diagrams_dir).map_or(0, |entries| {
        entries
            .flatten()
            .filter(|e| {
                let p = e.path();
                p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|ext| {
                            matches!(
                                ext.to_ascii_lowercase().as_str(),
                                "svg" | "png" | "drawio" | "jpg" | "jpeg" | "webp"
                            )
                        })
            })
            .count()
    })
}
