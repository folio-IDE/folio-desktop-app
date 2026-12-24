//! Editor sub-bar (breadcrumb + format/insert toolbar) and inline slash-command menu.

use std::ops::Range;

use folio_kernel::DocumentId;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{EditorState, RopeExt as _};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit::gpui::{
    AnyElement, App, ClickEvent, Entity, EntityInputHandler as _, FontWeight,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, SharedString,
    Styled as _, anchored, div, point, px,
};
use gpui_kit::prelude::FluentBuilder as _;

struct SlashSnippet {
    command: &'static str,
    title: &'static str,
    subtitle: &'static str,
    icon: LucideIcon,
    markdown_body: &'static str,
    typst_body: &'static str,
}

const SLASH_SNIPPETS: &[SlashSnippet] = &[
    SlashSnippet {
        command: "tabla",
        title: "Tabla simple",
        subtitle: "Markdown estándar",
        icon: LucideIcon::Table,
        markdown_body: "| Columna 1 | Columna 2 | Columna 3 |\n| :--- | :--- | :--- |\n| Dato 1 | Dato 2 | Dato 3 |\n\n: Título de la tabla {#tbl:tabla}\n",
        typst_body: "#figure(\n  table(\n    columns: 3,\n    [Columna 1], [Columna 2], [Columna 3],\n    [Dato 1], [Dato 2], [Dato 3],\n  ),\n  caption: [Título de la tabla],\n) <tbl:tabla>\n",
    },
    SlashSnippet {
        command: "tabla-typst",
        title: "Tabla con celdas combinadas",
        subtitle: "Bloque Typst",
        icon: LucideIcon::Grid2x2,
        markdown_body: "```{=typst}\n#figure(\n  table(\n    columns: 3,\n    table.cell(colspan: 2)[Encabezado combinado], [Columna 3],\n    [Dato A], [Dato B], [Dato C],\n  ),\n  caption: [Tabla avanzada],\n)\n```\n",
        typst_body: "#figure(\n  table(\n    columns: 3,\n    table.cell(colspan: 2)[Encabezado combinado], [Columna 3],\n    [Dato A], [Dato B], [Dato C],\n  ),\n  caption: [Tabla avanzada],\n)\n",
    },
    SlashSnippet {
        command: "figura",
        title: "Figura de assets/",
        subtitle: "Imagen con título y referencia",
        icon: LucideIcon::Image,
        markdown_body: "![Descripción de la figura](assets/figura.png){#fig:figura width=80%}\n",
        typst_body: "#figure(\n  image(\"assets/figura.png\", width: 80%),\n  caption: [Descripción de la figura],\n) <fig:figura>\n",
    },
    SlashSnippet {
        command: "ecuacion",
        title: "Ecuación matemática",
        subtitle: "Bloque LaTeX / Typst",
        icon: LucideIcon::Sigma,
        markdown_body: "$$\ny = \\beta_0 + \\beta_1 x + \\varepsilon\n$$\n",
        typst_body: "$ y = beta_0 + beta_1 x + epsilon $\n",
    },
    SlashSnippet {
        command: "diagrama",
        title: "Diagrama Mermaid",
        subtitle: "Flujo o secuencia",
        icon: LucideIcon::GitFork,
        markdown_body: "```mermaid\nflowchart LR\n  A[Inicio] --> B[Proceso]\n  B --> C[Resultado]\n```\n",
        typst_body: "// Inserta una figura generada en assets/\n#figure(image(\"assets/diagrama.svg\"), caption: [Diagrama])\n",
    },
];

fn is_typst_doc(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("typ"))
}

/// Renders the breadcrumb + quick formatting/insert toolbar above the active editor.
pub(super) fn render_editor_subbar(
    doc_id: &DocumentId,
    editor: &Entity<EditorState>,
    cx: &App,
) -> impl IntoElement {
    let raw_rel = doc_id.as_str().replace('\\', "/");
    let is_typst = is_typst_doc(&raw_rel);
    let breadcrumb = render_editor_breadcrumb(&raw_rel, cx);
    let toolbar = render_editor_format_toolbar(is_typst, editor);

    div()
        .w_full()
        .h(px(34.0))
        .px_3()
        .border_b_1()
        .border_color(cx.theme().border.opacity(0.7))
        .bg(cx.theme().background)
        .h_flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(breadcrumb)
        .child(toolbar)
}

fn render_editor_breadcrumb(raw_rel: &str, cx: &App) -> impl IntoElement {
    let parts: Vec<String> = raw_rel
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let mut breadcrumb = div().h_flex().items_center().gap_1().min_w_0().flex_1();
    let total = parts.len();
    for (ix, seg) in parts.into_iter().enumerate() {
        let is_last = ix + 1 == total;
        if ix > 0 {
            breadcrumb = breadcrumb.child(
                Icon::new(LucideIcon::ChevronRight)
                    .xsmall()
                    .text_color(cx.theme().muted_foreground),
            );
        }
        breadcrumb = breadcrumb.child(
            div()
                .text_xs()
                .when(is_last, |el| el.font_weight(FontWeight::MEDIUM))
                .text_color(if is_last {
                    cx.theme().foreground
                } else {
                    cx.theme().muted_foreground
                })
                .truncate()
                .child(SharedString::from(seg)),
        );
    }
    breadcrumb
}

fn render_editor_format_toolbar(is_typst: bool, editor: &Entity<EditorState>) -> impl IntoElement {
    let h1_snip = if is_typst { "= " } else { "# " };
    let bold_snip = if is_typst { "*texto*" } else { "**texto**" };
    let italic_snip = if is_typst { "_texto_" } else { "*texto*" };
    let table_snip = if is_typst {
        SLASH_SNIPPETS[0].typst_body
    } else {
        SLASH_SNIPPETS[0].markdown_body
    };
    let math_snip = if is_typst {
        SLASH_SNIPPETS[3].typst_body
    } else {
        SLASH_SNIPPETS[3].markdown_body
    };
    let diagram_snip = if is_typst {
        SLASH_SNIPPETS[4].typst_body
    } else {
        SLASH_SNIPPETS[4].markdown_body
    };

    div()
        .h_flex()
        .items_center()
        .gap_0p5()
        .flex_shrink_0()
        .child(quick_insert_btn("ed-fmt-h1", None, Some("H1"), h1_snip, editor))
        .child(quick_insert_btn(
            "ed-fmt-bold",
            Some(LucideIcon::Bold),
            None,
            bold_snip,
            editor,
        ))
        .child(quick_insert_btn(
            "ed-fmt-italic",
            Some(LucideIcon::Italic),
            None,
            italic_snip,
            editor,
        ))
        .child(quick_insert_btn(
            "ed-fmt-table",
            Some(LucideIcon::Table),
            None,
            table_snip,
            editor,
        ))
        .child(quick_insert_btn(
            "ed-fmt-math",
            Some(LucideIcon::Sigma),
            None,
            math_snip,
            editor,
        ))
        .child(quick_insert_btn(
            "ed-fmt-diagram",
            Some(LucideIcon::GitFork),
            None,
            diagram_snip,
            editor,
        ))
}

fn quick_insert_btn(
    id: &'static str,
    icon: Option<LucideIcon>,
    label: Option<&'static str>,
    snippet: &'static str,
    editor: &Entity<EditorState>,
) -> impl IntoElement {
    let ed = editor.clone();
    let mut btn = Button::new(id).ghost().xsmall();
    if let Some(ic) = icon {
        btn = btn.icon(ic);
    }
    if let Some(lbl) = label {
        btn = btn.label(lbl);
    }
    btn.on_click(move |_: &ClickEvent, window, cx| {
        ed.update(cx, |state, cx| {
            state.insert(snippet, window, cx);
        });
    })
}

/// Renders an inline `/` slash-command popover anchored below the editor cursor.
pub(super) fn render_editor_slash_popover(
    doc_id: &DocumentId,
    editor: &Entity<EditorState>,
    cx: &App,
) -> Option<AnyElement> {
    let editor_ref = editor.read(cx);
    let cursor_pos = editor_ref.cursor_position();
    let cursor_off = editor_ref.cursor();
    let text_str = editor_ref.text().to_string();
    let line_start = text_str[..cursor_off.min(text_str.len())]
        .rfind('\n')
        .map_or(0, |p| p + 1);
    let before_cursor = text_str.get(line_start..cursor_off.min(text_str.len()))?;
    let trimmed = before_cursor.trim_start();
    let query = trimmed.strip_prefix('/')?;
    if query.contains(char::is_whitespace) || query.len() > 24 {
        return None;
    }

    let query_lc = query.to_lowercase();
    let matches: Vec<&SlashSnippet> = SLASH_SNIPPETS
        .iter()
        .filter(|item| {
            query_lc.is_empty()
                || item.command.contains(&query_lc)
                || item.title.to_lowercase().contains(&query_lc)
        })
        .collect();
    if matches.is_empty() {
        return None;
    }

    let slash_byte_start = line_start + (before_cursor.len() - trimmed.len());
    let utf16_start = text_str[..slash_byte_start].encode_utf16().count();
    let utf16_end = text_str[..cursor_off.min(text_str.len())]
        .encode_utf16()
        .count();
    let utf16_range: Range<usize> = utf16_start..utf16_end;

    let line_end_off = editor_ref.text().line_end_offset(cursor_pos.line as usize);
    let anchor_off = slash_byte_start.min(line_end_off);
    let anchor_bounds = editor_ref.range_to_bounds(&(anchor_off..anchor_off))?;
    let line_h = editor_ref.line_height().unwrap_or(px(20.0));
    let is_typst = is_typst_doc(doc_id.as_str());

    let card = build_slash_popover_card(matches, utf16_range, is_typst, editor, cx);

    Some(
        anchored()
            .position(point(
                anchor_bounds.origin.x,
                anchor_bounds.origin.y + line_h + px(4.0),
            ))
            .anchor(gpui_kit::Anchor::TopLeft)
            .child(card)
            .into_any_element(),
    )
}

fn build_slash_popover_card(
    matches: Vec<&SlashSnippet>,
    utf16_range: Range<usize>,
    is_typst: bool,
    editor: &Entity<EditorState>,
    cx: &App,
) -> impl IntoElement {
    let mut card = div()
        .id("editor-slash-command-popover")
        .w(px(290.0))
        .p_1p5()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
        .shadow_lg()
        .v_flex()
        .gap_0p5()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

    for (ix, item) in matches.into_iter().enumerate() {
        let ed = editor.clone();
        let range = utf16_range.clone();
        let body = if is_typst {
            item.typst_body
        } else {
            item.markdown_body
        };
        card = card.child(
            ListItem::new(("editor-slash-item", ix))
                .rounded(cx.theme().radius)
                .px_2()
                .py_1p5()
                .on_click(move |_, window, cx| {
                    ed.update(cx, |state, cx| {
                        state.replace_text_in_range(Some(range.clone()), body, window, cx);
                    });
                })
                .child(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(
                            div()
                                .size(px(26.0))
                                .rounded(cx.theme().radius)
                                .bg(cx.theme().secondary)
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(
                                    Icon::new(item.icon)
                                        .xsmall()
                                        .text_color(cx.theme().foreground),
                                ),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .v_flex()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(cx.theme().foreground)
                                        .truncate()
                                        .child(item.title),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(cx.theme().muted_foreground)
                                        .truncate()
                                        .child(item.subtitle),
                                ),
                        ),
                ),
        );
    }
    card
}
