//! Recursive Assets Catalog view for `assets/` (raster & vector images).

use std::path::{Path, PathBuf};

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, ClipboardItem, Context, ElementId, FontWeight, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, Window, div, img, px,
};

use crate::shell::FolioShell;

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

impl FolioShell {
    /// Opens the recursive `assets/` image catalog view.
    pub(crate) fn open_assets_catalog(&mut self, cx: &mut Context<Self>) {
        if let Some(ws) = self.workspace.as_ref() {
            self.assets_catalog_items = scan_workspace_assets(ws.root());
        } else {
            self.assets_catalog_items.clear();
        }
        self.assets_catalog_open = true;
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
        }
    }

    pub(super) fn render_assets_catalog(
        &self,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self.assets_filter.trim().to_lowercase();
        let filtered: Vec<&AssetCatalogItem> = self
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
            let mut grid = div()
                .w_full()
                .p_5()
                .flex()
                .flex_wrap()
                .gap_4();
            for (ix, item) in filtered.into_iter().enumerate() {
                grid = grid.child(Self::render_asset_card(ix, item, copy_lbl.clone(), cx));
            }
            div()
                .id("assets-catalog-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scrollbar()
                .child(grid)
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

    fn render_asset_card(
        ix: usize,
        item: &AssetCatalogItem,
        copy_lbl: SharedString,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let abs_for_preview = item.abs_path.clone();
        let rel_for_copy = item.rel_path.clone();
        let dims_label = item
            .dimensions
            .map_or_else(|| "—".to_owned(), |(w, h)| format!("{w}×{h}"));
        let size_label = format_asset_size(item.size_bytes);

        div()
            .id(ElementId::Name(format!("asset-card-{ix}").into()))
            .w(px(210.0))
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
                    .child(
                        img(item.abs_path.clone())
                            .max_w(px(192.0))
                            .max_h(px(120.0))
                            .object_fit(ObjectFit::Contain),
                    ),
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
