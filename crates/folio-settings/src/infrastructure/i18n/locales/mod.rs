//! Built-in baseline locale catalogs backed by `rust-i18n` YAML files (`locales/*.yml`).

pub mod keys;

use std::borrow::Cow;

use super::catalog::{LocaleId, MessageCatalog};

/// [`MessageCatalog`] backed by `rust-i18n`'s compile-time YAML translation tables.
#[derive(Debug, Clone)]
pub struct RustI18nCatalog {
    locale: LocaleId,
}

impl RustI18nCatalog {
    /// Creates a catalog view for the given BCP-47 locale code (e.g. `"en"`, `"es"`).
    #[must_use]
    pub fn new(code: &'static str) -> Self {
        Self {
            locale: LocaleId::new(code),
        }
    }

    fn raw_lookup(&self, key: &str) -> Option<Cow<'_, str>> {
        match crate::_rust_i18n_translate(self.locale.as_str(), key) {
            Cow::Borrowed(s) if s != key => Some(Cow::Owned(s.to_owned())),
            _ => None,
        }
    }
}

impl MessageCatalog for RustI18nCatalog {
    fn locale(&self) -> &LocaleId {
        &self.locale
    }

    fn lookup(&self, key: &str, plural_count: Option<i64>) -> Option<Cow<'_, str>> {
        if let Some(count) = plural_count {
            let suffix = if count == 1 { "one" } else { "other" };
            let plural_key = format!("{key}.{suffix}");
            if let Some(found) = self.raw_lookup(&plural_key) {
                return Some(found);
            }
        }
        self.raw_lookup(key)
    }
}

/// Returns the English (`en`) `rust-i18n` catalog.
#[must_use]
pub fn english() -> RustI18nCatalog {
    RustI18nCatalog::new("en")
}

/// Returns the Spanish (`es`) `rust-i18n` catalog.
#[must_use]
pub fn spanish() -> RustI18nCatalog {
    RustI18nCatalog::new("es")
}
