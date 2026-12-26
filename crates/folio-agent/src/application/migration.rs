//! Detects whether an opened workspace follows Folio's Docs-as-Code structure.

use std::path::Path;

/// Result of inspecting a workspace against Folio's standard project conventions.
#[expect(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkspaceStructureReport {
    /// `true` when the workspace has `.folio/config.toml` and either Typst or Markdown Folio layout.
    pub is_folio_compliant: bool,
    /// `.folio/config.toml` exists.
    pub has_folio_config: bool,
    /// `.folio/pdf.toml` exists.
    pub has_pdf_manifest: bool,
    /// `templates/style.typ` or `typst/templates/style.typ` exists.
    pub has_style_typ: bool,
    /// `main.typ` or `typst/main.typ` exists.
    pub has_entry_typ: bool,
    /// Human-readable missing structure items when non-compliant.
    pub missing_items: Vec<String>,
}

/// Inspects `workspace_root` to see if it follows Folio's Docs-as-Code layout.
#[must_use]
pub fn inspect_workspace_structure(workspace_root: &Path) -> WorkspaceStructureReport {
    let has_folio_config = workspace_root.join(".folio/config.toml").is_file();
    let has_pdf_manifest = workspace_root.join(".folio/pdf.toml").is_file();
    let has_style_typ = workspace_root.join("templates/style.typ").is_file();
    let has_entry_typ = workspace_root.join("main.typ").is_file();
    let has_pandoc_chapters = workspace_root.join("chapters").is_dir()
        || workspace_root.join("front-matter").is_dir()
        || workspace_root.join("content").is_dir();

    // Legacy Dual (`markdown/` + `typst/`), LaTeX, or Quarto layouts should trigger migration.
    let is_legacy_dual =
        workspace_root.join("markdown").is_dir() && workspace_root.join("typst").is_dir();

    let mut missing_items = Vec::new();
    if !has_folio_config {
        missing_items.push(".folio/config.toml".to_owned());
    }
    if !has_pdf_manifest {
        missing_items.push(".folio/pdf.toml".to_owned());
    }
    if !has_style_typ {
        missing_items.push("templates/style.typ".to_owned());
    }
    if !has_entry_typ && !has_pandoc_chapters {
        missing_items.push("chapters/ or content/".to_owned());
    }
    if is_legacy_dual {
        missing_items.push("migrate legacy Dual (markdown/ + typst/) to Typst + Pandoc".to_owned());
    }

    let is_folio_compliant = has_folio_config
        && has_pdf_manifest
        && has_style_typ
        && (has_entry_typ || has_pandoc_chapters)
        && !is_legacy_dual;

    WorkspaceStructureReport {
        is_folio_compliant,
        has_folio_config,
        has_pdf_manifest,
        has_style_typ,
        has_entry_typ,
        missing_items,
    }
}

/// Classification of an item found when scanning a folder for Folio conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderEntryKind {
    /// Markdown document with word count.
    Markdown {
        /// Approximate word count in the Markdown file.
        words: usize,
    },
    /// Word (`.docx`) or LaTeX (`.tex`) document that Folio leaves untouched.
    UnsupportedDoc {
        /// File extension (`docx` or `tex`).
        ext: String,
    },
    /// Subfolder containing image assets.
    ImageFolder {
        /// Number of image files in the subfolder.
        image_count: usize,
    },
    /// Any other regular file.
    OtherFile,
}

/// Single entry displayed in the "En la carpeta" scan summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderScanEntry {
    /// Path relative to the scanned folder root.
    pub rel_path: std::path::PathBuf,
    /// Display file or folder name.
    pub name: String,
    /// Classification of the entry.
    pub kind: FolderEntryKind,
}

/// Result of scanning an existing folder before converting/adapting it to Folio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderScanReport {
    /// Root folder path that was scanned.
    pub root: std::path::PathBuf,
    /// Folio structural compliance report for the folder.
    pub structure: WorkspaceStructureReport,
    /// Total number of counted files.
    pub total_files: usize,
    /// Top-level and nested entries summarized for the UI.
    pub entries: Vec<FolderScanEntry>,
    /// Markdown files discovered in the folder.
    pub markdown_files: Vec<std::path::PathBuf>,
    /// `.docx` and `.tex` files that must remain untouched.
    pub unsupported_files: Vec<std::path::PathBuf>,
}

fn is_image_ext(ext: &str) -> bool {
    matches!(
        ext,
        "png" | "jpg" | "jpeg" | "webp" | "svg" | "gif" | "bmp" | "tif" | "tiff"
    )
}

fn count_images_in_dir(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut count = 0usize;
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            count += count_images_in_dir(&path);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && is_image_ext(&ext.to_ascii_lowercase())
        {
            count += 1;
        }
    }
    count
}

fn scan_dir_recursive(
    root: &Path,
    dir: &Path,
    report: &mut FolderScanReport,
) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<_> = rd.flatten().collect();
    items.sort_by_key(|e| e.file_name());

    for entry in items {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if matches!(
            name.as_str(),
            ".git" | "target" | "node_modules" | ".agents" | ".folio" | "outputs" | ".claude" | ".gemini"
        ) {
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        if path.is_dir() {
            let image_count = count_images_in_dir(&path);
            if image_count > 0 && dir == root {
                report.total_files += image_count;
                report.entries.push(FolderScanEntry {
                    rel_path: rel.to_path_buf(),
                    name,
                    kind: FolderEntryKind::ImageFolder { image_count },
                });
            } else {
                scan_dir_recursive(root, &path, report);
            }
            continue;
        }

        report.total_files += 1;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();

        if ext == "md" {
            let words = std::fs::read_to_string(&path)
                .map(|raw| raw.split_whitespace().count())
                .unwrap_or(0);
            report.markdown_files.push(rel.to_path_buf());
            report.entries.push(FolderScanEntry {
                rel_path: rel.to_path_buf(),
                name,
                kind: FolderEntryKind::Markdown { words },
            });
        } else if ext == "docx" || ext == "tex" {
            report.unsupported_files.push(rel.to_path_buf());
            report.entries.push(FolderScanEntry {
                rel_path: rel.to_path_buf(),
                name,
                kind: FolderEntryKind::UnsupportedDoc { ext },
            });
        } else {
            report.entries.push(FolderScanEntry {
                rel_path: rel.to_path_buf(),
                name,
                kind: FolderEntryKind::OtherFile,
            });
        }
    }
}

/// Scans `root` for Markdown files, image folders, `.docx`/`.tex` unsupported files,
/// and Folio structural compliance.
#[must_use]
pub fn scan_folder_for_conversion(root: &Path) -> FolderScanReport {
    let mut report = FolderScanReport {
        root: root.to_path_buf(),
        structure: inspect_workspace_structure(root),
        ..FolderScanReport::default()
    };
    if root.is_dir() {
        scan_dir_recursive(root, root, &mut report);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn detects_compliant_and_non_compliant_workspaces() {
        let base = std::env::temp_dir().join(format!("folio-mig-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        assert!(fs::create_dir_all(&base).is_ok());
        assert!(fs::write(base.join("notes.md"), "# Notes").is_ok());

        let non_compliant = inspect_workspace_structure(&base);
        assert!(!non_compliant.is_folio_compliant);
        assert_eq!(non_compliant.missing_items.len(), 4);

        assert!(fs::create_dir_all(base.join(".folio")).is_ok());
        assert!(fs::create_dir_all(base.join("templates")).is_ok());
        assert!(fs::write(base.join(".folio/config.toml"), "").is_ok());
        assert!(fs::write(base.join(".folio/pdf.toml"), "").is_ok());
        assert!(fs::write(base.join("templates/style.typ"), "").is_ok());
        assert!(fs::write(base.join("main.typ"), "").is_ok());

        let compliant = inspect_workspace_structure(&base);
        assert!(compliant.is_folio_compliant);
        assert_eq!(compliant.missing_items, Vec::<String>::new());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn flags_legacy_dual_and_accepts_pandoc_typst_layout() {
        let base = std::env::temp_dir().join(format!("folio-mig-engines-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        assert!(fs::create_dir_all(base.join(".folio")).is_ok());
        assert!(fs::create_dir_all(base.join("templates")).is_ok());
        assert!(fs::create_dir_all(base.join("chapters")).is_ok());
        assert!(fs::write(base.join(".folio/config.toml"), "").is_ok());
        assert!(fs::write(base.join(".folio/pdf.toml"), "").is_ok());
        assert!(fs::write(base.join("templates/style.typ"), "").is_ok());
        assert!(inspect_workspace_structure(&base).is_folio_compliant);

        // Legacy Dual (`markdown/` + `typst/`) should trigger migration banner.
        assert!(fs::create_dir_all(base.join("markdown")).is_ok());
        assert!(fs::create_dir_all(base.join("typst")).is_ok());
        assert!(!inspect_workspace_structure(&base).is_folio_compliant);

        let _ = fs::remove_dir_all(&base);
    }
}
