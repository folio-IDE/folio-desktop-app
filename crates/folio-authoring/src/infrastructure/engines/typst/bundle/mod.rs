//! Multi-file Typst & Markdown bundle composition for paginated PDF preview and export.

mod markdown;
mod paths;

mod types;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use super::super::pdf_rasterizer::{
    PdfOutlineItem, PdfPageTextLayer, TempPdfFile, extract_pdf_outline,
    extract_pdf_page_text_layer, inspect_pdf_page_count, rasterize_pdf_page_png,
};
use folio_kernel::{
    CoreError, Diagnostic, DiagnosticCode, DiagnosticSource, DocumentEngine, DocumentFormat,
    DocumentId, DocumentSnapshot, ExportFormat, Severity, SourceSpan, WorkspaceFileResolver,
};
use folio_settings::i18n::LocalizedMessage;

pub use self::markdown::markdown_to_typst;
use self::markdown::markdown_to_typst_with_resolver;
use self::paths::rebase_typst_paths;


pub use types::{
    BundleInputFile, BundleItem, CalloutStyle, CompiledPdfBundle, HeadingStyle,
    MarginPreset, PageOrientation, PaperSize, PdfBundleConfig,
};

/// Composes an ordered list of Markdown and Typst files into a single Typst document.
#[must_use]
pub fn compose_bundle_typst(files: &[BundleInputFile], config: &PdfBundleConfig) -> String {
    let items: Vec<BundleItem> = files.iter().cloned().map(BundleItem::File).collect();
    compose_bundle_items_with_resolver(&items, config, None)
}

fn compose_bundle_items_with_resolver(
    items: &[BundleItem],
    config: &PdfBundleConfig,
    resolver: Option<&dyn WorkspaceFileResolver>,
) -> String {
    compose_bundle_items_checked(items, config, resolver)
        .unwrap_or_else(|err| format!("// Pandoc conversion error: {err}\n"))
}

fn compose_bundle_items_checked(
    items: &[BundleItem],
    config: &PdfBundleConfig,
    resolver: Option<&dyn WorkspaceFileResolver>,
) -> Result<String, CoreError> {
    let mut out = String::new();
    if !emit_style_template_preamble(&mut out, config) {
        emit_bundle_preamble(&mut out, config);
    }

    let has_explicit_toc = items.iter().any(|item| match item {
        BundleItem::TableOfContents => true,
        BundleItem::File(file) if !file.is_markdown => file.content.lines().any(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("#outline") || trimmed.starts_with("outline(")
        }),
        BundleItem::File(_) => false,
    });
    if config.include_toc && !has_explicit_toc {
        out.push_str("#outline(indent: auto)\n#pagebreak(weak: true)\n\n");
    }

    let converted_chapters = convert_bundle_items_parallel(items, config, resolver)?;

    for (idx, chapter) in converted_chapters.into_iter().enumerate() {
        if idx > 0 && config.page_break_between_files {
            out.push_str("\n#pagebreak(weak: true)\n\n");
        }
        out.push_str(&chapter);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }

    Ok(out)
}

fn pandoc_cache_key(
    pandoc_bin: &std::path::Path,
    doc_dir: Option<&std::path::Path>,
    markdown: &str,
) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    pandoc_bin.hash(&mut hasher);
    doc_dir.hash(&mut hasher);
    markdown.hash(&mut hasher);
    hasher.finish()
}

fn pandoc_chapter_cache() -> &'static std::sync::Mutex<std::collections::HashMap<u64, String>> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<u64, String>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn convert_bundle_items_parallel(
    items: &[BundleItem],
    config: &PdfBundleConfig,
    resolver: Option<&dyn WorkspaceFileResolver>,
) -> Result<Vec<String>, CoreError> {
    let results: Vec<Result<String, CoreError>> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(items.len());
        for item in items {
            handles.push(scope.spawn(move || match item {
                BundleItem::TableOfContents => Ok("#outline(indent: auto)\n".to_owned()),
                BundleItem::File(file) => {
                    let doc_dir = file.relative_path.parent();
                    if file.is_markdown {
                        if let Some(pandoc_bin) = config.pandoc_bin.as_deref() {
                            let key = pandoc_cache_key(pandoc_bin, doc_dir, &file.content);
                            if let Ok(guard) = pandoc_chapter_cache().lock()
                                && let Some(cached) = guard.get(&key)
                            {
                                return Ok(cached.clone());
                            }
                            let converted = pandoc_markdown_to_typst(
                                pandoc_bin,
                                &file.content,
                                doc_dir,
                                resolver,
                            )?;
                            if let Ok(mut guard) = pandoc_chapter_cache().lock() {
                                if guard.len() > 256 {
                                    guard.clear();
                                }
                                guard.insert(key, converted.clone());
                            }
                            Ok(converted)
                        } else {
                            Ok(markdown_to_typst_with_resolver(
                                &file.content,
                                doc_dir,
                                resolver,
                            ))
                        }
                    } else {
                        Ok(rebase_typst_paths(&file.content, doc_dir, resolver))
                    }
                }
            }));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join().unwrap_or_else(|_| {
                    Err(CoreError::EngineFailure {
                        engine: "pandoc".to_owned(),
                        reason: "Pandoc worker thread panicked".to_owned(),
                    })
                })
            })
            .collect()
    });

    results.into_iter().collect()
}

/// Converts a Markdown document (including raw `{=typst}` blocks) to Typst using `pandoc`.
///
/// # Errors
///
/// Returns [`CoreError`] if spawning `pandoc` fails or `pandoc` exits with a non-zero status.
pub fn pandoc_markdown_to_typst(
    pandoc_bin: &std::path::Path,
    markdown: &str,
    doc_dir: Option<&std::path::Path>,
    resolver: Option<&dyn WorkspaceFileResolver>,
) -> Result<String, CoreError> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let mut cmd = Command::new(pandoc_bin);
    cmd.args(["-f", "markdown", "-t", "typst", "--wrap=none"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|err| CoreError::EngineFailure {
        engine: "pandoc".to_owned(),
        reason: format!("Failed to spawn pandoc at '{}': {err}", pandoc_bin.display()),
    })?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(markdown.as_bytes())
            .map_err(|err| CoreError::EngineFailure {
                engine: "pandoc".to_owned(),
                reason: format!("Failed to write Markdown to pandoc stdin: {err}"),
            })?;
    }

    let output = child.wait_with_output().map_err(|err| CoreError::EngineFailure {
        engine: "pandoc".to_owned(),
        reason: format!("Failed while waiting for pandoc: {err}"),
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CoreError::EngineFailure {
            engine: "pandoc".to_owned(),
            reason: format!("exited with {}: {}", output.status, stderr.trim()),
        });
    }

    let typst = String::from_utf8_lossy(&output.stdout);
    Ok(rebase_typst_paths(&typst, doc_dir, resolver))
}

fn emit_style_template_preamble(out: &mut String, config: &PdfBundleConfig) -> bool {
    let style_rel = config.style_template.clone().or_else(|| {
        config
            .workspace_root
            .as_deref()
            .and_then(|root| super::style::discover_style_template(root, None))
    });
    let Some(style_rel) = style_rel else {
        return false;
    };
    let style_src = config
        .workspace_root
        .as_deref()
        .and_then(|root| std::fs::read_to_string(root.join(&style_rel)).ok());
    let Some(style_src) = style_src else {
        return false;
    };
    if style_src.trim().is_empty() {
        return false;
    }

    let style_posix = style_rel
        .to_string_lossy()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_owned();
    if style_src.contains("let project(") {
        let _ = writeln!(
            out,
            "#import \"/{style_posix}\": project\n#show: project.with()\n"
        );
    } else {
        out.push_str(&style_src);
        out.push_str("\n\n");
    }
    true
}

fn emit_bundle_preamble(out: &mut String, config: &PdfBundleConfig) {
    let flipped = config.orientation == PageOrientation::Landscape;
    let numbering = if config.show_page_numbers {
        "\"1 / 1\""
    } else {
        "none"
    };

    let size_pt = f32::from(config.font_size_tenths.clamp(70, 200)) / 10.0;
    let leading_em = f32::from(config.leading_hundredths.clamp(40, 150)) / 100.0;
    let header_arg = if config.show_header {
        ", header: align(right)[#text(size: 8.5pt, fill: luma(130))[Folio Document]]"
    } else {
        ""
    };
    let _ = writeln!(
        out,
        "#set page(paper: \"{}\", flipped: {flipped}, margin: {}, numbering: {numbering}{header_arg})",
        config.paper.typst_name(),
        config.margin.typst_margin(),
    );
    let text_fill = sanitize_hex_color(&config.text_color, "#18181B");
    let accent_fill = sanitize_hex_color(&config.accent_color, "#2563EB");
    if let Some(family) = config.font_family.as_deref().filter(|s| !s.is_empty()) {
        let escaped = family.replace('\\', "\\\\").replace('"', "\\\"");
        let _ = writeln!(
            out,
            "#set text(font: \"{escaped}\", size: {size_pt}pt, fill: rgb(\"{text_fill}\"))"
        );
    } else {
        let _ = writeln!(
            out,
            "#set text(size: {size_pt}pt, fill: rgb(\"{text_fill}\"))"
        );
    }
    let _ = writeln!(
        out,
        "#set par(leading: {leading_em:.2}em, justify: {})",
        config.justify
    );
    match config.heading_style {
        HeadingStyle::Clean => {
            out.push_str("#set heading(numbering: none)\n");
        }
        HeadingStyle::Numbered => {
            out.push_str("#set heading(numbering: \"1.1\")\n");
            let _ = writeln!(
                out,
                "#show heading: it => block(below: 0.7em)[#text(fill: rgb(\"{accent_fill}\"))[#it]]"
            );
        }
        HeadingStyle::Underlined => {
            out.push_str("#set heading(numbering: \"1.1\")\n");
            let _ = writeln!(
                out,
                "#show heading.where(level: 1): it => block(below: 0.8em)[#text(fill: rgb(\"{accent_fill}\"))[#it]#v(-0.4em)#line(length: 100%, stroke: 0.75pt + rgb(\"{accent_fill}\"))]"
            );
        }
        HeadingStyle::Editorial => {
            out.push_str("#set heading(numbering: none)\n");
            let _ = writeln!(
                out,
                "#show heading.where(level: 1): it => block(below: 0.9em)[#text(tracking: 0.06em, fill: rgb(\"{accent_fill}\"))[#upper(it.body)]]"
            );
        }
    }
    out.push('\n');
}

fn sanitize_hex_color<'a>(raw: &'a str, fallback: &'static str) -> &'a str {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or("");
    if (hex.len() == 6 || hex.len() == 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        trimmed
    } else {
        fallback
    }
}

/// Compiled Typst PDF retained on disk for lazy on-demand single-page rasterization.
#[derive(Debug)]
pub struct CompiledPdfDocument {
    pdf_file: Option<Arc<TempPdfFile>>,
    pdf_bytes: Option<Arc<Vec<u8>>>,
    typst_bin: Option<PathBuf>,
    workspace_root: Option<PathBuf>,
    page_count: usize,
    /// Diagnostics emitted during compilation.
    pub diagnostics: Vec<Diagnostic>,
    /// Combined Typst source used for line-level error reporting.
    pub typst_source: String,
}

impl CompiledPdfDocument {
    /// Returns the total number of compiled pages.
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.page_count
    }

    /// Rasterizes a single page (`0`-indexed) at `dpi` as PNG bytes on demand.
    #[must_use]
    pub fn render_page_png(&self, page_index: usize, dpi: u16) -> Option<Vec<u8>> {
        if let Some(ref bytes) = self.pdf_bytes
            && let Some(png) = render_pdf_bytes_page_png(bytes, page_index, dpi)
        {
            return Some(png);
        }
        if let Some(ref typst_bin) = self.typst_bin {
            return render_typst_page_png(
                typst_bin,
                self.workspace_root.as_deref(),
                &self.typst_source,
                page_index,
                dpi,
            )
            .ok();
        }
        let pdf = self.pdf_file.as_ref()?;
        rasterize_pdf_page_png(pdf.path(), page_index, dpi).ok()
    }

    /// Extracts selectable word bounding boxes for a single page (`0`-indexed).
    #[must_use]
    pub fn extract_page_text_layer(&self, page_index: usize) -> Option<PdfPageTextLayer> {
        let pdf = self.pdf_file.as_ref()?;
        extract_pdf_page_text_layer(pdf.path(), page_index).ok()
    }

    /// Extracts the PDF's hierarchical bookmark/outline tree, if present.
    #[must_use]
    pub fn extract_outline(&self) -> Vec<PdfOutlineItem> {
        if let Some(ref bytes) = self.pdf_bytes {
            let outline = extract_pdf_bytes_outline(bytes);
            if !outline.is_empty() {
                return outline;
            }
        }
        let Some(pdf) = self.pdf_file.as_ref() else {
            return Vec::new();
        };
        extract_pdf_outline(pdf.path())
    }
}

/// Compiles a multi-file PDF bundle into a lazy [`CompiledPdfDocument`] for virtualized previews.
///
/// # Errors
///
/// Returns [`CoreError`] if Typst compilation fails.
pub fn compile_bundle_document(
    engine: &dyn DocumentEngine,
    files: &[BundleInputFile],
    config: &PdfBundleConfig,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<CompiledPdfDocument, CoreError> {
    let items: Vec<BundleItem> = files.iter().cloned().map(BundleItem::File).collect();
    compile_bundle_items(engine, &items, config, resolver)
}

/// Compiles any [`DocumentSnapshot`] with any [`DocumentEngine`] into a lazy [`CompiledPdfDocument`].
///
/// # Errors
///
/// Returns [`CoreError`] if temporary PDF staging or page inspection fails.
pub fn compile_snapshot_to_pdf_document(
    engine: &dyn DocumentEngine,
    snapshot: &DocumentSnapshot,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<CompiledPdfDocument, CoreError> {
    let source = snapshot.text().to_owned();
    match engine.export(snapshot, resolver, ExportFormat::Pdf) {
        Ok(pdf_bytes) => {
            let pdf_file = Arc::new(TempPdfFile::from_bytes(&pdf_bytes)?);
            let page_count = inspect_pdf_page_count(pdf_file.path())?;
            Ok(CompiledPdfDocument {
                pdf_file: Some(pdf_file),
                pdf_bytes: None,
                typst_bin: None,
                workspace_root: None,
                page_count,
                diagnostics: Vec::new(),
                typst_source: source,
            })
        }
        Err(export_err) => {
            let diagnostics = vec![Diagnostic::new(
                snapshot.id().clone(),
                SourceSpan::new(0, 0),
                Severity::Error,
                DiagnosticSource::Engine,
                DiagnosticCode::from_static("engine.export_error"),
                LocalizedMessage::new(export_err.to_string()),
            )];
            Ok(CompiledPdfDocument {
                pdf_file: None,
                pdf_bytes: None,
                typst_bin: None,
                workspace_root: None,
                page_count: 0,
                diagnostics,
                typst_source: source,
            })
        }
    }
}

/// Compiles an ordered list of [`BundleItem`]s (files and optional TOC) into a lazy [`CompiledPdfDocument`].
///
/// # Errors
///
/// Returns [`CoreError`] if Typst compilation fails.
pub fn compile_bundle_items(
    engine: &dyn DocumentEngine,
    items: &[BundleItem],
    config: &PdfBundleConfig,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<CompiledPdfDocument, CoreError> {
    let typst_source = compose_bundle_items_checked(items, config, Some(resolver))?;
    let snapshot = DocumentSnapshot::new(
        DocumentId::new("__folio_pdf_bundle__"),
        PathBuf::from("__folio_pdf_bundle__.typ"),
        DocumentFormat::TYPST,
        0,
        typst_source.clone(),
    );
    if let Some(ref typst_bin) = config.typst_bin {
        if let Ok(pdf_bytes) = engine.export(&snapshot, resolver, ExportFormat::Pdf) {
            let arc_bytes = Arc::new(pdf_bytes);
            if let Ok(pdf) = hayro::hayro_syntax::Pdf::new(Arc::clone(&arc_bytes)) {
                let page_count = pdf.pages().len();
                return Ok(CompiledPdfDocument {
                    pdf_file: None,
                    pdf_bytes: Some(arc_bytes),
                    typst_bin: Some(typst_bin.clone()),
                    workspace_root: config.workspace_root.clone(),
                    page_count,
                    diagnostics: Vec::new(),
                    typst_source,
                });
            }
        }
        match engine.compile(&snapshot, resolver) {
            Ok(compiled) => {
                let page_count = compiled.pages().len();
                let diagnostics = compiled.diagnostics().to_vec();
                return Ok(CompiledPdfDocument {
                    pdf_file: None,
                    pdf_bytes: None,
                    typst_bin: Some(typst_bin.clone()),
                    workspace_root: config.workspace_root.clone(),
                    page_count,
                    diagnostics,
                    typst_source,
                });
            }
            Err(compile_err) => {
                let diagnostics = vec![Diagnostic::new(
                    snapshot.id().clone(),
                    SourceSpan::new(0, 0),
                    Severity::Error,
                    DiagnosticSource::Engine,
                    DiagnosticCode::from_static("engine.compile_error"),
                    LocalizedMessage::new(compile_err.to_string()),
                )];
                return Ok(CompiledPdfDocument {
                    pdf_file: None,
                    pdf_bytes: None,
                    typst_bin: Some(typst_bin.clone()),
                    workspace_root: config.workspace_root.clone(),
                    page_count: 0,
                    diagnostics,
                    typst_source,
                });
            }
        }
    }
    compile_snapshot_to_pdf_document(engine, &snapshot, resolver)
}

fn render_pdf_bytes_page_png(
    pdf_bytes: &Arc<Vec<u8>>,
    page_index: usize,
    dpi: u16,
) -> Option<Vec<u8>> {
    let pdf = hayro::hayro_syntax::Pdf::new(Arc::clone(pdf_bytes)).ok()?;
    let page = pdf.pages().get(page_index)?;
    let scale = f32::from(dpi.clamp(24, 300)) / 72.0;
    let cache = hayro::RenderCache::new();
    let pixmap = hayro::render(
        page,
        &cache,
        &hayro::hayro_interpret::InterpreterSettings::default(),
        &hayro::RenderSettings::default(),
        &hayro::PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: hayro::vello_cpu::color::palette::css::WHITE,
        },
    );
    let w = u32::from(pixmap.width());
    let h = u32::from(pixmap.height());
    if w == 0 || h == 0 {
        return None;
    }
    let mut png_buf = Vec::new();
    let mut encoder = png::Encoder::new(&mut png_buf, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(pixmap.data_as_u8_slice()).ok()?;
    writer.finish().ok()?;
    Some(png_buf)
}

fn decode_pdf_string(raw: &[u8]) -> String {
    if let Some(rest) = raw.strip_prefix(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(raw).into_owned()
    }
}

fn resolve_outline_dest_page(
    item: &hayro::hayro_syntax::object::Dict<'_>,
    page_map: &std::collections::HashMap<hayro::hayro_syntax::object::ObjectIdentifier, usize>,
) -> Option<usize> {
    use hayro::hayro_syntax::object::{Array, Dict, MaybeRef};
    let arr = item.get::<Array<'_>>(b"Dest").or_else(|| {
        let action = item.get::<Dict<'_>>(b"A")?;
        action.get::<Array<'_>>(b"D")
    })?;
    let first_ref = arr.raw_iter().next().and_then(|obj| match obj {
        MaybeRef::Ref(r) => Some(r.into()),
        MaybeRef::NotRef(_) => None,
    })?;
    page_map.get(&first_ref).copied()
}

fn walk_pdf_outline(
    mut current_ref: Option<hayro::hayro_syntax::object::ObjRef>,
    level: usize,
    xref: &hayro::hayro_syntax::xref::XRef,
    page_map: &std::collections::HashMap<hayro::hayro_syntax::object::ObjectIdentifier, usize>,
    visited: &mut std::collections::HashSet<hayro::hayro_syntax::object::ObjectIdentifier>,
    out: &mut Vec<PdfOutlineItem>,
) {
    use hayro::hayro_syntax::object::{Dict, ObjectIdentifier, String as PdfString};
    if level > 6 {
        return;
    }
    while let Some(obj_ref) = current_ref {
        let id: ObjectIdentifier = obj_ref.into();
        if !visited.insert(id) {
            break;
        }
        let Some(dict) = xref.get::<Dict<'_>>(id) else {
            break;
        };
        let title = dict
            .get::<PdfString<'_>>(b"Title")
            .map(|s| decode_pdf_string(s.as_bytes()).trim().to_owned())
            .unwrap_or_default();
        if !title.is_empty()
            && let Some(page_1) = resolve_outline_dest_page(&dict, page_map)
        {
            out.push(PdfOutlineItem {
                title,
                page_1,
                level,
            });
        }
        walk_pdf_outline(
            dict.get_ref(b"First"),
            level + 1,
            xref,
            page_map,
            visited,
            out,
        );
        current_ref = dict.get_ref(b"Next");
    }
}

fn extract_pdf_bytes_outline(pdf_bytes: &Arc<Vec<u8>>) -> Vec<PdfOutlineItem> {
    use hayro::hayro_syntax::object::{Dict, ObjectIdentifier};
    use std::collections::{HashMap, HashSet};

    let Ok(pdf) = hayro::hayro_syntax::Pdf::new(Arc::clone(pdf_bytes)) else {
        return Vec::new();
    };
    let xref = pdf.xref();
    let mut page_map: HashMap<ObjectIdentifier, usize> = HashMap::new();
    for (idx, page) in pdf.pages().iter().enumerate() {
        if let Some(id) = page.raw().obj_id() {
            page_map.insert(id, idx + 1);
        }
    }

    let Some(catalog) = xref.get::<Dict<'_>>(xref.root_id()) else {
        return Vec::new();
    };
    let Some(outlines_root) = catalog.get::<Dict<'_>>(b"Outlines") else {
        return Vec::new();
    };

    let mut items = Vec::new();
    let mut visited = HashSet::new();
    walk_pdf_outline(
        outlines_root.get_ref(b"First"),
        1,
        xref,
        &page_map,
        &mut visited,
        &mut items,
    );
    items
}

fn render_typst_page_png(
    typst_bin: &std::path::Path,
    workspace_root: Option<&std::path::Path>,
    source: &str,
    page_index: usize,
    dpi: u16,
) -> Result<Vec<u8>, CoreError> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let page_num = page_index + 1;
    let out_dir = std::env::temp_dir().join(format!(
        "folio-typst-png-{}-{page_num}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&out_dir);
    let out_png = out_dir.join(format!("page-{page_num}.png"));
    let _ = std::fs::remove_file(&out_png);

    let mut cmd = Command::new(typst_bin);
    cmd.args([
        "compile",
        "--format",
        "png",
        "--ppi",
        &dpi.to_string(),
        "--pages",
        &page_num.to_string(),
    ]);
    if let Some(root) = workspace_root {
        cmd.arg("--root").arg(root);
        let project_fonts = root.join("assets").join("fonts");
        if project_fonts.is_dir() {
            cmd.arg("--font-path").arg(&project_fonts);
        }
    }
    if let Some(home) = dirs::home_dir() {
        let folio_fonts = home.join(".folio").join("fonts");
        if folio_fonts.is_dir() {
            cmd.arg("--font-path").arg(&folio_fonts);
        }
    }
    cmd.arg("-")
        .arg(&out_png)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|err| CoreError::EngineFailure {
        engine: "typst".to_owned(),
        reason: format!("Failed to spawn typst for PNG preview: {err}"),
    })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(source.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|err| CoreError::EngineFailure {
            engine: "typst".to_owned(),
            reason: format!("Failed waiting for typst PNG preview: {err}"),
        })?;
    if !output.status.success() {
        let _ = std::fs::remove_dir_all(&out_dir);
        return Err(CoreError::EngineFailure {
            engine: "typst".to_owned(),
            reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    let bytes = std::fs::read(&out_png).map_err(|err| CoreError::EngineFailure {
        engine: "typst".to_owned(),
        reason: format!("Missing rendered PNG page: {err}"),
    });
    let _ = std::fs::remove_dir_all(&out_dir);
    bytes
}

/// Compiles a multi-file PDF bundle into paginated SVG preview pages.
///
/// # Errors
///
/// Returns [`CoreError`] if Typst fails to compile the composed bundle.
pub fn compile_bundle_preview(
    engine: &dyn DocumentEngine,
    files: &[BundleInputFile],
    config: &PdfBundleConfig,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<CompiledPdfBundle, CoreError> {
    let items: Vec<BundleItem> = files.iter().cloned().map(BundleItem::File).collect();
    let typst_source = compose_bundle_items_checked(&items, config, Some(resolver))?;
    let snapshot = DocumentSnapshot::new(
        DocumentId::new("__folio_pdf_bundle__"),
        PathBuf::from("__folio_pdf_bundle__.typ"),
        DocumentFormat::TYPST,
        0,
        typst_source.clone(),
    );
    let compiled = engine.compile(&snapshot, resolver)?;
    let diagnostics = compiled.diagnostics().to_vec();
    Ok(CompiledPdfBundle {
        compiled,
        diagnostics,
        typst_source,
    })
}

/// Exports a multi-file PDF bundle directly to PDF bytes.
///
/// # Errors
///
/// Returns [`CoreError`] if Typst compilation or PDF generation fails.
pub fn export_bundle_pdf(
    engine: &dyn DocumentEngine,
    files: &[BundleInputFile],
    config: &PdfBundleConfig,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<Vec<u8>, CoreError> {
    let items: Vec<BundleItem> = files.iter().cloned().map(BundleItem::File).collect();
    export_bundle_items_pdf(engine, &items, config, resolver)
}

/// Exports an ordered list of [`BundleItem`]s directly to PDF bytes.
///
/// # Errors
///
/// Returns [`CoreError`] if Typst compilation or PDF generation fails.
pub fn export_bundle_items_pdf(
    engine: &dyn DocumentEngine,
    items: &[BundleItem],
    config: &PdfBundleConfig,
    resolver: &dyn WorkspaceFileResolver,
) -> Result<Vec<u8>, CoreError> {
    let typst_source = compose_bundle_items_checked(items, config, Some(resolver))?;
    let snapshot = DocumentSnapshot::new(
        DocumentId::new("__folio_pdf_bundle__"),
        PathBuf::from("__folio_pdf_bundle__.typ"),
        DocumentFormat::TYPST,
        0,
        typst_source,
    );
    engine.export(&snapshot, resolver, ExportFormat::Pdf)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn converts_markdown_headings_tables_and_typst_blocks() {
        let md = "\
<div align=\"center\">
<img src=\"../assets/logo.png\" width=\"150px\">

# Title
</div>

**Bold** and *italic* with `code` and $100.

| Col A | Col B |
| :--- | :--- |
| 1 | 2 |

```{=typst}
#v(0.5em)
```
";
        let typst = markdown_to_typst(md, Some(Path::new("chapters")));
        assert!(typst.contains("#align(center)["));
        assert!(typst.contains("#image(\"assets/logo.png\", width: 150pt)"));
        assert!(typst.contains("= Title"));
        assert!(typst.contains("#strong[Bold] and #emph[italic] with `code` and \\$100."));
        assert!(typst.contains("#table(columns: 2"));
        let md_img = markdown_to_typst(
            "![Alt](assets/diagram.png \"Diagram Title\"){width=60%}",
            None,
        );
        assert!(md_img.contains("#image(\"assets/diagram.png\", width: 60%)"));
    }

    #[test]
    fn composes_ordered_bundle_with_page_breaks() {
        let files = vec![
            BundleInputFile {
                relative_path: PathBuf::from("01.md"),
                content: "# First".to_owned(),
                is_markdown: true,
            },
            BundleInputFile {
                relative_path: PathBuf::from("02.typ"),
                content: "= Second".to_owned(),
                is_markdown: false,
            },
        ];
        let typst = compose_bundle_typst(&files, &PdfBundleConfig::default());
        assert!(typst.contains("paper: \"a4\""));
        assert!(typst.contains("= First"));
        assert!(typst.contains("#pagebreak(weak: true)"));
        assert!(typst.contains("= Second"));
    }

    #[test]
    fn handles_empty_table_headers_without_star_error() {
        struct EmptyResolver;
        impl WorkspaceFileResolver for EmptyResolver {
            fn exists(&self, _path: &Path) -> bool {
                false
            }
            fn read_bytes(&self, _path: &Path) -> Result<Vec<u8>, CoreError> {
                Err(CoreError::Io(std::io::Error::from(
                    std::io::ErrorKind::NotFound,
                )))
            }
        }

        let items = [BundleItem::File(BundleInputFile {
            relative_path: PathBuf::from("cover.md"),
            content: "| Datos del Proyecto | |\n| :--- | :--- |\n| A | B |\n".to_owned(),
            is_markdown: true,
        })];
        let composed = compose_bundle_items_with_resolver(
            &items,
            &PdfBundleConfig::default(),
            Some(&EmptyResolver),
        );
        assert!(composed.contains("Datos del Proyecto"));
        assert!(!composed.contains("#table(") || composed.contains("columns:"));
    }

    #[test]
    fn resolves_workspace_root_assets_and_handles_missing_or_remote_images() {
        struct MockAssets;
        impl WorkspaceFileResolver for MockAssets {
            fn exists(&self, path: &Path) -> bool {
                path == Path::new("assets/Chapter-2/persona.png")
            }
            fn read_bytes(&self, _path: &Path) -> Result<Vec<u8>, CoreError> {
                Err(CoreError::Io(std::io::Error::from(
                    std::io::ErrorKind::NotFound,
                )))
            }
        }

        let files = [BundleInputFile {
            relative_path: PathBuf::from("typst/9-target-segments.md"),
            content: "\
---
title: Target Segments
---

![Persona](assets/Chapter-2/persona.png){width=65%}
![Badge](https://img.shields.io/badge/test-ok-green)
![Missing](assets/nope.png)
"
            .to_owned(),
            is_markdown: true,
        }];
        let typst = compose_bundle_items_with_resolver(
            &[BundleItem::File(files[0].clone())],
            &PdfBundleConfig::default(),
            Some(&MockAssets),
        );
        assert!(!typst.contains("title: Target Segments"));
        assert!(typst.contains("#image(\"assets/Chapter-2/persona.png\", width: 65%)"));
        assert!(!typst.contains("#image(\"typst/assets/"));
        assert!(!typst.contains("#image(\"https://"));
        assert!(typst.contains("Missing image:"));
    }

    #[test]
    fn converts_inline_html_br_div_and_img_inside_tables_and_lines() {
        struct MockAssets;
        impl WorkspaceFileResolver for MockAssets {
            fn exists(&self, path: &Path) -> bool {
                path == Path::new("assets/Chapter-2/Entrevista_Abigail.png")
            }
            fn read_bytes(&self, _path: &Path) -> Result<Vec<u8>, CoreError> {
                Err(CoreError::Io(std::io::Error::from(
                    std::io::ErrorKind::NotFound,
                )))
            }
        }

        let md = "\
| Segmento | Detalles |
| :--- | :--- |
| Abigail | **Perfil:**<br>Asesora comercial.<br><br>**Necesidades:**<br>Captar clientes. |

<div align=\"center\"><img src=\"../assets/Chapter-2/Entrevista_Abigail.png\" alt=\"Entrevista\" width=\"250\"></div>
";
        let typst =
            markdown_to_typst_with_resolver(md, Some(Path::new("chapters")), Some(&MockAssets));
        assert!(!typst.contains("<br>"));
        assert!(!typst.contains("<div"));
        assert!(typst.contains("#linebreak()"));
        assert!(typst.contains(
            "#align(center)[#image(\"assets/Chapter-2/Entrevista_Abigail.png\", width: 250pt)"
        ));
    }

    #[test]
    fn places_toc_at_explicit_bundle_position_and_handles_toc_marker() {
        let items = vec![
            BundleItem::File(BundleInputFile {
                relative_path: PathBuf::from("01-cover.md"),
                content: "# Cover".to_owned(),
                is_markdown: true,
            }),
            BundleItem::TableOfContents,
            BundleItem::File(BundleInputFile {
                relative_path: PathBuf::from("02-intro.md"),
                content: "[[TOC]]\n\n# Intro".to_owned(),
                is_markdown: true,
            }),
        ];
        let cfg = PdfBundleConfig {
            include_toc: true,
            ..PdfBundleConfig::default()
        };
        let typst = compose_bundle_items_with_resolver(&items, &cfg, None);
        let cover_pos = typst.find("= Cover").unwrap_or(usize::MAX);
        let outline_pos = typst.find("#outline(indent: auto)").unwrap_or(0);
        let intro_pos = typst.find("= Intro").unwrap_or(0);
        assert!(cover_pos < outline_pos);
        assert!(outline_pos < intro_pos);
    }

    #[test]
    fn rebases_relative_typst_imports_includes_and_images_for_subdirectories() {
        let items = vec![BundleItem::File(BundleInputFile {
            relative_path: PathBuf::from("typst/main.typ"),
            content: concat!(
                "#import \"templates/style.typ\": project\n",
                "#import \"@preview/cetz:0.2.0\": canvas\n",
                "#include \"chapters/01-intro.typ\"\n",
                "#image(\"../assets/logo.png\", width: 50%)\n",
            )
            .to_owned(),
            is_markdown: false,
        })];
        let typst = compose_bundle_items_with_resolver(&items, &PdfBundleConfig::default(), None);
        assert!(typst.contains("#import \"typst/templates/style.typ\": project"));
        assert!(typst.contains("#import \"@preview/cetz:0.2.0\": canvas"));
        assert!(typst.contains("#include \"typst/chapters/01-intro.typ\""));
        assert!(typst.contains("#image(\"assets/logo.png\", width: 50%)"));
    }

    #[test]
    fn avoids_duplicating_outline_when_entry_typ_already_contains_it() {
        let items = vec![BundleItem::File(BundleInputFile {
            relative_path: PathBuf::from("typst/main.typ"),
            content: concat!(
                "#import \"templates/style.typ\": project\n",
                "#outline(indent: auto)\n",
                "#include \"chapters/01-intro.typ\"\n",
            )
            .to_owned(),
            is_markdown: false,
        })];
        let cfg = PdfBundleConfig {
            include_toc: true,
            ..PdfBundleConfig::default()
        };
        let typst = compose_bundle_items_with_resolver(&items, &cfg, None);
        assert_eq!(typst.matches("#outline(indent: auto)").count(), 1);
    }
}
