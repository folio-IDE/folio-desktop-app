//! Advanced full-project Document Viewer (2-page spread + left page thumbnail rail).

use std::sync::Arc;

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, Context, ElementId, FontWeight, Image, ImageSource, InteractiveElement as _,
    IntoElement, ParentElement as _, ScrollStrategy, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, img, px, rgb, uniform_list,
};
use gpui_kit::prelude::FluentBuilder as _;

use crate::shell::FolioShell;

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
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let total_pages = self.pdf_studio.page_count;
        let current_page = if total_pages == 0 {
            0
        } else {
            self.doc_viewer_active_page.min(total_pages - 1) + 1
        };

        let subbar = self.render_doc_viewer_subbar(current_page, total_pages, cx);
        let body = if let Some(err) = self.pdf_studio.error.clone() {
            render_doc_viewer_error(err, cx)
        } else if self.pdf_studio.compiling && total_pages == 0 {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .child(Spinner::new().small().color(cx.theme().primary))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(self.t(&LocalizedMessage::new(keys::PREVIEW_COMPILING))),
                )
                .into_any_element()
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
            div()
                .size_full()
                .h_flex()
                .overflow_hidden()
                .child(self.render_doc_viewer_thumbnails(total_pages, cx))
                .child(self.render_doc_viewer_spread_canvas(total_pages, cx))
                .into_any_element()
        };

        div()
            .size_full()
            .v_flex()
            .bg(cx.theme().background)
            .overflow_hidden()
            .child(subbar)
            .child(div().flex_1().min_h_0().w_full().child(body))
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
        let page_lbl = if total_pages > 0 {
            Some(
                self.t(
                    &LocalizedMessage::new(keys::IDE_PREVIEW_PAGE_OF)
                        .with_arg("current", current_page.to_string())
                        .with_arg("total", total_pages.to_string()),
                ),
            )
        } else {
            None
        };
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

    fn render_doc_viewer_thumbnails(
        &self,
        total_pages: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let aspect = self.page_aspect_ratio();
        let thumb_w = 68.0_f32;
        let thumb_h = (thumb_w * aspect).round();

        div()
            .w(px(116.0))
            .h_full()
            .flex_shrink_0()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .py_2()
            .child(
                uniform_list(
                    "doc-viewer-thumb-rail",
                    total_pages,
                    cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                        let active = this.doc_viewer_active_page;
                        let cache_zoom = this.pdf_studio.zoom_pct;
                        if range.clone().any(|idx| {
                            !this.pdf_studio.page_cache.contains_key(&(idx, cache_zoom))
                        }) {
                            this.request_pdf_pages(range.clone(), cx);
                        }
                        let mut out = Vec::with_capacity(range.len());
                        for idx in range {
                            let is_active = idx == active;
                            let cached =
                                this.pdf_studio.page_cache.get(&(idx, cache_zoom)).cloned();
                            let thumb_body = render_page_surface(cached, cx);
                            out.push(
                                div()
                                    .id(ElementId::Name(format!("doc-thumb-{idx}").into()))
                                    .w_full()
                                    .py_1p5()
                                    .v_flex()
                                    .items_center()
                                    .gap_1()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.doc_viewer_active_page = idx;
                                        this.doc_viewer_scroll
                                            .scroll_to_item(idx / 2, ScrollStrategy::Top);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(thumb_w))
                                            .h(px(thumb_h))
                                            .rounded(px(2.0))
                                            .bg(rgb(0x00FF_FFFF))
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
                                            .when(is_active, |el| {
                                                el.font_weight(FontWeight::SEMIBOLD)
                                            })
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
                .size_full(),
            )
    }

    fn render_doc_viewer_spread_canvas(
        &self,
        total_pages: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row_count = total_pages.div_ceil(2);
        let aspect = self.page_aspect_ratio();
        let zoom_factor = f32::from(self.doc_viewer_zoom_pct.clamp(40, 200)) / 100.0;
        let sheet_w = (560.0_f32 * zoom_factor).round();
        let sheet_h = (sheet_w * aspect).round();

        div()
            .flex_1()
            .h_full()
            .bg(cx.theme().muted)
            .child(
                uniform_list(
                    "doc-viewer-spread-list",
                    row_count,
                    cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                        let cache_zoom = this.pdf_studio.zoom_pct;
                        if let (Some(first_row), Some(last_row)) =
                            (range.clone().next(), range.clone().last())
                        {
                            let p_start = (first_row * 2).min(total_pages);
                            let p_end = ((last_row + 1) * 2).min(total_pages);
                            if p_start < p_end {
                                this.request_pdf_pages(p_start..p_end, cx);
                            }
                        }
                        let mut out = Vec::with_capacity(range.len());
                        for row_idx in range {
                            let left_idx = row_idx * 2;
                            let right_idx = left_idx + 1;

                            let left_card = render_spread_sheet(
                                this.pdf_studio.page_cache.get(&(left_idx, cache_zoom)).cloned(),
                                left_idx,
                                sheet_w,
                                sheet_h,
                                cx,
                            );
                            let right_card = (right_idx < total_pages).then(|| {
                                render_spread_sheet(
                                    this.pdf_studio
                                        .page_cache
                                        .get(&(right_idx, cache_zoom))
                                        .cloned(),
                                    right_idx,
                                    sheet_w,
                                    sheet_h,
                                    cx,
                                )
                            });

                            out.push(
                                div()
                                    .id(ElementId::Name(format!("doc-spread-row-{row_idx}").into()))
                                    .w_full()
                                    .px_6()
                                    .py_3()
                                    .h_flex()
                                    .items_start()
                                    .justify_center()
                                    .gap_6()
                                    .child(left_card)
                                    .children(right_card),
                            );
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
    let body = render_page_surface(cached, cx);
    div()
        .id(ElementId::Name(format!("doc-spread-sheet-{page_idx}").into()))
        .w(px(sheet_w))
        .h(px(sheet_h))
        .flex_shrink_0()
        .rounded(px(2.0))
        .border_1()
        .border_color(cx.theme().border)
        .bg(rgb(0x00FF_FFFF))
        .shadow_md()
        .overflow_hidden()
        .child(body)
}

fn render_page_surface(cached: Option<Arc<Image>>, cx: &gpui_kit::App) -> AnyElement {
    if let Some(image) = cached {
        img(ImageSource::Image(image)).size_full().into_any_element()
    } else {
        div()
            .size_full()
            .p_4()
            .v_flex()
            .gap_2()
            .child(div().h(px(10.0)).w(px(90.0)).rounded(px(2.0)).bg(cx.theme().muted))
            .child(div().h(px(6.0)).w_full().rounded(px(2.0)).bg(cx.theme().muted.opacity(0.6)))
            .child(div().h(px(6.0)).w_full().rounded(px(2.0)).bg(cx.theme().muted.opacity(0.6)))
            .child(div().h(px(6.0)).w(px(120.0)).rounded(px(2.0)).bg(cx.theme().muted.opacity(0.6)))
            .into_any_element()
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
