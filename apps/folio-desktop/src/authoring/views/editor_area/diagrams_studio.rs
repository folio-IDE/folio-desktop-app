//! Diagrams Studio powered by Kroki HTTP API (`https://github.com/yuzutech/kroki`).

use std::path::PathBuf;
use std::time::Duration;

use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, ClipboardItem, Context, FontWeight, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, SharedString, Styled as _, StyledImage as _, Window, div, img,
    px, relative,
};

use crate::shell::FolioShell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KrokiDiagramKind {
    Mermaid,
    PlantUml,
    D2,
    Graphviz,
    Structurizr,
    Dbml,
    VegaLite,
}

impl KrokiDiagramKind {
    pub(crate) const ALL: [Self; 7] = [
        Self::Mermaid,
        Self::PlantUml,
        Self::D2,
        Self::Graphviz,
        Self::Structurizr,
        Self::Dbml,
        Self::VegaLite,
    ];

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Mermaid => "mermaid",
            Self::PlantUml => "plantuml",
            Self::D2 => "d2",
            Self::Graphviz => "graphviz",
            Self::Structurizr => "structurizr",
            Self::Dbml => "dbml",
            Self::VegaLite => "vegalite",
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Mermaid => "Mermaid",
            Self::PlantUml => "PlantUML",
            Self::D2 => "D2",
            Self::Graphviz => "Graphviz",
            Self::Structurizr => "Structurizr",
            Self::Dbml => "DBML",
            Self::VegaLite => "Vega-Lite",
        }
    }

    pub(crate) const fn sample_source(self) -> &'static str {
        match self {
            Self::Mermaid => "flowchart LR\n  A[Inicio] --> B[Proceso]\n  B --> C[Resultado]",
            Self::PlantUml => "@startuml\nAlice -> Bob: Solicitud\nBob --> Alice: Respuesta\n@enduml",
            Self::D2 => "usuario -> api: POST /mermaid/svg\napi -> motor: Render\nmotor -> usuario: Imagen",
            Self::Graphviz => "digraph G {\n  rankdir=LR;\n  Entrada -> Proceso -> Salida;\n}",
            Self::Structurizr => "workspace {\n  model {\n    user = person \"Usuario\"\n    sys = softwareSystem \"Folio\"\n    user -> sys \"Edita documentos\"\n  }\n  views {\n    systemContext sys {\n      include *\n      autolayout lr\n    }\n  }\n}",
            Self::Dbml => "Table users {\n  id integer [primary key]\n  name varchar\n}\nTable posts {\n  id integer [primary key]\n  user_id integer [ref: > users.id]\n}",
            Self::VegaLite => "{\n  \"$schema\": \"https://vega.github.io/schema/vega-lite/v5.json\",\n  \"data\": {\"values\": [{\"a\": \"A\", \"b\": 28}, {\"a\": \"B\", \"b\": 55}, {\"a\": \"C\", \"b\": 43}]},\n  \"mark\": \"bar\",\n  \"encoding\": {\"x\": {\"field\": \"a\"}, \"y\": {\"field\": \"b\", \"type\": \"quantitative\"}}\n}",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KrokiOutputFormat {
    Svg,
    Png,
}

impl KrokiOutputFormat {
    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Svg => "SVG",
            Self::Png => "PNG",
        }
    }
}

struct KrokiRenderOutput {
    path: PathBuf,
    dims: Option<(f32, f32)>,
    bytes: Vec<u8>,
}

impl FolioShell {
    /// Opens the Kroki-powered Diagrams Studio view.
    pub(crate) fn open_diagrams_studio(&mut self, cx: &mut Context<Self>) {
        self.diagrams_studio_open = true;
        self.assets_catalog_open = false;
        self.doc_viewer_open = false;
        self.pdf_studio.open = false;
        self.settings_open = false;
        self.app_menu_open = false;
        self.active_diff = None;
        self.selected_commit = None;
        cx.notify();
    }

    /// Sends the active diagram source to the configured Kroki endpoint and caches the preview.
    pub(crate) fn render_kroki_diagram(&mut self, cx: &mut Context<Self>) {
        let source = self.diagrams_source_input.read(cx).value().to_string();
        if source.trim().is_empty() {
            return;
        }
        let endpoint = self
            .diagrams_endpoint_input
            .read(cx)
            .value()
            .trim()
            .trim_end_matches('/')
            .to_owned();
        let endpoint = if endpoint.is_empty() {
            "https://kroki.io".to_owned()
        } else {
            endpoint
        };
        let engine_slug = self.diagrams_engine.slug();
        let fmt_slug = self.diagrams_output_format.slug();
        let url = if engine_slug == "mermaid" && fmt_slug == "svg" {
            format!("{endpoint}/{engine_slug}/{fmt_slug}?static")
        } else {
            format!("{endpoint}/{engine_slug}/{fmt_slug}")
        };
        let payload = if engine_slug == "mermaid" {
            serde_json::json!({
                "diagram_source": source,
                "diagram_options": {
                    "html-labels": false,
                    "flowchart_html-labels": false,
                    "flowchart-html-labels": false,
                }
            })
        } else {
            serde_json::json!({
                "diagram_source": source,
            })
        };

        self.diagrams_rendering = true;
        self.diagrams_error = None;
        self.diagrams_status_note = None;
        cx.notify();

        let ext = fmt_slug.to_owned();
        cx.spawn(async move |this, cx| {
            let result: Result<KrokiRenderOutput, String> = cx
                .background_executor()
                .spawn(async move {
                    let client = reqwest::blocking::Client::builder()
                        .timeout(Duration::from_secs(20))
                        .build()
                        .map_err(|e| format!("HTTP client error: {e}"))?;
                    let body = serde_json::to_vec(&payload)
                        .map_err(|e| format!("Failed encoding Kroki JSON payload: {e}"))?;
                    let resp = client
                        .post(&url)
                        .header("Content-Type", "application/json")
                        .body(body)
                        .send()
                        .map_err(|e| format!("Kroki request failed ({url}): {e}"))?;
                    let status = resp.status();
                    if !status.is_success() {
                        let msg = resp.text().unwrap_or_default();
                        return Err(format!("Kroki returned {status}: {}", msg.trim()));
                    }
                    let bytes = resp
                        .bytes()
                        .map_err(|e| format!("Failed reading Kroki body: {e}"))?
                        .to_vec();
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_millis());
                    let temp_path = std::env::temp_dir()
                        .join(format!("folio-kroki-{}-{stamp}.{ext}", std::process::id()));
                    std::fs::write(&temp_path, &bytes)
                        .map_err(|e| format!("Failed writing preview file: {e}"))?;
                    let dims = detect_diagram_dimensions(&temp_path, &bytes, &ext);
                    Ok(KrokiRenderOutput { path: temp_path, dims, bytes })
                })
                .await;

            let _ = this.update(cx, |shell, cx| {
                shell.diagrams_rendering = false;
                match result {
                    Ok(KrokiRenderOutput { path, dims, bytes }) => {
                        shell.diagrams_preview_path = Some(path);
                        shell.diagrams_preview_dims = dims;
                        shell.diagrams_preview_bytes = Some(bytes);
                        shell.diagrams_zoom_pct = compute_fit_zoom_pct(dims, 720.0, 560.0);
                        shell.diagrams_error = None;
                    }
                    Err(err) => {
                        shell.diagrams_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_kroki_diagram_to_assets(&mut self, cx: &mut Context<Self>) {
        let Some(bytes) = self.diagrams_preview_bytes.as_ref() else {
            return;
        };
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let raw_name = self.diagrams_filename_input.read(cx).value().trim().to_owned();
        let stem = sanitize_diagram_stem(&raw_name);
        let ext = self.diagrams_output_format.slug();
        let rel_path = format!("assets/diagrams/{stem}.{ext}");
        let abs_path = ws.root().join(&rel_path);
        if let Some(parent) = abs_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&abs_path, bytes) {
            Ok(()) => {
                self.diagrams_status_note = Some(
                    self.t(
                        &LocalizedMessage::new(keys::IDE_DIAGRAMS_SAVED_NOTE)
                            .with_arg("path", rel_path),
                    )
                    .to_string(),
                );
                self.diagrams_error = None;
                self.sync_explorer_tree(cx);
                self.refresh_assets_catalog_if_open();
            }
            Err(err) => {
                self.diagrams_error = Some(format!("Failed saving diagram: {err}"));
            }
        }
        cx.notify();
    }

    pub(super) fn render_diagrams_studio(
        &self,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let header = self.render_diagrams_header(cx);
        let left_pane = self.render_diagrams_editor_pane(cx);
        let right_pane = self.render_diagrams_preview_pane(cx);

        let split = h_resizable("diagrams-studio-split")
            .child(
                resizable_panel()
                    .size(px(460.0))
                    .size_range(px(280.0)..px(820.0))
                    .child(left_pane),
            )
            .child(resizable_panel().child(right_pane));

        div()
            .size_full()
            .v_flex()
            .bg(cx.theme().background)
            .overflow_hidden()
            .child(header)
            .child(div().flex_1().min_h_0().w_full().child(split))
            .into_any_element()
    }

    #[expect(clippy::too_many_lines)]
    fn render_diagrams_header(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let title = self.t(&LocalizedMessage::new(keys::IDE_NAV_DIAGRAMS));
        let render_lbl = self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_RENDER));
        let save_lbl = self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_SAVE_ASSET));
        let copy_lbl = self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_COPY_SNIPPET));

        let engine_idx = KrokiDiagramKind::ALL
            .iter()
            .position(|&k| k == self.diagrams_engine)
            .unwrap_or(0);
        let mut engine_tabs = TabBar::new("diagrams-engine-tabs")
            .pill()
            .xsmall()
            .selected_index(engine_idx)
            .on_click(cx.listener(|this, idx: &usize, win, cx| {
                if let Some(&kind) = KrokiDiagramKind::ALL.get(*idx) {
                    this.diagrams_engine = kind;
                    this.diagrams_source_input.update(cx, |input, cx| {
                        input.set_value(kind.sample_source(), win, cx);
                    });
                    this.diagrams_error = None;
                    cx.notify();
                }
            }));
        for kind in KrokiDiagramKind::ALL {
            engine_tabs = engine_tabs.child(Tab::new().label(kind.label()));
        }

        let fmt_idx = usize::from(self.diagrams_output_format == KrokiOutputFormat::Png);
        let fmt_tabs = TabBar::new("diagrams-format-tabs")
            .pill()
            .xsmall()
            .selected_index(fmt_idx)
            .on_click(cx.listener(|this, idx: &usize, _, cx| {
                this.diagrams_output_format = if *idx == 1 {
                    KrokiOutputFormat::Png
                } else {
                    KrokiOutputFormat::Svg
                };
                cx.notify();
            }))
            .child(Tab::new().label(KrokiOutputFormat::Svg.label()))
            .child(Tab::new().label(KrokiOutputFormat::Png.label()));

        let has_preview = self.diagrams_preview_bytes.is_some();
        let has_ws = self.workspace.is_some();
        let stem = sanitize_diagram_stem(self.diagrams_filename_input.read(cx).value().trim());
        let ext = self.diagrams_output_format.slug();
        let snippet = format!("![{stem}](assets/diagrams/{stem}.{ext})");

        div()
            .w_full()
            .px_4()
            .py_2p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .v_flex()
            .gap_2()
            .child(
                div()
                    .w_full()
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
                                Icon::new(LucideIcon::GitFork)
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
                            .child(Tag::secondary().xsmall().child("Kroki API")),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div().w(px(160.0)).child(
                                    Input::new(&self.diagrams_endpoint_input).xsmall(),
                                ),
                            )
                            .child(
                                div().w(px(120.0)).child(
                                    Input::new(&self.diagrams_filename_input).xsmall(),
                                ),
                            )
                            .child(fmt_tabs)
                            .child(
                                Button::new("diagrams-render-btn")
                                    .primary()
                                    .xsmall()
                                    .disabled(self.diagrams_rendering)
                                    .icon(LucideIcon::Play)
                                    .label(render_lbl)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.render_kroki_diagram(cx);
                                    })),
                            )
                            .child(
                                Button::new("diagrams-save-btn")
                                    .outline()
                                    .xsmall()
                                    .disabled(!has_preview || !has_ws)
                                    .icon(LucideIcon::Download)
                                    .label(save_lbl)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_kroki_diagram_to_assets(cx);
                                    })),
                            )
                            .child(
                                Button::new("diagrams-copy-snippet-btn")
                                    .ghost()
                                    .xsmall()
                                    .icon(LucideIcon::Copy)
                                    .tooltip(copy_lbl)
                                    .on_click(move |_, _, app| {
                                        app.write_to_clipboard(ClipboardItem::new_string(
                                            snippet.clone(),
                                        ));
                                    }),
                            ),
                    ),
            )
            .child(engine_tabs)
    }

    fn render_diagrams_editor_pane(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut editor = Editor::new(&self.diagrams_source_input)
            .bordered(false)
            .h(relative(1.0))
            .text_size(px(f32::from(self.config.editor.font_size_px)));
        if let Some(ref family) = self.config.editor.font_family {
            editor = editor.font_family(family.clone());
        }

        div()
            .size_full()
            .bg(cx.theme().background)
            .p_2()
            .child(editor)
    }

    #[expect(clippy::too_many_lines)]
    fn render_diagrams_preview_pane(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let body: AnyElement = if self.diagrams_rendering {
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
                        .child(self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_RENDERING))),
                )
                .into_any_element()
        } else if let Some(ref err) = self.diagrams_error {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .child(
                    div()
                        .max_w(px(480.0))
                        .p_4()
                        .rounded(cx.theme().radius_lg)
                        .border_1()
                        .border_color(cx.theme().danger.opacity(0.45))
                        .bg(cx.theme().danger.opacity(0.08))
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child(SharedString::from(err.clone())),
                )
                .into_any_element()
        } else if let Some(ref path) = self.diagrams_preview_path {
            let zoom_pct = self.diagrams_zoom_pct.clamp(25, 300);
            let (disp_w, disp_h) = scaled_diagram_box(self.diagrams_preview_dims, zoom_pct);
            div()
                .id("diagrams-preview-scroll")
                .size_full()
                .overflow_scrollbar()
                .child(
                    div()
                        .min_w_full()
                        .min_h_full()
                        .p_6()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .p_4()
                                .rounded(cx.theme().radius_lg)
                                .border_1()
                                .border_color(cx.theme().border)
                                .bg(gpui_kit::gpui::rgb(0x00FF_FFFF))
                                .shadow_sm()
                                .overflow_hidden()
                                .child(
                                    img(path.clone())
                                        .w(px(disp_w))
                                        .h(px(disp_h))
                                        .object_fit(ObjectFit::Contain),
                                ),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_EMPTY_PREVIEW)))
                .into_any_element()
        };

        let zoom_pct = self.diagrams_zoom_pct.clamp(25, 300);
        let has_preview = self.diagrams_preview_path.is_some();

        div()
            .size_full()
            .bg(cx.theme().muted)
            .v_flex()
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py_1p5()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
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
                            .children(self.diagrams_status_note.as_ref().map(|note| {
                                div()
                                    .h_flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        Icon::new(LucideIcon::Check)
                                            .xsmall()
                                            .text_color(cx.theme().success),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(SharedString::from(note.clone())),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new("diagrams-zoom-out")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_preview || zoom_pct <= 25)
                                    .icon(LucideIcon::Minus)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.diagrams_zoom_pct =
                                            this.diagrams_zoom_pct.saturating_sub(15).max(25);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-reset")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_preview)
                                    .label(format!("{zoom_pct}%"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.diagrams_zoom_pct = 100;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-in")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_preview || zoom_pct >= 300)
                                    .icon(LucideIcon::Plus)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.diagrams_zoom_pct =
                                            (this.diagrams_zoom_pct + 15).min(300);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-fit")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_preview)
                                    .icon(LucideIcon::Maximize2)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.diagrams_zoom_pct = compute_fit_zoom_pct(
                                            this.diagrams_preview_dims,
                                            720.0,
                                            560.0,
                                        );
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(div().flex_1().min_h_0().w_full().child(body))
    }
}

fn detect_diagram_dimensions(
    path: &std::path::Path,
    bytes: &[u8],
    ext: &str,
) -> Option<(f32, f32)> {
    if ext == "svg"
        && let Ok(text) = std::str::from_utf8(bytes)
        && let Some(idx) = text.find("viewBox=\"")
    {
        let rest = &text[idx + 9..];
        if let Some(end) = rest.find('"') {
            let nums: Vec<f32> = rest[..end]
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();
            if nums.len() == 4 && nums[2] > 0.0 && nums[3] > 0.0 {
                return Some((nums[2], nums[3]));
            }
        }
    }
    #[expect(clippy::cast_precision_loss)]
    imagesize::size(path)
        .ok()
        .filter(|d| d.width > 0 && d.height > 0)
        .map(|d| (d.width as f32, d.height as f32))
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn compute_fit_zoom_pct(dims: Option<(f32, f32)>, max_w: f32, max_h: f32) -> u16 {
    let Some((w, h)) = dims.filter(|(w, h)| *w > 0.0 && *h > 0.0) else {
        return 100;
    };
    let scale = (max_w / w).min(max_h / h).clamp(0.25, 1.5);
    ((scale * 100.0).round() as u16).clamp(25, 300)
}

fn scaled_diagram_box(dims: Option<(f32, f32)>, zoom_pct: u16) -> (f32, f32) {
    let factor = f32::from(zoom_pct.clamp(25, 300)) / 100.0;
    let (base_w, base_h) = dims
        .filter(|(w, h)| *w > 0.0 && *h > 0.0)
        .unwrap_or((680.0, 480.0));
    (
        (base_w * factor).round().max(120.0),
        (base_h * factor).round().max(80.0),
    )
}

fn sanitize_diagram_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "diagram".to_owned()
    } else {
        trimmed.to_owned()
    }
}
