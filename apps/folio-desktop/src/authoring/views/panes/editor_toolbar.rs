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
    let toolbar = render_editor_format_toolbar(is_typst, editor, cx);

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

#[derive(Clone, Copy)]
enum FormatAction {
    Heading,
    Bold,
    Italic,
    Link,
    List,
}

fn render_editor_format_toolbar(
    is_typst: bool,
    editor: &Entity<EditorState>,
    cx: &App,
) -> impl IntoElement {
    let (bold_open, bold_close) = if is_typst { ("*", "*") } else { ("**", "**") };
    let (italic_open, italic_close) = if is_typst { ("_", "_") } else { ("*", "*") };
    let heading_prefix = if is_typst { "= " } else { "# " };
    let list_prefix = "- ";

    let ed_ref = editor.read(cx);
    let text = ed_ref.text().to_string();
    let sel = ed_ref.selected_range();

    let heading_active = is_line_prefix_active(&text, sel.clone(), heading_prefix);
    let bold_active = is_inline_wrap_active(&text, sel.clone(), bold_open, bold_close).is_some();
    let italic_active = !bold_active
        && is_inline_wrap_active(&text, sel.clone(), italic_open, italic_close).is_some();
    let link_active = is_link_active(&text, sel.clone(), is_typst).is_some();
    let list_active = is_line_prefix_active(&text, sel, list_prefix);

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
        .child(format_toggle_btn(
            "ed-fmt-h1",
            None,
            Some("H1"),
            heading_active,
            is_typst,
            FormatAction::Heading,
            editor,
        ))
        .child(format_toggle_btn(
            "ed-fmt-bold",
            Some(LucideIcon::Bold),
            None,
            bold_active,
            is_typst,
            FormatAction::Bold,
            editor,
        ))
        .child(format_toggle_btn(
            "ed-fmt-italic",
            Some(LucideIcon::Italic),
            None,
            italic_active,
            is_typst,
            FormatAction::Italic,
            editor,
        ))
        .child(format_toggle_btn(
            "ed-fmt-link",
            Some(LucideIcon::Link),
            None,
            link_active,
            is_typst,
            FormatAction::Link,
            editor,
        ))
        .child(format_toggle_btn(
            "ed-fmt-list",
            Some(LucideIcon::List),
            None,
            list_active,
            is_typst,
            FormatAction::List,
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

fn format_toggle_btn(
    id: &'static str,
    icon: Option<LucideIcon>,
    label: Option<&'static str>,
    active: bool,
    is_typst: bool,
    action: FormatAction,
    editor: &Entity<EditorState>,
) -> impl IntoElement {
    let ed = editor.clone();
    let btn = Button::new(id).xsmall();
    let mut btn = if active { btn.primary() } else { btn.ghost() };
    if let Some(ic) = icon {
        btn = btn.icon(ic);
    }
    if let Some(lbl) = label {
        btn = btn.label(lbl);
    }
    btn.on_click(move |_: &ClickEvent, window, cx| {
        ed.update(cx, |state, cx| {
            let text = state.text().to_string();
            let sel = state.selected_range();
            let (new_text, new_sel) = apply_format_action(&text, sel, is_typst, action);
            state.replace_all(new_text, window, cx);
            state.set_selections(vec![(new_sel, false)], cx);
            cx.notify();
        });
    })
}

fn apply_format_action(
    text: &str,
    sel: Range<usize>,
    is_typst: bool,
    action: FormatAction,
) -> (String, Range<usize>) {
    match action {
        FormatAction::Heading => {
            let prefix = if is_typst { "= " } else { "# " };
            toggle_line_prefix(text, sel, prefix)
        }
        FormatAction::Bold => {
            let (open, close) = if is_typst { ("*", "*") } else { ("**", "**") };
            toggle_inline_wrap(text, sel, open, close, "texto")
        }
        FormatAction::Italic => {
            let (open, close) = if is_typst { ("_", "_") } else { ("*", "*") };
            toggle_inline_wrap(text, sel, open, close, "texto")
        }
        FormatAction::Link => toggle_link(text, sel, is_typst),
        FormatAction::List => toggle_line_prefix(text, sel, "- "),
    }
}

fn is_inline_wrap_active(
    text: &str,
    sel: Range<usize>,
    open: &str,
    close: &str,
) -> Option<(usize, usize)> {
    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());

    if s >= open.len()
        && e + close.len() <= text.len()
        && text.get(s - open.len()..s) == Some(open)
        && text.get(e..e + close.len()) == Some(close)
    {
        return Some((s - open.len(), e + close.len()));
    }

    if let Some(selected) = text.get(s..e)
        && selected.len() >= open.len() + close.len()
        && selected.starts_with(open)
        && selected.ends_with(close)
    {
        return Some((s, e));
    }

    if s == e {
        let line_start = text[..s].rfind('\n').map_or(0, |p| p + 1);
        let line_end = text[s..].find('\n').map_or(text.len(), |p| s + p);
        let before = &text[line_start..s];
        let after = &text[s..line_end];
        if let Some(rel_open) = before.rfind(open)
            && let Some(rel_close) = after.find(close)
        {
            return Some((line_start + rel_open, s + rel_close + close.len()));
        }
    }

    None
}

fn toggle_inline_wrap(
    text: &str,
    sel: Range<usize>,
    open: &str,
    close: &str,
    placeholder: &str,
) -> (String, Range<usize>) {
    if let Some((outer_start, outer_end)) = is_inline_wrap_active(text, sel.clone(), open, close) {
        let inner = &text[outer_start + open.len()..outer_end - close.len()];
        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..outer_start]);
        out.push_str(inner);
        out.push_str(&text[outer_end..]);
        let new_sel = outer_start..outer_start + inner.len();
        return (out, new_sel);
    }

    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());
    let (inner, select_inner) = if s == e {
        (placeholder, true)
    } else {
        (&text[s..e], true)
    };
    let mut out = String::with_capacity(text.len() + open.len() + close.len() + inner.len());
    out.push_str(&text[..s]);
    out.push_str(open);
    out.push_str(inner);
    out.push_str(close);
    out.push_str(&text[e..]);
    let new_sel = if select_inner {
        s + open.len()..s + open.len() + inner.len()
    } else {
        s..s
    };
    (out, new_sel)
}

fn is_link_active(text: &str, sel: Range<usize>, is_typst: bool) -> Option<(usize, usize, String)> {
    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());
    let line_start = text[..s].rfind('\n').map_or(0, |p| p + 1);
    let line_end = text[e..].find('\n').map_or(text.len(), |p| e + p);
    let line = &text[line_start..line_end];

    let mut pos = 0usize;
    while pos < line.len() {
        if is_typst {
            if let Some(rel) = line[pos..].find("#link(\"") {
                let start = pos + rel;
                if let Some(end_q) = line[start + 7..].find("\")[")
                    && let Some(end_b) = line[start + 7 + end_q + 3..].find(']')
                {
                    let label_start = start + 7 + end_q + 3;
                    let abs_start = line_start + start;
                    let abs_end = line_start + label_start + end_b + 1;
                    if s >= abs_start && e <= abs_end {
                        let label = line[label_start..label_start + end_b].to_owned();
                        return Some((abs_start, abs_end, label));
                    }
                    pos = label_start + end_b + 1;
                    continue;
                }
            }
            break;
        } else if let Some(rel) = line[pos..].find('[') {
            let start = pos + rel;
            if let Some(mid) = line[start + 1..].find("](")
                && let Some(end_p) = line[start + 1 + mid + 2..].find(')')
            {
                let abs_start = line_start + start;
                let abs_end = line_start + start + 1 + mid + 2 + end_p + 1;
                if s >= abs_start && e <= abs_end {
                    let label = line[start + 1..start + 1 + mid].to_owned();
                    return Some((abs_start, abs_end, label));
                }
                pos = start + 1 + mid + 2 + end_p + 1;
                continue;
            }
            pos = start + 1;
        } else {
            break;
        }
    }
    None
}

fn toggle_link(text: &str, sel: Range<usize>, is_typst: bool) -> (String, Range<usize>) {
    if let Some((abs_start, abs_end, label)) = is_link_active(text, sel.clone(), is_typst) {
        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..abs_start]);
        out.push_str(&label);
        out.push_str(&text[abs_end..]);
        return (out, abs_start..abs_start + label.len());
    }
    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());
    let label = if s == e { "enlace" } else { &text[s..e] };
    let wrapped = if is_typst {
        format!("#link(\"https://\")[{label}]")
    } else {
        format!("[{label}](https://)")
    };
    let mut out = String::with_capacity(text.len() + wrapped.len());
    out.push_str(&text[..s]);
    out.push_str(&wrapped);
    out.push_str(&text[e..]);
    let new_sel = if is_typst {
        s + 7..s + 7 + "https://".len()
    } else {
        s + 1..s + 1 + label.len()
    };
    (out, new_sel)
}

fn is_line_prefix_active(text: &str, sel: Range<usize>, prefix: &str) -> bool {
    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());
    let block_start = text[..s].rfind('\n').map_or(0, |p| p + 1);
    let block_end = text[e..].find('\n').map_or(text.len(), |p| e + p);
    let block = &text[block_start..block_end];
    let mut any = false;
    for line in block.split('\n') {
        if line.trim().is_empty() && block.contains('\n') {
            continue;
        }
        any = true;
        if !line.starts_with(prefix) {
            return false;
        }
    }
    any
}

fn toggle_line_prefix(text: &str, sel: Range<usize>, prefix: &str) -> (String, Range<usize>) {
    let s = sel.start.min(text.len());
    let e = sel.end.min(text.len());
    let block_start = text[..s].rfind('\n').map_or(0, |p| p + 1);
    let block_end = text[e..].find('\n').map_or(text.len(), |p| e + p);
    let block = &text[block_start..block_end];
    let all_prefixed = is_line_prefix_active(text, sel, prefix);

    let mut replaced = String::with_capacity(block.len() + 16);
    for (ix, line) in block.split('\n').enumerate() {
        if ix > 0 {
            replaced.push('\n');
        }
        if all_prefixed {
            replaced.push_str(line.strip_prefix(prefix).unwrap_or(line));
        } else if !line.trim().is_empty() || !block.contains('\n') {
            replaced.push_str(prefix);
            replaced.push_str(line);
        } else {
            replaced.push_str(line);
        }
    }

    let mut out = String::with_capacity(text.len() + 16);
    out.push_str(&text[..block_start]);
    out.push_str(&replaced);
    out.push_str(&text[block_end..]);
    let new_end = block_start + replaced.len();
    (out, block_start..new_end)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_wraps_selection_and_toggles_off_on_second_press() {
        let input = "Bajó más de la mitad en los tres edificios.";
        let start = "Bajó ".len();
        let end = start + "más de la mitad".len();

        let (wrapped, sel_after) =
            apply_format_action(input, start..end, false, FormatAction::Bold);
        assert_eq!(wrapped, "Bajó **más de la mitad** en los tres edificios.");
        assert_eq!(&wrapped[sel_after.clone()], "más de la mitad");
        assert!(is_inline_wrap_active(&wrapped, sel_after.clone(), "**", "**").is_some());

        let (unwrapped, sel_final) =
            apply_format_action(&wrapped, sel_after, false, FormatAction::Bold);
        assert_eq!(unwrapped, input);
        assert_eq!(&unwrapped[sel_final], "más de la mitad");
    }

    #[test]
    fn link_list_and_heading_toggle_cleanly() {
        let (linked, link_sel) =
            apply_format_action("ver estudio", 4..11, false, FormatAction::Link);
        assert_eq!(linked, "ver [estudio](https://)");
        let (unlinked, _) = apply_format_action(&linked, link_sel, false, FormatAction::Link);
        assert_eq!(unlinked, "ver estudio");

        let (listed, list_sel) =
            apply_format_action("uno\ndos", 0..7, false, FormatAction::List);
        assert_eq!(listed, "- uno\n- dos");
        let (unlisted, _) = apply_format_action(&listed, list_sel, false, FormatAction::List);
        assert_eq!(unlisted, "uno\ndos");

        let (headed, h_sel) =
            apply_format_action("Título", 0..6, false, FormatAction::Heading);
        assert_eq!(headed, "# Título");
        let (unheaded, _) = apply_format_action(&headed, h_sel, false, FormatAction::Heading);
        assert_eq!(unheaded, "Título");
    }
}
