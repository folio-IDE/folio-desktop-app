//! Workspace structure Policy Gate and deterministic repair-prompt builder.

use crate::application::migration::{FolderScanReport, inspect_workspace_structure};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Outcome of validating a proposed `write_file` / `edit_file` against Folio workspace rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WritePolicyVerdict {
    /// Write is permitted, optionally carrying non-blocking structure warnings for the agent.
    Allow {
        /// Warnings appended to the tool observation so the agent self-corrects.
        warnings: Vec<String>,
    },
    /// Write violates Folio's workspace structure and must be blocked.
    Deny(String),
}

/// Validates a proposed file write against `.folio/config.toml` conventions when present.
#[must_use]
pub fn validate_workspace_write(
    workspace_root: &Path,
    rel_path: &Path,
    new_content: &str,
) -> WritePolicyVerdict {
    let config_path = workspace_root.join(".folio").join("config.toml");
    if !config_path.exists() {
        return WritePolicyVerdict::Allow {
            warnings: Vec::new(),
        };
    }

    let rel_norm = rel_path.to_string_lossy().replace('\\', "/");
    let ext = rel_path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let is_engine_ext = matches!(ext.as_str(), "typ" | "tex" | "qmd");
    if rel_norm.starts_with("markdown/") && is_engine_ext {
        return WritePolicyVerdict::Deny(format!(
            "Policy Gate: cannot place engine file `{rel_norm}` inside `markdown/`. Keep Markdown and engine directories separated per AGENTS.md."
        ));
    }

    let in_engine_dir = rel_norm.starts_with("typst/")
        || rel_norm.starts_with("latex/")
        || rel_norm.starts_with("quarto/");
    if in_engine_dir && ext == "md" {
        return WritePolicyVerdict::Deny(format!(
            "Policy Gate: cannot place Markdown file `{rel_norm}` inside an engine directory. Place `.md` files under `markdown/`."
        ));
    }

    let is_root_file = !rel_norm.contains('/');
    if is_root_file
        && matches!(rel_norm.as_str(), "main.typ" | "main.tex" | "index.qmd")
        && let Ok(cfg) = fs::read_to_string(&config_path)
        && (cfg.contains("typst/") || cfg.contains("latex/") || cfg.contains("quarto/"))
    {
        return WritePolicyVerdict::Deny(format!(
            "Policy Gate: `{rel_norm}` at workspace root conflicts with `.folio/config.toml` entrypoint. Edit the configured engine directory instead."
        ));
    }

    let mut warnings = Vec::new();
    let file_name = rel_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let is_design_file = matches!(
        file_name.as_str(),
        "template.typ" | "styles.typ" | "style.typ" | "preamble.tex" | "styles.css"
    );
    if is_engine_ext && !is_design_file {
        let lower = new_content.to_ascii_lowercase();
        if lower.contains("#set page") || lower.contains("\\documentclass") {
            warnings.push(
                "FOLIO GUARDRAIL WARNING: Global layout directives (`#set page` / `\\documentclass`) belong in Folio's single centralized design file, not in content chapters. Move styling there."
                    .to_owned(),
            );
        }
    }

    WritePolicyVerdict::Allow { warnings }
}

/// Builds a deterministic repair prompt for ACP or CLI agents when workspace structure drifts.
#[must_use]
pub fn build_structure_repair_prompt(workspace_root: &Path) -> String {
    build_structure_repair_prompt_for_locale(workspace_root, PromptLocale::En)
}

/// Locale-aware variant of [`build_structure_repair_prompt`] supporting English and Spanish.
#[must_use]
pub fn build_structure_repair_prompt_for_locale(
    workspace_root: &Path,
    locale: PromptLocale,
) -> String {
    let report = inspect_workspace_structure(workspace_root);
    let mut prompt = match locale {
        PromptLocale::En => String::from(
            "Use the `folio-project-migration` skill (`.agents/skills/folio-project-migration/SKILL.md`) and follow `.folio/config.toml` / `AGENTS.md`.\n\
             Folio detected workspace structure issues. Migrate and repair this project to match Folio's directory architecture:\n\
             1. Keep `.folio/config.toml` as the single source of truth for entrypoints.\n\
             2. Keep global styling in the single centralized design file (never in chapters).\n\
             3. Keep `markdown/` and engine directories (`typst/`, `latex/`, `quarto/`) separated.\n",
        ),
        PromptLocale::Es => String::from(
            "Usa la skill `folio-project-migration` (`.agents/skills/folio-project-migration/SKILL.md`) y sigue `.folio/config.toml` / `AGENTS.md`.\n\
             Folio detectó problemas en la estructura del proyecto. Migra y repara este proyecto para que siga la arquitectura de directorios de Folio:\n\
             1. Mantén `.folio/config.toml` como fuente única de verdad para los archivos de entrada.\n\
             2. Mantén los estilos globales en un único archivo de diseño centralizado (nunca en capítulos).\n\
             3. Mantén separados `markdown/` y los directorios del motor (`typst/`, `latex/`, `quarto/`).\n",
        ),
    };
    if !report.missing_items.is_empty() {
        prompt.push_str(match locale {
            PromptLocale::En => "\nMissing or non-compliant items:\n",
            PromptLocale::Es => "\nElementos faltantes o fuera de estándar:\n",
        });
        for item in &report.missing_items {
            prompt.push_str("- ");
            prompt.push_str(item);
            prompt.push('\n');
        }
    }
    prompt
}

/// Builds a deterministic prompt to convert/adapt an existing folder to a chosen Folio style.
#[must_use]
pub fn build_convert_folder_prompt(
    style_id: &str,
    style_label: &str,
    is_academic_layout: bool,
    language_code: &str,
    locale: PromptLocale,
    scan: &FolderScanReport,
) -> String {
    let parts_hint = if is_academic_layout {
        "`front-matter/`, `chapters/`, `back-matter/`, `annexes/`"
    } else {
        "`content/`"
    };
    let mut prompt = match locale {
        PromptLocale::En => format!(
            "Use the `folio-project-migration` (`.agents/skills/folio-project-migration/SKILL.md`) and `folio-design-system` (`.agents/skills/folio-design-system/SKILL.md`) skills, and follow `.folio/config.toml` / `AGENTS.md`.\n\
             Convert and organize this folder into a Folio project using the `{style_label}` (`{style_id}`) style and document language `{language_code}`:\n\
             1. Create/update `.folio/config.toml`, `.folio/pdf.toml`, `templates/style.typ`, and `main.typ` for `{style_label}`.\n\
             2. Organize the Markdown files into the chosen layout parts ({parts_hint}) without losing content.\n\
             3. Keep images in `assets/images/` and update Markdown image references accordingly.\n"
        ),
        PromptLocale::Es => format!(
            "Usa las skills `folio-project-migration` (`.agents/skills/folio-project-migration/SKILL.md`) y `folio-design-system` (`.agents/skills/folio-design-system/SKILL.md`), y sigue `.folio/config.toml` / `AGENTS.md`.\n\
             Convierte y organiza esta carpeta como un proyecto de Folio con el estilo `{style_label}` (`{style_id}`) e idioma del documento `{language_code}`:\n\
             1. Crea/actualiza `.folio/config.toml`, `.folio/pdf.toml`, `templates/style.typ` y `main.typ` para `{style_label}`.\n\
             2. Organiza los archivos Markdown en las partes de la estructura elegida ({parts_hint}) sin perder contenido.\n\
             3. Coloca las imágenes en `assets/images/` y actualiza las rutas en los archivos Markdown.\n"
        ),
    };

    if !scan.markdown_files.is_empty() {
        prompt.push_str(match locale {
            PromptLocale::En => "\nMarkdown files to organize:\n",
            PromptLocale::Es => "\nArchivos Markdown a organizar:\n",
        });
        for md in &scan.markdown_files {
            prompt.push_str("- ");
            prompt.push_str(&md.display().to_string());
            prompt.push('\n');
        }
    }

    if !scan.unsupported_files.is_empty() {
        prompt.push_str(match locale {
            PromptLocale::En => {
                "\nIMPORTANT — Do NOT convert, rename, move, or modify these Word/LaTeX files (leave them unchanged):\n"
            }
            PromptLocale::Es => {
                "\nIMPORTANTE — NO conviertas, renombres, muevas ni modifiques estos archivos de Word/LaTeX (déjalos sin cambios):\n"
            }
        });
        for doc in &scan.unsupported_files {
            prompt.push_str("- ");
            prompt.push_str(&doc.display().to_string());
            prompt.push('\n');
        }
    }

    prompt
}

/// Target language for generated agent prompts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PromptLocale {
    /// English prompt.
    #[default]
    En,
    /// Spanish prompt.
    Es,
}

/// Builds a targeted prompt asking the active agent to adapt an installed external `SKILL.md`
/// to match `.folio/config.toml` and `AGENTS.md` without losing its technical examples.
#[must_use]
pub fn build_adapt_skill_prompt(workspace_root: &Path, skill_name: &str) -> String {
    build_adapt_skill_prompt_for_locale(workspace_root, skill_name, PromptLocale::En)
}

/// Locale-aware variant of [`build_adapt_skill_prompt`] supporting English and Spanish.
#[must_use]
pub fn build_adapt_skill_prompt_for_locale(
    workspace_root: &Path,
    skill_name: &str,
    locale: PromptLocale,
) -> String {
    let config_hint = fs::read_to_string(workspace_root.join(".folio").join("config.toml"))
        .map(|raw| raw.lines().take(20).collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    let mut prompt = match locale {
        PromptLocale::En => format!(
            "Use the `folio-skill-adapter` skill (`.agents/skills/folio-skill-adapter/SKILL.md`) to audit and adapt `.agents/skills/{skill_name}/SKILL.md` so it strictly complies with `AGENTS.md` and `.folio/config.toml` while preserving its YAML frontmatter and useful syntax examples."
        ),
        PromptLocale::Es => format!(
            "Usa la skill `folio-skill-adapter` (`.agents/skills/folio-skill-adapter/SKILL.md`) para auditar y adaptar `.agents/skills/{skill_name}/SKILL.md` de modo que cumpla estrictamente con `AGENTS.md` y `.folio/config.toml`, conservando su frontmatter YAML y sus ejemplos técnicos útiles."
        ),
    };
    if !config_hint.trim().is_empty() {
        let heading = match locale {
            PromptLocale::En => "\n\nActive `.folio/config.toml`:\n```toml\n",
            PromptLocale::Es => "\n\n`.folio/config.toml` activo:\n```toml\n",
        };
        prompt.push_str(heading);
        prompt.push_str(&config_hint);
        prompt.push_str("\n```");
    }
    prompt
}

/// Summary of file changes between a captured [`WorkspaceGuardSnapshot`] and the current disk state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnapshotDiff {
    /// Newly created relative paths.
    pub created: Vec<PathBuf>,
    /// Existing files whose contents changed.
    pub modified: Vec<PathBuf>,
    /// Files moved or renamed with matching content `(from, to)`.
    pub moved_or_renamed: Vec<(PathBuf, PathBuf)>,
    /// Files removed since the snapshot was captured.
    pub deleted: Vec<PathBuf>,
}

impl SnapshotDiff {
    /// Returns `true` when no file changes were detected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.created.is_empty()
            && self.modified.is_empty()
            && self.moved_or_renamed.is_empty()
            && self.deleted.is_empty()
    }
}

/// Lightweight pre-session snapshot of text/config files in a workspace for 1-click rollback
/// after an external CLI or ACP agent modifies the project.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceGuardSnapshot {
    /// Workspace root captured for this snapshot.
    pub workspace_root: PathBuf,
    /// Relative path -> original bytes for tracked document/config files.
    files: HashMap<PathBuf, Vec<u8>>,
}

impl WorkspaceGuardSnapshot {
    /// Captures all document, style, and manifest files under `workspace_root` (up to 400 files).
    #[must_use]
    pub fn capture(workspace_root: &Path) -> Self {
        let mut files = HashMap::new();
        collect_snapshot_files(workspace_root, workspace_root, &mut files, 400);
        Self {
            workspace_root: workspace_root.to_path_buf(),
            files,
        }
    }

    /// Number of files captured in the snapshot.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// Compares the captured snapshot against the current files on disk.
    #[must_use]
    pub fn diff_current(&self) -> SnapshotDiff {
        let mut current = HashMap::new();
        collect_snapshot_files(&self.workspace_root, &self.workspace_root, &mut current, 400);

        let mut created_raw = Vec::new();
        let mut modified = Vec::new();
        for (rel, bytes) in &current {
            match self.files.get(rel) {
                None => created_raw.push((rel.clone(), bytes)),
                Some(old_bytes) if old_bytes != bytes => modified.push(rel.clone()),
                Some(_) => {}
            }
        }

        let mut deleted_raw: Vec<(PathBuf, &Vec<u8>)> = self
            .files
            .iter()
            .filter(|(rel, _)| !current.contains_key(*rel))
            .map(|(rel, bytes)| (rel.clone(), bytes))
            .collect();

        let mut moved_or_renamed = Vec::new();
        let mut created = Vec::new();
        for (new_rel, new_bytes) in created_raw {
            if let Some(pos) = deleted_raw
                .iter()
                .position(|(_, old_bytes)| *old_bytes == new_bytes)
            {
                let (old_rel, _) = deleted_raw.remove(pos);
                moved_or_renamed.push((old_rel, new_rel));
            } else {
                created.push(new_rel);
            }
        }
        let mut deleted: Vec<PathBuf> = deleted_raw.into_iter().map(|(rel, _)| rel).collect();

        created.sort();
        modified.sort();
        moved_or_renamed.sort();
        deleted.sort();

        SnapshotDiff {
            created,
            modified,
            moved_or_renamed,
            deleted,
        }
    }

    /// Restores all captured files and removes any newly-created tracked files outside the snapshot.
    ///
    /// # Errors
    ///
    /// Returns an `io::Error` if any file cannot be restored or removed.
    pub fn restore(&self) -> std::io::Result<usize> {
        let mut current = HashMap::new();
        collect_snapshot_files(&self.workspace_root, &self.workspace_root, &mut current, 400);

        let mut changed = 0usize;
        for rel in current.keys() {
            if !self.files.contains_key(rel) {
                let _ = fs::remove_file(self.workspace_root.join(rel));
                changed += 1;
            }
        }
        for (rel, bytes) in &self.files {
            let abs = self.workspace_root.join(rel);
            if let Some(parent) = abs.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(abs, bytes)?;
            changed += 1;
        }
        Ok(changed)
    }
}

fn collect_snapshot_files(
    root: &Path,
    dir: &Path,
    out: &mut HashMap<PathBuf, Vec<u8>>,
    limit: usize,
) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "node_modules" | "outputs" | ".agents" | ".claude" | ".gemini"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_snapshot_files(root, &path, out, limit);
        } else {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();
            if matches!(
                ext.as_str(),
                "typ" | "tex" | "qmd" | "md" | "toml" | "bib" | "css" | "yaml" | "yml"
            ) && let Ok(rel) = path.strip_prefix(root)
                && let Ok(bytes) = fs::read(&path)
            {
                out.insert(rel.to_path_buf(), bytes);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_gate_blocks_mixed_directories_and_warns_on_chapter_layout() {
        let temp = std::env::temp_dir().join(format!(
            "folio-guardrails-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let folio_dir = temp.join(".folio");
        assert!(fs::create_dir_all(&folio_dir).is_ok());
        assert!(
            fs::write(
                folio_dir.join("config.toml"),
                "[engines.typst]\nentry = \"typst/main.typ\"\n"
            )
            .is_ok()
        );

        let deny_mix =
            validate_workspace_write(&temp, Path::new("markdown/intro.typ"), "= Hello");
        assert!(matches!(deny_mix, WritePolicyVerdict::Deny(_)));

        let deny_root = validate_workspace_write(&temp, Path::new("main.typ"), "= Hello");
        assert!(matches!(deny_root, WritePolicyVerdict::Deny(_)));

        let warn_chapter = validate_workspace_write(
            &temp,
            Path::new("typst/chapters/ch1.typ"),
            "#set page(margin: 2cm)\n= Chapter 1",
        );
        match warn_chapter {
            WritePolicyVerdict::Allow { warnings } => assert_eq!(warnings.len(), 1),
            WritePolicyVerdict::Deny(msg) => panic!("unexpected deny: {msg}"),
        }

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn workspace_guard_snapshot_restores_modified_and_removes_stray_files() {
        let temp = std::env::temp_dir().join(format!(
            "folio-snapshot-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        assert!(fs::create_dir_all(temp.join("typst")).is_ok());
        assert!(fs::write(temp.join("typst/main.typ"), "= Original").is_ok());

        let snap = WorkspaceGuardSnapshot::capture(&temp);
        assert_eq!(snap.file_count(), 1);

        assert!(fs::write(temp.join("typst/main.typ"), "= Broken").is_ok());
        assert!(fs::write(temp.join("main.typ"), "= Stray").is_ok());

        assert!(snap.restore().is_ok());
        assert_eq!(
            fs::read_to_string(temp.join("typst/main.typ")).ok().as_deref(),
            Some("= Original")
        );
        assert!(!temp.join("main.typ").exists());

        let adapt = build_adapt_skill_prompt(&temp, "typst");
        assert!(adapt.contains("folio-skill-adapter"));
        assert!(adapt.contains(".agents/skills/typst/SKILL.md"));
        let adapt_es = build_adapt_skill_prompt_for_locale(&temp, "typst", PromptLocale::Es);
        let spanish_repair = build_structure_repair_prompt_for_locale(&temp, PromptLocale::Es);
        assert!(spanish_repair.contains("folio-project-migration"));
        assert!(spanish_repair.contains("arquitectura de directorios de Folio"));
        let english_repair = build_structure_repair_prompt_for_locale(&temp, PromptLocale::En);
        assert!(english_repair.contains("folio-project-migration"));
        assert!(english_repair.contains("Folio's directory architecture"));
        assert!(adapt_es.contains("folio-skill-adapter"));
        assert!(adapt_es.contains("frontmatter YAML"));

        let _ = fs::remove_dir_all(&temp);
    }
}
