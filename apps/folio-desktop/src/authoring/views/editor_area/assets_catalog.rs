//! Recursive Assets Catalog view for `assets/` (virtualized grid + downscaled LRU thumbnails).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, ClipboardItem, Context, ElementId, FontWeight, ImageSource,
    InteractiveElement as _, IntoElement, ObjectFit, ParentElement as _, RenderImage, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window, div, img, px,
    uniform_list,
};

use crate::shell::FolioShell;

const MAX_ASSET_THUMBS: usize = 512;
const MAX_BATCH_THUMB_DECODES: usize = 12;
const THUMB_MAX_W: u32 = 200;
const THUMB_MAX_H: u32 = 140;
const CARD_WIDTH: f32 = 210.0;
const CARD_GAP: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AssetsFormatFilter {
    All,
    Raster,
    Vector,
}

#[derive(Debug, Clone)]
pub(crate) struct AssetCatalogItem {
    pub abs_path: PathBuf,
    pub rel_path: String,
    pub file_name: String,
    pub format_badge: String,
    pub is_vector: bool,
    pub dimensions: Option<(usize, usize)>,
    pub size_bytes: u64,
}

/// Recursively scans `<root>/assets` (including all nested subdirectories) for images.
pub(crate) fn scan_workspace_assets(root: &Path) -> Vec<AssetCatalogItem> {
    let assets_dir = root.join("assets");
    if !assets_dir.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    collect_assets_recursive(root, &assets_dir, &mut out);
    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    out
}

fn collect_assets_recursive(root: &Path, dir: &Path, out: &mut Vec<AssetCatalogItem>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_assets_recursive(root, &path, out);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
            continue;
        };
        let ext_lc = ext.to_ascii_lowercase();
        let is_supported = matches!(
            ext_lc.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "webp"
                | "gif"
                | "svg"
                | "avif"
                | "tiff"
                | "tif"
                | "bmp"
                | "ico"
        );
        if !is_supported {
            continue;
        }
        let rel_path = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let file_name = path.file_name().map_or_else(
            || rel_path.clone(),
            |n| n.to_string_lossy().into_owned(),
        );
        let size_bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
        let dimensions = imagesize::size(&path).ok().map(|d| (d.width, d.height));
        let format_badge = ext_lc.to_ascii_uppercase();
        let is_vector = ext_lc == "svg";

        out.push(AssetCatalogItem {
            abs_path: path,
            rel_path,
            file_name,
            format_badge,
            is_vector,
            dimensions,
            size_bytes,
        });
    }
}

fn decode_downscaled_thumbnail(path: &Path) -> Option<Arc<RenderImage>> {
    let reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let decoded = reader.decode().ok()?;
    let thumb = if decoded.width() > THUMB_MAX_W || decoded.height() > THUMB_MAX_H {
        decoded.resize(THUMB_MAX_W, THUMB_MAX_H, image::imageops::FilterType::Triangle)
    } else {
        decoded
    };
    let mut bgra = thumb.to_rgba8();
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])))
}

impl FolioShell {
    /// Opens the recursive `assets/` image catalog view.
    pub(crate) fn open_assets_catalog(&mut self, cx: &mut Context<Self>) {
        if let Some(ws) = self.workspace.as_ref() {
            self.assets_catalog_items = scan_workspace_assets(ws.root());
        } else {
            self.assets_catalog_items.clear();
        }
        self.assets_thumb_cache.clear();
        self.assets_thumb_lru.clear();
        self.assets_thumb_loading.clear();
        self.assets_thumb_failed.clear();
        self.assets_catalog_open = true;
        self.project_settings_open = false;
        self.diagrams_studio_open = false;
        self.doc_viewer_open = false;
        self.pdf_studio.open = false;
        self.settings_open = false;
        self.app_menu_open = false;
        self.active_diff = None;
        self.selected_commit = None;
        cx.notify();
    }

    pub(crate) fn refresh_assets_catalog_if_open(&mut self) {
        if self.assets_catalog_open
            && let Some(ws) = self.workspace.as_ref()
        {
            self.assets_catalog_items = scan_workspace_assets(ws.root());
            self.assets_thumb_cache.clear();
            self.assets_thumb_lru.clear();
            self.assets_thumb_loading.clear();
            self.assets_thumb_failed.clear();
        }
    }

    fn cache_asset_thumb(&mut self, path: PathBuf, image: Arc<RenderImage>) {
        self.assets_thumb_lru.retain(|p| p != &path);
        self.assets_thumb_lru.push_back(path.clone());
        self.assets_thumb_cache.insert(path, image);
        while self.assets_thumb_lru.len() > MAX_ASSET_THUMBS {
            if let Some(oldest) = self.assets_thumb_lru.pop_front() {
                self.assets_thumb_cache.remove(&oldest);
            }
        }
    }

    fn request_asset_thumbs(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        if !self.assets_thumb_loading.is_empty() {
            return;
        }
        let batch: Vec<PathBuf> = paths
            .iter()
            .filter(|p| {
                !self.assets_thumb_cache.contains_key(*p)
                    && !self.assets_thumb_loading.contains(*p)
                    && !self.assets_thumb_failed.contains(*p)
            })
            .take(MAX_BATCH_THUMB_DECODES)
            .cloned()
            .collect();
        if batch.is_empty() {
            return;
        }
        for path in &batch {
            self.assets_thumb_loading.insert(path.clone());
        }

        cx.spawn(async move |this, cx| {
            let decoded_batch: Vec<(PathBuf, Option<Arc<RenderImage>>)> = cx
                .background_executor()
                .spawn(async move {
                    std::thread::scope(|scope| {
                        #[expect(clippy::needless_collect)]
                        let handles: Vec<_> = batch
                            .into_iter()
                            .map(|path| {
                                scope.spawn(move || {
                                    let img = decode_downscaled_thumbnail(&path);
                                    (path, img)
                                })
                            })
                            .collect();
                        handles
                            .into_iter()
                            .filter_map(|h| h.join().ok())
                            .collect()
                    })
                })
                .await;

            let _ = this.update(cx, |shell, cx| {
                for (path_key, render_opt) in decoded_batch {
                    shell.assets_thumb_loading.remove(&path_key);
                    if !shell.assets_catalog_open {
                        continue;
                    }
                    if let Some(image) = render_opt {
                        shell.cache_asset_thumb(path_key, image);
                    } else {
                        shell.assets_thumb_failed.insert(path_key);
                    }
                }
                if shell.assets_catalog_open {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn compute_assets_columns(&self, window: &Window) -> usize {
        let viewport_w = f32::from(window.viewport_size().width);
        let sidebar_w = if self.sidebar_open { 236.0 } else { 0.0 };
        let agent_w = if self.agent_panel.open { 360.0 } else { 0.0 };
        let avail_w = (viewport_w - sidebar_w - agent_w - 40.0).max(CARD_WIDTH);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        {
            ((avail_w + CARD_GAP) / (CARD_WIDTH + CARD_GAP))
                .floor()
                .max(1.0) as usize
        }
    }

    #[expect(clippy::too_many_lines)]
    pub(super) fn render_assets_catalog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self.assets_filter.trim().to_lowercase();
        let filtered: Vec<AssetCatalogItem> = self
            .assets_catalog_items
            .iter()
            .filter(|item| match self.assets_format_filter {
                AssetsFormatFilter::All => true,
                AssetsFormatFilter::Raster => !item.is_vector,
                AssetsFormatFilter::Vector => item.is_vector,
            })
            .filter(|item| {
                query.is_empty()
                    || item.file_name.to_lowercase().contains(&query)
                    || item.rel_path.to_lowercase().contains(&query)
                    || item.format_badge.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        let header = self.render_assets_catalog_header(filtered.len(), cx);
        let empty_lbl = self.t(&LocalizedMessage::new(keys::IDE_ASSETS_EMPTY));
        let copy_lbl = self.t(&LocalizedMessage::new(keys::IDE_ASSETS_COPY_PATH));

        let body: AnyElement = if filtered.is_empty() {
            div()
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(empty_lbl)
                .into_any_element()
        } else {
            let cols = self.compute_assets_columns(window);
            let row_count = filtered.len().div_ceil(cols);
            let items_arc = Arc::new(filtered);
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .image_cache(self.assets_image_cache.clone())
                .child(
                    uniform_list(
                        "assets-catalog-grid",
                        row_count,
                        cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                            let mut needed_thumbs = Vec::new();
                            if let (Some(first_row), Some(last_row)) =
                                (range.clone().next(), range.clone().last())
                            {
                                let start_ix = first_row.saturating_sub(2) * cols;
                                let end_ix = ((last_row + 5) * cols).min(items_arc.len());
                                for item in &items_arc[start_ix..end_ix] {
                                    if !item.is_vector {
                                        needed_thumbs.push(item.abs_path.clone());
                                    }
                                }
                            }
                            if !needed_thumbs.is_empty() {
                                this.request_asset_thumbs(&needed_thumbs, cx);
                            }

                            let mut rows = Vec::with_capacity(range.len());
                            for row_idx in range {
                                let start_ix = row_idx * cols;
                                let end_ix = (start_ix + cols).min(items_arc.len());
                                let mut row = div()
                                    .id(ElementId::Name(format!("assets-row-{row_idx}").into()))
                                    .w_full()
                                    .px_5()
                                    .py_2()
                                    .h_flex()
                                    .items_start()
                                    .gap_4();
                                for ix in start_ix..end_ix {
                                    let item = &items_arc[ix];
                                    let cached = this.assets_thumb_cache.get(&item.abs_path).cloned();
                                    let failed = this.assets_thumb_failed.contains(&item.abs_path);
                                    row = row.child(Self::render_asset_card(
                                        ix,
                                        item,
                                        cached,
                                        failed,
                                        copy_lbl.clone(),
                                        cx,
                                    ));
                                }
                                rows.push(row);
                            }
                            rows
                        }),
                    )
                    .track_scroll(&self.assets_scroll)
                    .size_full(),
                )
                .into_any_element()
        };

        div()
            .size_full()
            .v_flex()
            .bg(cx.theme().background)
            .overflow_hidden()
            .child(header)
            .child(body)
            .into_any_element()
    }

    fn render_assets_catalog_header(
        &self,
        count: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let title = self.t(&LocalizedMessage::new(keys::IDE_NAV_ASSETS));
        let all_lbl = self.t(&LocalizedMessage::new(keys::IDE_ASSETS_FILTER_ALL));
        let raster_lbl = self.t(&LocalizedMessage::new(keys::IDE_ASSETS_FILTER_RASTER));
        let vector_lbl = self.t(&LocalizedMessage::new(keys::IDE_ASSETS_FILTER_VECTOR));
        let filter_idx = match self.assets_format_filter {
            AssetsFormatFilter::All => 0,
            AssetsFormatFilter::Raster => 1,
            AssetsFormatFilter::Vector => 2,
        };

        div()
            .w_full()
            .px_5()
            .py_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .h_flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::new(LucideIcon::Image)
                            .small()
                            .text_color(cx.theme().primary),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .child(title),
                    )
                    .child(Tag::secondary().xsmall().child(count.to_string())),
            )
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        TabBar::new("assets-catalog-filter-tabs")
                            .pill()
                            .xsmall()
                            .selected_index(filter_idx)
                            .on_click(cx.listener(|this, idx: &usize, _, cx| {
                                this.assets_format_filter = match *idx {
                                    1 => AssetsFormatFilter::Raster,
                                    2 => AssetsFormatFilter::Vector,
                                    _ => AssetsFormatFilter::All,
                                };
                                cx.notify();
                            }))
                            .child(Tab::new().label(all_lbl))
                            .child(Tab::new().label(raster_lbl))
                            .child(Tab::new().label(vector_lbl)),
                    )
                    .child(
                        div().w(px(210.0)).child(
                            Input::new(&self.assets_filter_input)
                                .small()
                                .prefix(Icon::new(LucideIcon::Search).xsmall()),
                        ),
                    ),
            )
    }

    #[expect(clippy::too_many_lines)]
    fn render_asset_card(
        ix: usize,
        item: &AssetCatalogItem,
        cached_thumb: Option<Arc<RenderImage>>,
        decode_failed: bool,
        copy_lbl: SharedString,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let abs_for_preview = item.abs_path.clone();
        let rel_for_copy = item.rel_path.clone();
        let dims_label = item
            .dimensions
            .map_or_else(|| "—".to_owned(), |(w, h)| format!("{w}×{h}"));
        let size_label = format_asset_size(item.size_bytes);

        let thumb_el: AnyElement = if item.is_vector {
            img(item.abs_path.clone())
                .max_w(px(192.0))
                .max_h(px(120.0))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else if let Some(image) = cached_thumb {
            img(ImageSource::Render(image))
                .max_w(px(192.0))
                .max_h(px(120.0))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else if decode_failed {
            Icon::new(LucideIcon::Image)
                .large()
                .text_color(cx.theme().muted_foreground)
                .into_any_element()
        } else {
            div()
                .w(px(140.0))
                .h(px(88.0))
                .rounded(cx.theme().radius)
                .bg(cx.theme().skeleton.opacity(0.45))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(LucideIcon::Image)
                        .small()
                        .text_color(cx.theme().muted_foreground.opacity(0.6)),
                )
                .into_any_element()
        };

        div()
            .id(ElementId::Name(format!("asset-card-{ix}").into()))
            .w(px(CARD_WIDTH))
            .flex_shrink_0()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            .overflow_hidden()
            .v_flex()
            .hover(|s| s.border_color(cx.theme().primary.opacity(0.6)))
            .child(
                div()
                    .id(ElementId::Name(format!("asset-thumb-{ix}").into()))
                    .w_full()
                    .h(px(136.0))
                    .bg(cx.theme().muted.opacity(0.55))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_2()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.preview_image_path = Some(abs_for_preview.clone());
                        cx.notify();
                    }))
                    .child(thumb_el),
            )
            .child(
                div()
                    .w_full()
                    .p_2p5()
                    .v_flex()
                    .gap_1p5()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().foreground)
                                    .truncate()
                                    .child(SharedString::from(item.file_name.clone())),
                            )
                            .child(Tag::secondary().xsmall().child(item.format_badge.clone())),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(SharedString::from(item.rel_path.clone())),
                    )
                    .child(
                        div()
                            .w_full()
                            .pt_0p5()
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!("{dims_label} · {size_label}")),
                            )
                            .child(
                                Button::new(("asset-copy-path", ix))
                                    .ghost()
                                    .xsmall()
                                    .icon(LucideIcon::Copy)
                                    .tooltip(copy_lbl)
                                    .on_click(move |_, _, app| {
                                        app.write_to_clipboard(ClipboardItem::new_string(
                                            rel_for_copy.clone(),
                                        ));
                                    }),
                            ),
                    ),
            )
    }
}

fn format_asset_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        #[expect(clippy::cast_precision_loss)]
        let mb = bytes as f64 / (1024.0 * 1024.0);
        format!("{mb:.1} MB")
    }
}
