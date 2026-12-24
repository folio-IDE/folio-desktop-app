use gpui_kit::assets::IconName as LucideIcon;

pub(super) fn template_icon(id: &str) -> LucideIcon {
    match id {
        "typst" | "pandoc-typst" => LucideIcon::FileText,
        "latex" => LucideIcon::BookOpen,
        "quarto" | "mdbook" | "zola" | "hugo" => LucideIcon::Globe,
        _ => LucideIcon::Sparkles,
    }
}
