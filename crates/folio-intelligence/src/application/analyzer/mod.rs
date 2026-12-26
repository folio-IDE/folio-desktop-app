//! Unified diagnostics pipeline and cross-document Docs-as-Code rules for Folio.

mod pipeline;
pub mod rules;
mod store;
pub mod typst_blocks;

pub use folio_kernel;
pub use pipeline::FolioAnalyzer;
pub use rules::{
    BrokenLinkRule, CODE_BROKEN_LINK, CODE_FORMAT_MISMATCH, CODE_MISSING_ASSET,
    CODE_NON_PORTABLE_PATH, CODE_UNCLOSED_BLOCK, FormatMismatchRule, MissingAssetRule,
    PortablePathRule, UnclosedBlockRule,
};
pub use store::DiagnosticStore;
pub use typst_blocks::{CODE_TYPST_BLOCK_ERROR, TypstBlockRule};

/// Creates a [`FolioAnalyzer`] preconfigured with the standard built-in rules.
#[must_use]
pub fn default_analyzer() -> FolioAnalyzer {
    FolioAnalyzer::new()
        .with_rule(BrokenLinkRule)
        .with_rule(MissingAssetRule)
        .with_rule(FormatMismatchRule)
        .with_rule(UnclosedBlockRule)
        .with_rule(PortablePathRule)
        .with_rule(TypstBlockRule)
}
