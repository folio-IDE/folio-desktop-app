//! Diagrams Studio powered by native Rust renderers (`merman` for Mermaid and `plantuml-core` for `PlantUML`).

use std::path::PathBuf;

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
    ObjectFit, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Window, div, img, px, relative,
};

use crate::shell::FolioShell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiagramKind {
    Mermaid,
    PlantUml,
}

impl DiagramKind {
    pub(crate) const ALL: [Self; 2] = [Self::Mermaid, Self::PlantUml];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Mermaid => "Mermaid",
            Self::PlantUml => "PlantUML",
        }
    }

    pub(crate) const fn sample_source(self) -> &'static str {
        match self {
            Self::Mermaid => "flowchart LR\n  A[Inicio] --> B[Proceso]\n  B --> C[Resultado]",
            Self::PlantUml => "@startuml\nAlice -> Bob: Solicitud\nBob --> Alice: Respuesta\n@enduml",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiagramsRightTab {
    Preview,
    Saved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiagramOutputFormat {
    Svg,
    Png,
}

impl DiagramOutputFormat {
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

struct DiagramRenderOutput {
    path: PathBuf,
    dims: Option<(f32, f32)>,
    bytes: Vec<u8>,
}

impl FolioShell {
    /// Opens the native Diagrams Studio view.
    pub(crate) fn open_diagrams_studio(&mut self, cx: &mut Context<Self>) {
        self.diagrams_studio_open = true;
        self.project_settings_open = false;
        self.assets_catalog_open = false;
        self.doc_viewer_open = false;
        self.pdf_studio.open = false;
        self.settings_open = false;
        self.app_menu_open = false;
        self.active_diff = None;
        self.selected_commit = None;
        cx.notify();
    }

    /// Renders the active diagram source natively in Rust (`merman` or `plantuml-core`) and caches the preview.
    pub(crate) fn render_diagram(&mut self, cx: &mut Context<Self>) {
        let source = self.diagrams_source_input.read(cx).value().to_string();
        if source.trim().is_empty() {
            return;
        }
        let kind = self.diagrams_engine;
        let fmt = self.diagrams_output_format;
        let ext = fmt.slug().to_owned();

        self.diagrams_right_tab = DiagramsRightTab::Preview;
        self.diagrams_rendering = true;
        self.diagrams_error = None;
        self.diagrams_status_note = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result: Result<DiagramRenderOutput, String> = cx
                .background_executor()
                .spawn(async move {
                    let bytes = match (kind, fmt) {
                        (DiagramKind::Mermaid, DiagramOutputFormat::Svg) => {
                            let out = merman::Renderer::new()
                                .render_svg(&source)
                                .map_err(|e| format!("Mermaid render error: {e}"))?;
                            out.svg().as_bytes().to_vec()
                        }
                        (DiagramKind::Mermaid, DiagramOutputFormat::Png) => {
                            let out = merman::Renderer::new()
                                .render_svg(&source)
                                .map_err(|e| format!("Mermaid PNG render error: {e}"))?;
                            svg_to_png(out.svg())?
                        }
                        (DiagramKind::PlantUml, DiagramOutputFormat::Svg) => {
                            let svg = plantuml_core::render(&source)
                                .map_err(|e| format!("PlantUML render error: {e}"))?;
                            svg.into_bytes()
                        }
                        (DiagramKind::PlantUml, DiagramOutputFormat::Png) => {
                            let svg = plantuml_core::render(&source)
                                .map_err(|e| format!("PlantUML render error: {e}"))?;
                            svg_to_png(&svg)?
                        }
                    };
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_millis());
                    let temp_path = std::env::temp_dir()
                        .join(format!("folio-diagram-{}-{stamp}.{ext}", std::process::id()));
                    std::fs::write(&temp_path, &bytes)
                        .map_err(|e| format!("Failed writing preview file: {e}"))?;
                    let dims = detect_diagram_dimensions(&temp_path, &bytes, &ext);
                    Ok(DiagramRenderOutput {
                        path: temp_path,
                        dims,
                        bytes,
                    })
                })
                .await;

            let _ = this.update(cx, |shell, cx| {
                shell.diagrams_rendering = false;
                match result {
                    Ok(DiagramRenderOutput { path, dims, bytes }) => {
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

    pub(crate) fn save_diagram_to_assets(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn create_diagrams_dir(&mut self, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let dir = ws.root().join("assets").join("diagrams");
        match std::fs::create_dir_all(&dir) {
            Ok(()) => {
                self.diagrams_error = None;
                self.sync_explorer_tree(cx);
                cx.notify();
            }
            Err(err) => {
                self.diagrams_error = Some(format!("Failed creating assets/diagrams/: {err}"));
                cx.notify();
            }
        }
    }

    pub(crate) fn load_diagram_from_assets(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let is_raw_drawio = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("drawio"));
        if is_raw_drawio {
            self.open_drawio_action(Some(path), cx);
            return;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            self.diagrams_error = Some(format!("Failed reading {}", path.display()));
            cx.notify();
            return;
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("svg")
            .to_ascii_lowercase();
        let dims = detect_diagram_dimensions(&path, &bytes, &ext);
        self.diagrams_saved_preview_path = Some(path);
        self.diagrams_saved_preview_dims = dims;
        self.diagrams_saved_zoom_pct = compute_fit_zoom_pct(dims, 720.0, 560.0);
        self.diagrams_right_tab = DiagramsRightTab::Saved;
        self.diagrams_error = None;
        cx.notify();
    }

    pub(crate) fn open_drawio_action(
        &mut self,
        target_file: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if let Some(bin) = find_drawio_executable() {
            let mut cmd = std::process::Command::new(bin);
            if let Some(file) = target_file {
                cmd.arg(file);
            } else if let Some(ws) = self.workspace.as_ref() {
                let dir = ws.root().join("assets").join("diagrams");
                if dir.is_dir() {
                    cmd.current_dir(dir);
                }
            }
            if let Err(err) = cmd.spawn() {
                self.diagrams_error = Some(format!("Failed launching draw.io: {err}"));
                cx.notify();
            }
        } else if let Err(err) = open_external_url("https://app.diagrams.net") {
            self.diagrams_error = Some(format!("Failed opening draw.io: {err}"));
            cx.notify();
        }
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
        let copy_code_lbl = self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_COPY_CODE));
        let source_code = self.diagrams_source_input.read(cx).value().to_string();

        let engine_idx = DiagramKind::ALL
            .iter()
            .position(|&k| k == self.diagrams_engine)
            .unwrap_or(0);
        let mut engine_tabs = TabBar::new("diagrams-engine-tabs")
            .pill()
            .xsmall()
            .selected_index(engine_idx)
            .on_click(cx.listener(|this, idx: &usize, win, cx| {
                if let Some(&kind) = DiagramKind::ALL.get(*idx) {
                    this.diagrams_engine = kind;
                    this.diagrams_source_input.update(cx, |input, cx| {
                        input.set_value(kind.sample_source(), win, cx);
                    });
                    this.diagrams_error = None;
                    cx.notify();
                }
            }));
        for kind in DiagramKind::ALL {
            engine_tabs = engine_tabs.child(Tab::new().label(kind.label()));
        }

        let fmt_idx = usize::from(self.diagrams_output_format == DiagramOutputFormat::Png);
        let fmt_tabs = TabBar::new("diagrams-format-tabs")
            .pill()
            .xsmall()
            .selected_index(fmt_idx)
            .on_click(cx.listener(|this, idx: &usize, _, cx| {
                this.diagrams_output_format = if *idx == 1 {
                    DiagramOutputFormat::Png
                } else {
                    DiagramOutputFormat::Svg
                };
                cx.notify();
            }))
            .child(Tab::new().label(DiagramOutputFormat::Svg.label()))
            .child(Tab::new().label(DiagramOutputFormat::Png.label()));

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
                            .child(Tag::secondary().xsmall().child("Rust Native")),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div().w(px(140.0)).child(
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
                                        this.render_diagram(cx);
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
                                        this.save_diagram_to_assets(cx);
                                    })),
                            )
                            .child(
                                Button::new("diagrams-copy-code-btn")
                                    .outline()
                                    .xsmall()
                                    .disabled(source_code.trim().is_empty())
                                    .icon(LucideIcon::Code)
                                    .label(copy_code_lbl)
                                    .on_click(move |_, _, app| {
                                        app.write_to_clipboard(ClipboardItem::new_string(
                                            source_code.clone(),
                                        ));
                                    }),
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
                            )
                            .child(
                                Button::new("diagrams-open-drawio-btn")
                                    .outline()
                                    .xsmall()
                                    .icon(LucideIcon::ExternalLink)
                                    .label("draw.io")
                                    .tooltip(self.t(&LocalizedMessage::new(
                                        keys::IDE_DIAGRAMS_DRAWIO_TIP,
                                    )))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_drawio_action(None, cx);
                                    })),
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
        let (dir_exists, saved_files) = self
            .workspace
            .as_ref()
            .map_or((false, Vec::new()), |ws| scan_diagrams_dir(ws.root()));
        let saved_count = saved_files.len();

        let (active_zoom_pct, has_zoom_target) = match self.diagrams_right_tab {
            DiagramsRightTab::Preview => (
                self.diagrams_zoom_pct.clamp(25, 300),
                self.diagrams_preview_path.is_some(),
            ),
            DiagramsRightTab::Saved => (
                self.diagrams_saved_zoom_pct.clamp(25, 300),
                self.diagrams_saved_preview_path.is_some(),
            ),
        };

        let body: AnyElement = match self.diagrams_right_tab {
            DiagramsRightTab::Preview => {
                if self.diagrams_rendering {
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
                    Self::render_zoomable_diagram_canvas(
                        "diagrams-preview-scroll",
                        path,
                        self.diagrams_preview_dims,
                        active_zoom_pct,
                        cx,
                    )
                } else {
                    self.render_diagrams_empty_card(dir_exists, cx)
                }
            }
            DiagramsRightTab::Saved => {
                if let Some(ref saved_path) = self.diagrams_saved_preview_path {
                    let saved_name = saved_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("diagram")
                        .to_owned();
                    div()
                        .size_full()
                        .v_flex()
                        .child(
                            div()
                                .w_full()
                                .h(px(34.0))
                                .flex_shrink_0()
                                .px_3()
                                .border_b_1()
                                .border_color(cx.theme().border)
                                .bg(cx.theme().background)
                                .h_flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    Button::new("diagrams-saved-back-btn")
                                        .ghost()
                                        .xsmall()
                                        .icon(LucideIcon::ArrowLeft)
                                        .label(saved_name)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.diagrams_saved_preview_path = None;
                                            this.diagrams_saved_preview_dims = None;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("diagrams-saved-drawio-btn")
                                        .outline()
                                        .xsmall()
                                        .icon(LucideIcon::ExternalLink)
                                        .label("draw.io")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let path = this.diagrams_saved_preview_path.clone();
                                            this.open_drawio_action(path, cx);
                                        })),
                                ),
                        )
                        .child(
                            div().flex_1().min_h_0().w_full().child(
                                Self::render_zoomable_diagram_canvas(
                                    "diagrams-saved-scroll",
                                    saved_path,
                                    self.diagrams_saved_preview_dims,
                                    active_zoom_pct,
                                    cx,
                                ),
                            ),
                        )
                        .into_any_element()
                } else if saved_files.is_empty() {
                    self.render_diagrams_empty_card(dir_exists, cx)
                } else {
                    Self::render_diagrams_gallery_view(saved_files, cx)
                }
            }
        };

        let preview_tab_lbl = self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_TAB_PREVIEW));
        let saved_tab_lbl = format!(
            "{} ({saved_count})",
            self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_TAB_SAVED))
        );
        let right_tab_idx = usize::from(self.diagrams_right_tab == DiagramsRightTab::Saved);
        let right_tabs = TabBar::new("diagrams-right-tabs")
            .pill()
            .xsmall()
            .selected_index(right_tab_idx)
            .on_click(cx.listener(|this, idx: &usize, _, cx| {
                this.diagrams_right_tab = if *idx == 1 {
                    DiagramsRightTab::Saved
                } else {
                    DiagramsRightTab::Preview
                };
                cx.notify();
            }))
            .child(Tab::new().label(preview_tab_lbl))
            .child(Tab::new().label(saved_tab_lbl));

        div()
            .size_full()
            .bg(cx.theme().muted)
            .v_flex()
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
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
                            .h_flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(right_tabs)
                            .children(self.diagrams_status_note.as_ref().map(|note| {
                                div()
                                    .h_flex()
                                    .items_center()
                                    .gap_1()
                                    .min_w_0()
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
                            .flex_shrink_0()
                            .child(
                                Button::new("diagrams-zoom-out")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_zoom_target || active_zoom_pct <= 25)
                                    .icon(LucideIcon::Minus)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match this.diagrams_right_tab {
                                            DiagramsRightTab::Preview => {
                                                this.diagrams_zoom_pct =
                                                    this.diagrams_zoom_pct.saturating_sub(15).max(25);
                                            }
                                            DiagramsRightTab::Saved => {
                                                this.diagrams_saved_zoom_pct = this
                                                    .diagrams_saved_zoom_pct
                                                    .saturating_sub(15)
                                                    .max(25);
                                            }
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-reset")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_zoom_target)
                                    .label(format!("{active_zoom_pct}%"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match this.diagrams_right_tab {
                                            DiagramsRightTab::Preview => {
                                                this.diagrams_zoom_pct = 100;
                                            }
                                            DiagramsRightTab::Saved => {
                                                this.diagrams_saved_zoom_pct = 100;
                                            }
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-in")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_zoom_target || active_zoom_pct >= 300)
                                    .icon(LucideIcon::Plus)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match this.diagrams_right_tab {
                                            DiagramsRightTab::Preview => {
                                                this.diagrams_zoom_pct =
                                                    (this.diagrams_zoom_pct + 15).min(300);
                                            }
                                            DiagramsRightTab::Saved => {
                                                this.diagrams_saved_zoom_pct =
                                                    (this.diagrams_saved_zoom_pct + 15).min(300);
                                            }
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("diagrams-zoom-fit")
                                    .ghost()
                                    .xsmall()
                                    .disabled(!has_zoom_target)
                                    .icon(LucideIcon::Maximize2)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match this.diagrams_right_tab {
                                            DiagramsRightTab::Preview => {
                                                this.diagrams_zoom_pct = compute_fit_zoom_pct(
                                                    this.diagrams_preview_dims,
                                                    720.0,
                                                    560.0,
                                                );
                                            }
                                            DiagramsRightTab::Saved => {
                                                this.diagrams_saved_zoom_pct = compute_fit_zoom_pct(
                                                    this.diagrams_saved_preview_dims,
                                                    720.0,
                                                    560.0,
                                                );
                                            }
                                        }
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(div().flex_1().min_h_0().w_full().child(body))
    }

    fn render_zoomable_diagram_canvas(
        scroll_id: &'static str,
        path: &std::path::Path,
        dims: Option<(f32, f32)>,
        zoom_pct: u16,
        cx: &gpui_kit::gpui::App,
    ) -> AnyElement {
        let (disp_w, disp_h) = scaled_diagram_box(dims, zoom_pct);
        div()
            .id(scroll_id)
            .size_full()
            .overflow_scrollbar()
            .child(
                div()
                    .w_full()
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
                                img(path.to_path_buf())
                                    .w(px(disp_w))
                                    .h(px(disp_h))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    ),
            )
            .into_any_element()
    }

    #[expect(clippy::too_many_lines)]
    fn render_diagrams_gallery_view(files: Vec<PathBuf>, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("diagrams-gallery-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p_5()
            .v_flex()
            .gap_4()
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(LucideIcon::Folder)
                                    .small()
                                    .text_color(cx.theme().primary),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().foreground)
                                    .child("assets/diagrams/"),
                            )
                            .child(Tag::secondary().xsmall().child(files.len().to_string())),
                    )
                    .child(
                        Button::new("diagrams-gallery-drawio-btn")
                            .outline()
                            .xsmall()
                            .icon(LucideIcon::ExternalLink)
                            .label("draw.io")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_drawio_action(None, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .children(files.into_iter().enumerate().map(|(idx, file_path)| {
                        let file_name = file_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("diagram")
                            .to_owned();
                        let ext_label = file_path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("")
                            .to_ascii_uppercase();
                        let thumb: AnyElement = if ext_label == "DRAWIO" {
                            div()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(LucideIcon::GitFork)
                                        .small()
                                        .text_color(cx.theme().muted_foreground),
                                )
                                .into_any_element()
                        } else {
                            img(file_path.clone())
                                .w(px(156.0))
                                .h(px(96.0))
                                .object_fit(ObjectFit::Contain)
                                .into_any_element()
                        };
                        div()
                            .id(("diagrams-gallery-card", idx))
                            .w(px(176.0))
                            .p_2()
                            .rounded(cx.theme().radius_lg)
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().background)
                            .hover(|s| s.border_color(cx.theme().primary))
                            .cursor_pointer()
                            .v_flex()
                            .gap_2()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.load_diagram_from_assets(file_path.clone(), cx);
                            }))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(104.0))
                                    .p_1()
                                    .rounded(cx.theme().radius)
                                    .bg(gpui_kit::gpui::rgb(0x00FF_FFFF))
                                    .overflow_hidden()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(thumb),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(file_name),
                                    )
                                    .child(Tag::secondary().xsmall().child(ext_label)),
                            )
                    })),
            )
            .into_any_element()
    }

    #[expect(clippy::too_many_lines)]
    fn render_diagrams_empty_card(&self, dir_exists: bool, cx: &mut Context<Self>) -> AnyElement {
        let ws_dir_missing = self.workspace.is_some() && !dir_exists;
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .child(
                div()
                    .w_full()
                    .max_w(px(460.0))
                    .p_6()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .shadow_sm()
                    .v_flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .w(px(40.0))
                            .h(px(40.0))
                            .rounded_full()
                            .bg(cx.theme().primary.opacity(0.12))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(LucideIcon::GitFork)
                                    .small()
                                    .text_color(cx.theme().primary),
                            ),
                    )
                    .child(
                        div()
                            .v_flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().foreground)
                                    .text_center()
                                    .child(self.t(&LocalizedMessage::new(keys::IDE_NAV_DIAGRAMS))),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .text_center()
                                    .child(self.t(&LocalizedMessage::new(
                                        keys::IDE_DIAGRAMS_EMPTY_PREVIEW,
                                    ))),
                            ),
                    )
                    .children(ws_dir_missing.then(|| {
                        Button::new("diagrams-empty-create-dir-btn")
                            .outline()
                            .small()
                            .icon(LucideIcon::FolderPlus)
                            .label(self.t(&LocalizedMessage::new(keys::IDE_DIAGRAMS_CREATE_DIR)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.create_diagrams_dir(cx);
                            }))
                    }))
                    .child(
                        div()
                            .w_full()
                            .p_3()
                            .rounded(cx.theme().radius)
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().muted.opacity(0.55))
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(cx.theme().foreground)
                                            .child("draw.io"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(self.t(&LocalizedMessage::new(
                                                keys::IDE_DIAGRAMS_DRAWIO_TIP,
                                            ))),
                                    ),
                            )
                            .child(
                                Button::new("diagrams-empty-drawio-btn")
                                    .outline()
                                    .xsmall()
                                    .icon(LucideIcon::ExternalLink)
                                    .label("draw.io")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_drawio_action(None, cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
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

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn svg_to_png(svg: &str) -> Result<Vec<u8>, String> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_str(svg, &opt)
        .map_err(|e| format!("SVG parse error: {e}"))?;
    let size = tree.size();
    let scale = 2.0_f32;
    let width = (size.width() * scale).ceil().max(1.0) as u32;
    let height = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| "Failed allocating PNG pixmap".to_owned())?;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap
        .encode_png()
        .map_err(|e| format!("PNG encode error: {e}"))
}

fn scan_diagrams_dir(ws_root: &std::path::Path) -> (bool, Vec<PathBuf>) {
    let dir = ws_root.join("assets").join("diagrams");
    if !dir.is_dir() {
        return (false, Vec::new());
    }
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return (true, Vec::new());
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "svg" | "png" | "drawio" | "jpg" | "jpeg" | "webp"
                        )
                    })
        })
        .collect();
    files.sort();
    (true, files)
}

fn find_drawio_executable() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "windows")]
    {
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("draw.io").join("draw.io.exe"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local)
                    .join("Programs")
                    .join("draw.io")
                    .join("draw.io.exe"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from(
            "/Applications/draw.io.app/Contents/MacOS/draw.io",
        ));
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join("Applications/draw.io.app/Contents/MacOS/draw.io"));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        candidates.push(PathBuf::from("/usr/bin/drawio"));
        candidates.push(PathBuf::from("/opt/draw.io/drawio"));
        candidates.push(PathBuf::from("/snap/bin/drawio"));
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".local/bin/drawio"));
        }
    }

    if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
        return Some(found);
    }

    let path_var = std::env::var_os("PATH")?;
    let names: &[&str] = if cfg!(target_os = "windows") {
        &["draw.io.exe", "drawio.exe"]
    } else {
        &["drawio", "draw.io"]
    };
    for dir in std::env::split_paths(&path_var) {
        for name in names {
            let p = dir.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn open_external_url(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_mermaid_svg_and_png_natively() -> Result<(), String> {
        let src = DiagramKind::Mermaid.sample_source();
        let svg = merman::Renderer::new()
            .render_svg(src)
            .map_err(|e| e.to_string())?;
        assert!(svg.svg().contains("<svg"));

        let png = svg_to_png(svg.svg())?;
        assert!(png.starts_with(b"\x89PNG"));
        Ok(())
    }

    #[test]
    fn renders_plantuml_svg_and_png_natively() -> Result<(), String> {
        let src = DiagramKind::PlantUml.sample_source();
        let svg = plantuml_core::render(src).map_err(|e| e.to_string())?;
        assert!(svg.contains("<svg"));

        let png = svg_to_png(&svg)?;
        assert!(png.starts_with(b"\x89PNG"));
        Ok(())
    }

    #[test]
    fn renders_mermaid_class_diagram_natively() -> Result<(), String> {
        let src = "classDiagram\n  direction TB\n  namespace GestionClientesYPedidos {\n    class Cliente {\n      -UUID id\n      -String nombreCompleto\n    }\n  }";
        let svg = merman::Renderer::new()
            .render_svg(src)
            .map_err(|e| e.to_string())?;
        let text = svg.svg();
        eprintln!("SVG_LEN={} HEAD={}", text.len(), &text[..text.len().min(300)]);
        assert!(text.contains("<svg"));
        Ok(())
    }
}
