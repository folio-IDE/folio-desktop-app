//! Independent per-block validator for ```` ```{=typst} ```` blocks inside Markdown documents.

use std::path::PathBuf;

use folio_kernel::{
    Diagnostic, DiagnosticCode, DiagnosticRule, DiagnosticSource, DocumentFormat, DocumentSnapshot,
    Severity, SourceSpan, WorkspaceFileResolver,
};
use folio_settings::i18n::LocalizedMessage;
use folio_settings::i18n::locales::keys;

const TYPST_BLOCK_ERROR_ID: &str = "folio.typst_block_error";

/// Diagnostic code emitted for syntax or package errors inside ```` ```{=typst} ```` blocks.
pub const CODE_TYPST_BLOCK_ERROR: DiagnosticCode =
    DiagnosticCode::from_static(TYPST_BLOCK_ERROR_ID);

/// Validates every ```` ```{=typst} ```` block in a Markdown file independently so errors in
/// earlier blocks never mask errors in subsequent blocks, and maps spans to exact Markdown offsets.
#[derive(Debug, Default)]
pub struct TypstBlockRule;

impl DiagnosticRule for TypstBlockRule {
    fn id(&self) -> &'static str {
        TYPST_BLOCK_ERROR_ID
    }

    fn applies_to(&self, format: &DocumentFormat) -> bool {
        format == &DocumentFormat::MARKDOWN
    }

    fn check(
        &self,
        document: &DocumentSnapshot,
        _resolver: &dyn WorkspaceFileResolver,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let text = document.text();
        let doc_id = document.id().clone();

        for block in extract_typst_blocks_with_offsets(text) {
            check_missing_preview_packages(&doc_id, &block, &mut diagnostics);
            check_unclosed_delimiters(&doc_id, &block, &mut diagnostics);
            check_common_field_typos(&doc_id, &block, &mut diagnostics);
        }

        diagnostics
    }
}

struct TypstBlockSpan<'a> {
    body: &'a str,
    body_start_byte: usize,
}

fn extract_typst_blocks_with_offsets(text: &str) -> Vec<TypstBlockSpan<'_>> {
    let mut blocks = Vec::new();
    let mut offset = 0usize;
    let mut in_typst = false;
    let mut fence_len = 0usize;
    let mut body_start = 0usize;

    for raw_line in text.split_inclusive('\n') {
        let trimmed = raw_line.trim();
        let line_end = offset + raw_line.len();

        if !in_typst {
            if let Some(len) = parse_typst_fence_open(trimmed) {
                in_typst = true;
                fence_len = len;
                body_start = line_end;
            }
        } else if is_fence_close(trimmed, fence_len) {
            let body_end = offset.min(text.len());
            if body_start <= body_end {
                blocks.push(TypstBlockSpan {
                    body: &text[body_start..body_end],
                    body_start_byte: body_start,
                });
            }
            in_typst = false;
        }

        offset = line_end;
    }

    blocks
}

fn parse_typst_fence_open(trimmed: &str) -> Option<usize> {
    let ticks = trimmed.bytes().take_while(|&b| b == b'`').count();
    if ticks < 3 {
        return None;
    }
    let info = trimmed[ticks..].trim();
    if info == "{=typst}" || info.starts_with("{=typst}") {
        Some(ticks)
    } else {
        None
    }
}

fn is_fence_close(trimmed: &str, min_ticks: usize) -> bool {
    let ticks = trimmed.bytes().take_while(|&b| b == b'`').count();
    ticks >= min_ticks && trimmed[ticks..].trim().is_empty()
}

fn typst_preview_package_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        return Some(PathBuf::from(xdg).join("typst").join("packages").join("preview"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(local).join("typst").join("packages").join("preview"));
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".cache").join("typst").join("packages").join("preview"))
}

fn is_preview_package_cached(name: &str, version: Option<&str>) -> bool {
    let Some(base) = typst_preview_package_dir() else {
        return false;
    };
    let pkg_dir = base.join(name);
    if !pkg_dir.is_dir() {
        return false;
    }
    match version {
        Some(ver) => pkg_dir.join(ver).is_dir(),
        None => std::fs::read_dir(pkg_dir)
            .ok()
            .is_some_and(|mut rd| rd.next().is_some()),
    }
}

fn check_missing_preview_packages(
    doc_id: &folio_kernel::DocumentId,
    block: &TypstBlockSpan<'_>,
    out: &mut Vec<Diagnostic>,
) {
    let mut local_offset = 0usize;
    for raw_line in block.body.split_inclusive('\n') {
        if let Some(pkg_start) = raw_line.find("@preview/") {
            let rest = &raw_line[pkg_start + "@preview/".len()..];
            let spec_end = rest
                .find(|c: char| c == '"' || c == '\'' || c.is_whitespace())
                .unwrap_or(rest.len());
            let spec = &rest[..spec_end];
            let (name, ver) = match spec.split_once(':') {
                Some((n, v)) => (n, Some(v)),
                None => (spec, None),
            };
            if !name.is_empty() && !is_preview_package_cached(name, ver) {
                let start = block.body_start_byte + local_offset + pkg_start;
                let end = start + "@preview/".len() + spec_end;
                let hint_key = if name == "tablex" {
                    keys::TYPST_BLOCK_MISSING_TABLEX_HINT
                } else {
                    keys::TYPST_BLOCK_MISSING_PKG_HINT
                };
                out.push(
                    Diagnostic::new(
                        doc_id.clone(),
                        SourceSpan::new(start, end),
                        Severity::Error,
                        DiagnosticSource::Analyzer,
                        CODE_TYPST_BLOCK_ERROR.clone(),
                        LocalizedMessage::new(keys::TYPST_BLOCK_MISSING_PKG)
                            .with_arg("package", name.to_owned()),
                    )
                    .with_hint(LocalizedMessage::new(hint_key)),
                );
            }
        }
        local_offset += raw_line.len();
    }
}

fn check_unclosed_delimiters(
    doc_id: &folio_kernel::DocumentId,
    block: &TypstBlockSpan<'_>,
    out: &mut Vec<Diagnostic>,
) {
    let bytes = block.body.as_bytes();
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut i = 0usize;
    let mut in_str = false;
    let mut escaped = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'(' | b'[' | b'{' => stack.push((b, i)),
            b')' | b']' | b'}' => {
                let expected = match b {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if stack.last().is_some_and(|(open, _)| *open == expected) {
                    stack.pop();
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some((open, rel_pos)) = stack.last().copied() {
        let closing = match open {
            b'(' => ")",
            b'[' => "]",
            _ => "}",
        };
        let abs = block.body_start_byte + rel_pos;
        out.push(
            Diagnostic::new(
                doc_id.clone(),
                SourceSpan::new(abs, abs + 1),
                Severity::Error,
                DiagnosticSource::Analyzer,
                CODE_TYPST_BLOCK_ERROR.clone(),
                LocalizedMessage::new(keys::TYPST_BLOCK_UNCLOSED_DELIMITER)
                    .with_arg("delimiter", closing),
            )
            .with_hint(LocalizedMessage::new(keys::TYPST_BLOCK_UNCLOSED_HINT)),
        );
    }
}

fn check_common_field_typos(
    doc_id: &folio_kernel::DocumentId,
    block: &TypstBlockSpan<'_>,
    out: &mut Vec<Diagnostic>,
) {
    const FIELD_TYPOS: &[(&str, &str)] = &[
        ("fil", "fill"),
        ("colums", "columns"),
        ("heigth", "height"),
        ("widht", "width"),
        ("strok", "stroke"),
    ];

    let mut local_offset = 0usize;
    for raw_line in block.body.split_inclusive('\n') {
        for (typo, fix) in FIELD_TYPOS {
            let needle = format!("{typo}:");
            let mut search_from = 0usize;
            while let Some(rel) = raw_line[search_from..].find(&needle) {
                let idx = search_from + rel;
                let before_ok = idx == 0
                    || !raw_line[..idx]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_');
                if before_ok {
                    let start = block.body_start_byte + local_offset + idx;
                    let end = start + typo.len();
                    out.push(
                        Diagnostic::new(
                            doc_id.clone(),
                            SourceSpan::new(start, end),
                            Severity::Error,
                            DiagnosticSource::Analyzer,
                            CODE_TYPST_BLOCK_ERROR.clone(),
                            LocalizedMessage::new(keys::TYPST_BLOCK_UNKNOWN_FIELD)
                                .with_arg("field", *typo),
                        )
                        .with_hint(
                            LocalizedMessage::new(keys::TYPST_BLOCK_UNKNOWN_FIELD_HINT)
                                .with_arg("suggestion", *fix),
                        ),
                    );
                }
                search_from = idx + needle.len();
            }
        }
        local_offset += raw_line.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use folio_kernel::{CoreError, DocumentId};

    struct DummyResolver;
    impl WorkspaceFileResolver for DummyResolver {
        fn read_bytes(&self, _path: &std::path::Path) -> Result<Vec<u8>, CoreError> {
            Err(CoreError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "not found",
            )))
        }
        fn exists(&self, _path: &std::path::Path) -> bool {
            false
        }
    }

    #[test]
    fn reports_all_typst_block_errors_in_single_markdown_file() {
        let md = "\
## Dimensiones

```{=typst}
#table(columns: 3, [Aula], [Ancho], [Alto]
```

Texto entre bloques.

```{=typst}
#text(fil: gray)[Medidas en metros]
```

```{=typst}
#import \"@preview/tablex:0.0.9\": tablex
```
";
        let snap = DocumentSnapshot::new(
            DocumentId::new("chapters/04-resultados.md"),
            PathBuf::from("chapters/04-resultados.md"),
            DocumentFormat::MARKDOWN,
            1,
            md,
        );
        let diags = TypstBlockRule.check(&snap, &DummyResolver);
        assert_eq!(diags.len(), 3, "Expected 3 diagnostics, got: {diags:?}");

        let lines: Vec<usize> = diags
            .iter()
            .map(|d| md[..d.span().start()].bytes().filter(|&b| b == b'\n').count() + 1)
            .collect();
        assert_eq!(lines, vec![4, 10, 14]);
    }
}
