//! Advanced full-project Document Viewer (responsive multi-column pages + Páginas/Índice rail).

use std::sync::Arc;

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, Context, ElementId, FontWeight, Image, ImageSource, InteractiveElement as _,
    IntoElement, ParentElement as _, ScrollStrategy, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, img, px, relative, rgb, uniform_list,
};
use gpui_kit::prelude::FluentBuilder as _;

use crate::shell::FolioShell;
use crate::shell::render::home::motion;

const RAIL_WIDTH: f32 = 164.0;
const BASE_SHEET_WIDTH: f32 = 560.0;
const SHEET_GAP: f32 = 24.0;

impl FolioShell {
    /// Opens the full-project Document Viewer and compiles the project bundle.
    pub(crate) fn open_document_viewer(&mut self, cx: &mut Context<Self>) {
        if !self.prepare_pdf_bundle_state() {
            return;
        }
        self.doc_viewer_open = true;
        self.doc_viewer_active_page = 0;
        self.pdf_studio.open = false;
        self.settings_open = false;
        self.app_menu_open = false;
        self.active_diff = None;
        self.selected_commit = None;
        self.recompile_pdf_studio(cx);
        cx.notify();
    }

    pub(super) fn render_document_viewer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let total_pages = self.pdf_studio.page_count;
        let current_page = if total_pages == 0 {
            0
        } else {
            self.doc_viewer_active_page.min(total_pages - 1) + 1
        };
        let (cols, sheet_w, sheet_h) = self.compute_doc_viewer_grid(window);

        let subbar = self.render_doc_viewer_subbar(current_page, total_pages, cx);
        let body = if let Some(err) = self.pdf_studio.error.clone() {
            render_doc_viewer_error(err, cx)
        } else if self.pdf_studio.compiling && total_pages == 0 {
            self.render_doc_viewer_compiling_skeleton(cols, sheet_w, sheet_h, cx)
        } else if total_pages == 0 {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(self.t(&LocalizedMessage::new(keys::PREVIEW_EMPTY)))
                .into_any_element()
        } else {
            h_resizable("doc-viewer-split")
                .child(
                    resizable_panel()
                        .size(px(RAIL_WIDTH))
                        .size_range(px(120.0)..px(360.0))
                        .child(self.render_doc_viewer_rail(total_pages, cols, cx)),
                )
                .child(resizable_panel().child(self.render_doc_viewer_spread_canvas(
                    total_pages,
                    cols,
                    sheet_w,
                    sheet_h,
                    cx,
                )))
                .into_any_element()
        };

        let root = div()
            .size_full()
            .v_flex()
            .bg(cx.theme().background)
            .overflow_hidden()
            .child(subbar)
            .child(div().flex_1().min_h_0().w_full().child(body));
        motion::section_fade_in("doc-viewer-root", root)
    }

    fn compute_doc_viewer_grid(&self, window: &Window) -> (usize, f32, f32) {
        let zoom_factor = f32::from(self.doc_viewer_zoom_pct.clamp(40, 200)) / 100.0;
        let sheet_w = (BASE_SHEET_WIDTH * zoom_factor).round();
        let sheet_h = (sheet_w * self.page_aspect_ratio()).round();

        let viewport_w = f32::from(window.viewport_size().width);
        let sidebar_w = if self.sidebar_open { 236.0 } else { 0.0 };
        let agent_w = if self.agent_panel.open { 360.0 } else { 0.0 };
        let rail_w = self.doc_viewer_rail_width.get().max(120.0);
        let avail_w = (viewport_w - sidebar_w - agent_w - rail_w - 48.0).max(sheet_w);

        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let cols = ((avail_w + SHEET_GAP) / (sheet_w + SHEET_GAP))
            .floor()
            .max(1.0) as usize;
        (cols, sheet_w, sheet_h)
    }

    fn page_aspect_ratio(&self) -> f32 {
        let base = 842.0_f32 / 595.0_f32;
        if matches!(
            self.pdf_studio.config.orientation,
            folio_authoring::typst::PageOrientation::Landscape
        ) {
            1.0 / base
        } else {
            base
        }
    }

    fn render_doc_viewer_compiling_skeleton(
        &self,
        cols: usize,
        sheet_w: f32,
        sheet_h: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut row = div()
            .w_full()
            .px_6()
            .py_6()
            .h_flex()
            .items_start()
            .justify_center()
            .gap_6();
        for idx in 0..cols.min(3) {
            row = row.child(
                div()
                    .id(ElementId::Name(format!("doc-skel-sheet-{idx}").into()))
                    .w(px(sheet_w))
                    .h(px(sheet_h))
                    .flex_shrink_0()
                    .rounded(px(2.0))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().popover)
                    .shadow_md()
                    .overflow_hidden()
                    .child(render_sheet_skeleton(cx)),
            );
        }

        div()
            .size_full()
            .h_flex()
            .overflow_hidden()
            .child(self.render_doc_viewer_rail(0, cols, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .bg(cx.theme().muted)
                    .overflow_hidden()
                    .child(row),
            )
            .into_any_element()
    }

    fn render_doc_viewer_subbar(
        &self,
        current_page: usize,
        total_pages: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let chapter_lbl = self.t(&LocalizedMessage::new(keys::IDE_PREVIEW_SCOPE_CHAPTER));
        let doc_lbl = self.t(&LocalizedMessage::new(keys::IDE_PREVIEW_SCOPE_DOCUMENT));
        let page_lbl = (total_pages > 0).then(|| {
            self.t(
                &LocalizedMessage::new(keys::IDE_PREVIEW_PAGE_OF)
                    .with_arg("current", current_page.to_string())
                    .with_arg("total", total_pages.to_string()),
            )
        });
        let zoom_pct = self.doc_viewer_zoom_pct.clamp(40, 200);

        let scope_toggle = div()
            .p_0p5()
            .rounded(cx.theme().radius)
            .bg(cx.theme().secondary)
            .h_flex()
            .items_center()
            .gap_0p5()
            .child(
                Button::new("doc-viewer-scope-chapter")
                    .ghost()
                    .xsmall()
                    .selected(false)
                    .label(chapter_lbl)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.doc_viewer_open = false;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("doc-viewer-scope-document")
                    .ghost()
                    .xsmall()
                    .selected(true)
                    .label(doc_lbl),
            );

        let right_controls = div()
            .h_flex()
            .items_center()
            .gap_2()
            .children(page_lbl.map(|lbl| {
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(lbl)
            }))
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new("doc-viewer-zoom-out")
                            .ghost()
                            .xsmall()
                            .disabled(zoom_pct <= 40)
                            .icon(LucideIcon::Minus)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.doc_viewer_zoom_pct =
                                    this.doc_viewer_zoom_pct.saturating_sub(12).max(40);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .w(px(40.0))
                            .text_center()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(format!("{zoom_pct} %")),
                    )
                    .child(
                        Button::new("doc-viewer-zoom-in")
                            .ghost()
                            .xsmall()
                            .disabled(zoom_pct >= 200)
                            .icon(LucideIcon::Plus)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.doc_viewer_zoom_pct =
                                    (this.doc_viewer_zoom_pct + 12).min(200);
                                cx.notify();
                            })),
                    ),
            );

        div()
            .w_full()
            .h(px(36.0))
            .px_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .h_flex()
            .items_center()
            .justify_between()
            .child(scope_toggle)
            .child(right_controls)
    }

    fn render_doc_viewer_rail(
        &self,
        total_pages: usize,
        cols: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let pages_lbl = self.t(&LocalizedMessage::new(keys::IDE_VIEWER_TAB_PAGES));
        let outline_lbl = self.t(&LocalizedMessage::new(keys::IDE_VIEWER_TAB_OUTLINE));

        let rail_tabs = div()
            .w_full()
            .px_2()
            .pb_2()
            .border_b_1()
            .border_color(cx.theme().border.opacity(0.6))
            .child(
                div()
                    .w_full()
                    .p_0p5()
                    .rounded(cx.theme().radius)
                    .bg(cx.theme().secondary)
                    .h_flex()
                    .items_center()
                    .gap_0p5()
                    .child(
                        Button::new("doc-rail-tab-pages")
                            .ghost()
                            .xsmall()
                            .flex_1()
                            .selected(!self.doc_viewer_rail_outline)
                            .label(pages_lbl)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.doc_viewer_rail_outline = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("doc-rail-tab-outline")
                            .ghost()
                            .xsmall()
                            .flex_1()
                            .selected(self.doc_viewer_rail_outline)
                            .label(outline_lbl)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.doc_viewer_rail_outline = true;
                                cx.notify();
                            })),
                    ),
            );

        let rail_body = if self.doc_viewer_rail_outline {
            motion::section_fade_in(
                "doc-rail-outline",
                self.render_doc_viewer_outline_list(cols, cx),
            )
        } else {
            motion::section_fade_in(
                "doc-rail-thumbs",
                self.render_doc_viewer_thumbs_list(total_pages, cols, cx),
            )
        };

        let rail_width_cell = std::rc::Rc::clone(&self.doc_viewer_rail_width);
        div()
            .relative()
            .size_full()
            .bg(cx.theme().sidebar)
            .pt_2()
            .v_flex()
            .child(
                canvas(
                    move |bounds, _, _| {
                        let w = f32::from(bounds.size.width);
                        if w > 40.0 {
                            rail_width_cell.set(w);
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(rail_tabs)
            .child(div().flex_1().min_h_0().w_full().child(rail_body))
    }

    fn render_doc_viewer_thumbs_list(
        &self,
        total_pages: usize,
        cols: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if total_pages == 0 {
            let mut skel = div().w_full().py_2().v_flex().items_center().gap_3();
            for _ in 0..4 {
                skel = skel.child(
                    Skeleton::new()
                        .secondary()
                        .w(px(72.0))
                        .h(px(96.0))
                        .rounded(px(2.0)),
                );
            }
            return skel.into_any_element();
        }

        let rail_w = self.doc_viewer_rail_width.get().max(120.0);
        let thumb_w = (rail_w - 36.0).clamp(64.0, 260.0);
        let thumb_h = (thumb_w * self.page_aspect_ratio()).round();
        let cols_safe = cols.max(1);

        uniform_list(
            "doc-viewer-thumb-rail",
            total_pages,
            cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                let active = this.doc_viewer_active_page;
                if range
                    .clone()
                    .any(|idx| !this.pdf_studio.thumb_cache.contains_key(&idx))
                {
                    this.request_pdf_thumbs(range.clone(), cx);
                }
                let mut out = Vec::with_capacity(range.len());
                for idx in range {
                    let is_active = idx == active;
                    let cached = this.pdf_studio.thumb_cache.get(&idx).cloned();
                    let has_img = cached.is_some();
                    let thumb_body = render_page_surface(idx, cached, true, cx);
                    out.push(
                        div()
                            .id(ElementId::Name(format!("doc-thumb-{idx}").into()))
                            .w_full()
                            .py_1p5()
                            .rounded(cx.theme().radius)
                            .hover(|s| s.bg(cx.theme().secondary.opacity(0.45)))
                            .v_flex()
                            .items_center()
                            .gap_1()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.doc_viewer_active_page = idx;
                                this.doc_viewer_scroll
                                    .scroll_to_item(idx / cols_safe, ScrollStrategy::Top);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(thumb_w))
                                    .h(px(thumb_h))
                                    .rounded(px(2.0))
                                    .bg(if has_img {
                                        rgb(0x00FF_FFFF).into()
                                    } else {
                                        cx.theme().popover
                                    })
                                    .when(is_active, |el| {
                                        el.border_2().border_color(cx.theme().primary)
                                    })
                                    .when(!is_active, |el| {
                                        el.border_1().border_color(cx.theme().border)
                                    })
                                    .shadow_xs()
                                    .overflow_hidden()
                                    .child(thumb_body),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .when(is_active, |el| el.font_weight(FontWeight::SEMIBOLD))
                                    .text_color(if is_active {
                                        cx.theme().foreground
                                    } else {
                                        cx.theme().muted_foreground
                                    })
                                    .child(SharedString::from(format!("{}", idx + 1))),
                            ),
                    );
                }
                out
            }),
        )
        .size_full()
        .into_any_element()
    }

    fn collect_effective_outline_items(
        &self,
    ) -> Vec<folio_authoring::typst::PdfOutlineItem> {
        if !self.pdf_studio.outline_items.is_empty() {
            return self.pdf_studio.outline_items.clone();
        }
        let Some(ws) = self.workspace.as_ref() else {
            return Vec::new();
        };
        let total_pages = self.pdf_studio.page_count.max(1);
        let included: Vec<_> = self
            .pdf_studio
            .entries
            .iter()
            .filter(|e| e.included && !e.is_toc)
            .collect();
        if included.is_empty() {
            return Vec::new();
        }

        let mut raw_headings: Vec<(u8, String)> = Vec::new();
        for entry in &included {
            let id = folio_kernel::DocumentId::from_path(&entry.relative_path);
            let text = ws
                .buffer(&id)
                .map(folio_authoring::workspace::DocumentBuffer::text)
                .or_else(|| std::fs::read_to_string(ws.root().join(&entry.relative_path)).ok());
            let Some(text) = text else {
                continue;
            };
            extract_headings_from_source(&text, entry.is_markdown, &mut raw_headings);
        }

        let total_headings = raw_headings.len().max(1);
        raw_headings
            .into_iter()
            .enumerate()
            .map(|(ix, (level, title))| {
                let page_1 = ((ix * total_pages) / total_headings) + 1;
                folio_authoring::typst::PdfOutlineItem {
                    level: usize::from(level),
                    title,
                    page_1: page_1.min(total_pages),
                }
            })
            .collect()
    }

    fn render_doc_viewer_outline_list(
        &self,
        cols: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items = self.collect_effective_outline_items();
        if items.is_empty() {
            if self.pdf_studio.compiling {
                let mut list = div().w_full().p_2().v_flex().gap_2();
                for w in [120.0, 96.0, 108.0, 88.0, 114.0] {
                    list = list.child(
                        Skeleton::new()
                            .secondary()
                            .w(px(w))
                            .h(px(12.0))
                            .rounded(cx.theme().radius),
                    );
                }
                return list.into_any_element();
            }
            return div()
                .w_full()
                .p_3()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(self.t(&LocalizedMessage::new(keys::IDE_VIEWER_OUTLINE_EMPTY)))
                .into_any_element();
        }

        let cols_safe = cols.max(1);
        let active_page_1 = self.doc_viewer_active_page.saturating_add(1);
        let active_idx = items.iter().rposition(|item| item.page_1 <= active_page_1);

        let mut list = div()
            .id("doc-viewer-outline-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p_1p5()
            .v_flex()
            .gap_0p5();

        for (ix, item) in items.iter().enumerate() {
            let is_active = active_idx == Some(ix);
            let indent = px(
                f32::from(u8::try_from(item.level.saturating_sub(1).min(3)).unwrap_or(0)) * 10.0,
            );
            let target_page_0 = item.page_1.saturating_sub(1);
            list = list.child(
                ListItem::new(("doc-outline-item", ix))
                    .rounded(cx.theme().radius)
                    .px_1p5()
                    .py_1()
                    .selected(is_active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.doc_viewer_active_page = target_page_0;
                        this.doc_viewer_scroll
                            .scroll_to_item(target_page_0 / cols_safe, ScrollStrategy::Top);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w_full()
                            .pl(indent)
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .when(is_active, |el| el.font_weight(FontWeight::SEMIBOLD))
                                    .text_color(if is_active {
                                        cx.theme().foreground
                                    } else {
                                        cx.theme().muted_foreground
                                    })
                                    .truncate()
                                    .child(SharedString::from(item.title.clone())),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(cx.theme().muted_foreground)
                                    .child(SharedString::from(item.page_1.to_string())),
                            ),
                    ),
            );
        }

        list.into_any_element()
    }

    fn render_doc_viewer_spread_canvas(
        &self,
        total_pages: usize,
        cols: usize,
        sheet_w: f32,
        sheet_h: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let cols_safe = cols.max(1);
        let row_count = total_pages.div_ceil(cols_safe);
        let zoom_pct = self.doc_viewer_zoom_pct.clamp(40, 200);

        div()
            .flex_1()
            .h_full()
            .bg(cx.theme().muted)
            .child(
                uniform_list(
                    "doc-viewer-spread-list",
                    row_count,
                    cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                        if let (Some(first_row), Some(last_row)) =
                            (range.clone().next(), range.clone().last())
                        {
                            let p_start = (first_row * cols_safe).min(total_pages);
                            let p_end = ((last_row + 1) * cols_safe).min(total_pages);
                            if p_start < p_end {
                                this.request_pdf_pages_at_zoom(p_start..p_end, zoom_pct, cx);
                            }
                        }
                        let mut out = Vec::with_capacity(range.len());
                        for row_idx in range {
                            let start_idx = row_idx * cols_safe;
                            let end_idx = (start_idx + cols_safe).min(total_pages);
                            let mut row = div()
                                .id(ElementId::Name(format!("doc-spread-row-{row_idx}").into()))
                                .w_full()
                                .px_6()
                                .py_3()
                                .h_flex()
                                .items_start()
                                .justify_center()
                                .gap_6();
                            for page_idx in start_idx..end_idx {
                                let cached = this
                                    .pdf_studio
                                    .page_cache
                                    .get(&(page_idx, zoom_pct))
                                    .cloned()
                                    .or_else(|| {
                                        this.pdf_studio
                                            .page_cache
                                            .iter()
                                            .find(|((p, _), _)| *p == page_idx)
                                            .map(|(_, img)| Arc::clone(img))
                                    })
                                    .or_else(|| this.pdf_studio.thumb_cache.get(&page_idx).cloned());
                                row = row.child(render_spread_sheet(
                                    cached,
                                    page_idx,
                                    sheet_w,
                                    sheet_h,
                                    cx,
                                ));
                            }
                            out.push(row);
                        }
                        out
                    }),
                )
                .track_scroll(&self.doc_viewer_scroll)
                .size_full(),
            )
    }
}

fn render_spread_sheet(
    cached: Option<Arc<Image>>,
    page_idx: usize,
    sheet_w: f32,
    sheet_h: f32,
    cx: &gpui_kit::App,
) -> impl IntoElement + use<> {
    let has_img = cached.is_some();
    let body = render_page_surface(page_idx, cached, false, cx);
    div()
        .id(ElementId::Name(format!("doc-spread-sheet-{page_idx}").into()))
        .w(px(sheet_w))
        .h(px(sheet_h))
        .flex_shrink_0()
        .rounded(px(2.0))
        .border_1()
        .border_color(cx.theme().border)
        .bg(if has_img {
            rgb(0x00FF_FFFF).into()
        } else {
            cx.theme().popover
        })
        .shadow_md()
        .overflow_hidden()
        .child(body)
}

fn render_page_surface(
    page_idx: usize,
    cached: Option<Arc<Image>>,
    is_thumb: bool,
    cx: &gpui_kit::App,
) -> AnyElement {
    if let Some(image) = cached {
        let fade_id = if is_thumb {
            ElementId::Name(format!("doc-thumb-fade-{page_idx}").into())
        } else {
            ElementId::Name(format!("doc-sheet-fade-{page_idx}").into())
        };
        motion::fade_in_once(fade_id, 180, img(ImageSource::Image(image)).size_full())
    } else if is_thumb {
        render_thumb_skeleton(cx)
    } else {
        render_sheet_skeleton(cx)
    }
}

fn render_thumb_skeleton(cx: &gpui_kit::App) -> AnyElement {
    div()
        .size_full()
        .p_2()
        .v_flex()
        .gap_1p5()
        .child(
            Skeleton::new()
                .w(relative(0.58))
                .h(px(4.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w_full()
                .h(px(3.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.86))
                .h(px(3.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.68))
                .h(px(3.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.92))
                .h(px(3.0))
                .rounded(cx.theme().radius),
        )
        .into_any_element()
}

fn render_sheet_skeleton(cx: &gpui_kit::App) -> AnyElement {
    div()
        .size_full()
        .p_8()
        .v_flex()
        .gap_3()
        .child(
            Skeleton::new()
                .w(relative(0.46))
                .h(px(14.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w_full()
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.94))
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.78))
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w_full()
                .h(px(96.0))
                .my_2()
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w_full()
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.84))
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .child(
            Skeleton::new()
                .secondary()
                .w(relative(0.62))
                .h(px(8.0))
                .rounded(cx.theme().radius),
        )
        .into_any_element()
}

fn extract_headings_from_source(
    text: &str,
    is_markdown: bool,
    out: &mut Vec<(u8, String)>,
) {
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || trimmed.is_empty() {
            continue;
        }
        let marker = if is_markdown { '#' } else { '=' };
        let count = trimmed.bytes().take_while(|&b| b == marker as u8).count();
        if (1..=3).contains(&count) && trimmed.as_bytes().get(count) == Some(&b' ') {
            let title = trimmed[count + 1..].trim();
            if !title.is_empty() {
                let level = u8::try_from(count).unwrap_or(1);
                out.push((level, title.to_owned()));
            }
        }
    }
}

fn render_doc_viewer_error(err: String, cx: &gpui_kit::App) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            div()
                .w_full()
                .max_w(px(540.0))
                .p_4()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().danger.opacity(0.45))
                .bg(cx.theme().danger.opacity(0.08))
                .v_flex()
                .gap_2()
                .child(
                    div()
                        .h_flex()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().danger)
                        .child(
                            Icon::new(LucideIcon::TriangleAlert)
                                .xsmall()
                                .text_color(cx.theme().danger),
                        )
                        .child("Compilation Error"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().foreground)
                        .child(err),
                ),
        )
        .into_any_element()
}
