//! Persistent per-project workspace snapshots for the "Continúa donde lo dejaste" card.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// Cached metadata from the last time a project was worked on in Folio.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ProjectSnapshot {
    /// Human-readable project or document title.
    pub title: Option<String>,
    /// Last active document path relative to workspace root.
    pub last_file: Option<String>,
    /// Style preset from `.folio/config.toml`.
    pub preset: Option<String>,
    /// Document language from `.folio/config.toml`.
    pub language: Option<String>,
    /// Last known rendered page count.
    pub page_count: Option<usize>,
    /// Last known diagnostics count (errors + warnings).
    pub diagnostics_count: usize,
    /// Last updated Unix timestamp.
    pub updated_epoch_secs: u64,
}

/// On-disk store mapping workspace root paths to [`ProjectSnapshot`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ProjectSnapshotStore {
    pub projects: BTreeMap<String, ProjectSnapshot>,
}

impl ProjectSnapshotStore {
    fn store_path() -> Option<PathBuf> {
        dirs::data_local_dir().map(|d| d.join("folio").join("project_snapshots.json"))
    }

    pub fn load_default() -> Self {
        let Some(path) = Self::store_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_default(&self) {
        let Some(path) = Self::store_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn get(&self, ws_root: &Path) -> Option<&ProjectSnapshot> {
        self.projects.get(&ws_root.to_string_lossy().into_owned())
    }

    pub fn upsert(&mut self, ws_root: &Path, snapshot: ProjectSnapshot) {
        self.projects
            .insert(ws_root.to_string_lossy().into_owned(), snapshot);
        self.save_default();
    }
}

/// Reads fallback project metadata directly from `.folio/config.toml` and `dist/*.pdf`.
pub(crate) fn inspect_project_snapshot_from_disk(ws_root: &Path) -> ProjectSnapshot {
    let mut snap = ProjectSnapshot::default();

    if let Ok(raw) = fs::read_to_string(ws_root.join(".folio/config.toml"))
        && let Ok(val) = raw.parse::<toml::Value>()
    {
        snap.preset = val
            .get("preset")
            .and_then(toml::Value::as_str)
            .map(str::to_owned);
        snap.language = val
            .get("language")
            .and_then(toml::Value::as_str)
            .map(str::to_owned);
        snap.title = val
            .get("title")
            .and_then(toml::Value::as_str)
            .map(str::to_owned);
    }

    if snap.title.is_none()
        && let Ok(readme) = fs::read_to_string(ws_root.join("README.md"))
    {
        snap.title = readme
            .lines()
            .find_map(|line| line.strip_prefix("# ").map(|t| t.trim().to_owned()))
            .filter(|t| !t.is_empty());
    }

    if let Some(pdf) = find_first_dist_pdf(ws_root) {
        snap.page_count = read_pdf_page_count(&pdf);
    }

    snap
}

fn find_first_dist_pdf(ws_root: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(ws_root.join("dist")).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
        {
            return Some(p);
        }
    }
    None
}

fn read_pdf_page_count(pdf_path: &Path) -> Option<usize> {
    let out = Command::new("pdfinfo").arg(pdf_path).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout.lines().find_map(|line| {
        line.strip_prefix("Pages:")
            .and_then(|rest| rest.trim().parse::<usize>().ok())
    })
}
