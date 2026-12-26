//! Deterministic parser for US095 document-creation proposals from an initial prompt.

/// Result of analyzing a user's document request before creating a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedDocumentProposal {
    /// Detected language code (`"es"` or `"en"`) when explicitly mentioned in the prompt.
    pub detected_language: Option<&'static str>,
    /// Matching style pack ID from `available_styles` when found.
    pub matched_style_id: Option<String>,
    /// Standard/style name requested by the user that is not present in `available_styles`.
    pub missing_requested_style: Option<String>,
}

const KNOWN_STANDARDS: &[(&str, &str)] = &[
    ("apa 7", "APA 7"),
    ("apa7", "APA 7"),
    ("apa", "APA"),
    ("ieee", "IEEE"),
    ("chicago", "Chicago"),
    ("vancouver", "Vancouver"),
    ("mla", "MLA"),
    ("harvard", "Harvard"),
    ("springer", "Springer"),
    ("lncs", "LNCS"),
    ("acm", "ACM"),
    ("iso 690", "ISO 690"),
];

/// Analyzes `prompt` for an explicit document language or formatting standard/style,
/// matching against `available_styles` (`(id, label)` pairs).
#[must_use]
pub fn parse_document_proposal(
    prompt: &str,
    available_styles: &[(String, String)],
) -> ParsedDocumentProposal {
    let lower = prompt.to_ascii_lowercase();
    let detected_language = detect_language(&lower);

    // 1. Direct match against installed style packs (id or label).
    for (id, label) in available_styles {
        let id_low = id.to_ascii_lowercase();
        let label_low = label.to_ascii_lowercase();
        if id_low != "default"
            && (contains_word(&lower, &id_low) || contains_word(&lower, &label_low))
        {
            return ParsedDocumentProposal {
                detected_language,
                matched_style_id: Some(id.clone()),
                missing_requested_style: None,
            };
        }
    }

    // 2. Check well-known academic/formatting standards.
    for (needle, display_name) in KNOWN_STANDARDS {
        if contains_word(&lower, needle) {
            let normalized_needle = needle.replace(' ', "");
            if let Some((id, _)) = available_styles.iter().find(|(id, label)| {
                let id_norm = id.to_ascii_lowercase().replace([' ', '-', '_'], "");
                let lbl_norm = label.to_ascii_lowercase().replace([' ', '-', '_'], "");
                id_norm.contains(&normalized_needle) || lbl_norm.contains(&normalized_needle)
            }) {
                return ParsedDocumentProposal {
                    detected_language,
                    matched_style_id: Some(id.clone()),
                    missing_requested_style: None,
                };
            }
            return ParsedDocumentProposal {
                detected_language,
                matched_style_id: None,
                missing_requested_style: Some((*display_name).to_owned()),
            };
        }
    }

    ParsedDocumentProposal {
        detected_language,
        matched_style_id: None,
        missing_requested_style: None,
    }
}

fn detect_language(lower: &str) -> Option<&'static str> {
    if contains_phrase(lower, "en inglés")
        || contains_phrase(lower, "en ingles")
        || contains_phrase(lower, "in english")
        || contains_word(lower, "english")
        || contains_word(lower, "inglés")
        || contains_word(lower, "ingles")
    {
        return Some("en");
    }
    if contains_phrase(lower, "en español")
        || contains_phrase(lower, "en espanol")
        || contains_phrase(lower, "in spanish")
        || contains_word(lower, "spanish")
        || contains_word(lower, "español")
        || contains_word(lower, "espanol")
    {
        return Some("es");
    }
    None
}

fn contains_phrase(haystack: &str, phrase: &str) -> bool {
    haystack.contains(phrase)
}

fn contains_word(haystack: &str, word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let mut start = 0usize;
    while let Some(rel_idx) = haystack[start..].find(word) {
        let idx = start + rel_idx;
        let before_ok = idx == 0
            || !haystack[..idx]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        let end = idx + word.len();
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_named_style_and_language_when_available() {
        let styles = vec![
            ("apa7".to_owned(), "APA 7".to_owned()),
            ("ieee".to_owned(), "IEEE".to_owned()),
        ];
        let parsed = parse_document_proposal(
            "Escribe un artículo IEEE en inglés sobre sensores",
            &styles,
        );
        assert_eq!(parsed.detected_language, Some("en"));
        assert_eq!(parsed.matched_style_id.as_deref(), Some("ieee"));
        assert_eq!(parsed.missing_requested_style, None);
    }

    #[test]
    fn flags_missing_standard_when_not_installed() {
        let styles = vec![("default".to_owned(), "Default".to_owned())];
        let parsed = parse_document_proposal(
            "Quiero un paper con formato IEEE en español",
            &styles,
        );
        assert_eq!(parsed.detected_language, Some("es"));
        assert_eq!(parsed.matched_style_id, None);
        assert_eq!(parsed.missing_requested_style.as_deref(), Some("IEEE"));
    }
}
