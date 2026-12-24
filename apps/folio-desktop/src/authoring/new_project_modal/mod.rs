//! Full-page New Project view inside Home using GPUI Kit components (Typst & Pandoc only).

use std::path::Path;
use std::rc::Rc;

use folio_authoring::workspace::{
    DocumentLanguage, ProjectArchitecture, ProjectLayout, StylePreset,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::tree::{TreeItem, TreeState, tree};
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::gpui::{
    App, ClickEvent, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, SharedString, Styled as _, Window, div, px,
};
use gpui_kit::prelude::FluentBuilder as _;

/// Callback invoked when the user switches project architecture (`Typst`, `Dual`, `Hybrid`).
pub type ProjectArchCb = Box<dyn Fn(ProjectArchitecture, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user picks a style preset (`StylePreset::id`).
pub type StylePresetCb = Box<dyn Fn(String, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user switches document language (`es` / `en`).
pub type DocumentLangCb = Box<dyn Fn(DocumentLanguage, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user switches folder layout (`Academic` / `Simple`).
pub type ProjectLayoutCb = Box<dyn Fn(ProjectLayout, &mut Window, &mut App) + 'static>;

/// Localized labels for the New Project page.
pub struct NewProjectLabels {
    /// Page title.
    pub title: SharedString,
    /// Project name label.
    pub name_label: SharedString,
    /// Parent directory label.
    pub location_label: SharedString,
    /// Browse folder button label.
    pub browse_label: SharedString,
    /// Structure preview section label.
    pub preview_label: SharedString,
    /// Initialize Git repository toggle label.
    pub init_git_label: SharedString,
    /// Create button label.
    pub create_label: SharedString,
    /// Cancel button label.
    pub cancel_label: SharedString,
}

/// Callbacks wired from `FolioShell` into the New Project page.
pub struct NewProjectActions<B, Cr, Cl, K, G> {
    /// Selects project architecture (`Typst`, `Pandoc + Typst`, `Dual`).
    pub select_architecture: ProjectArchCb,
    /// Selects a style preset (`StylePreset::id`).
    pub select_preset: StylePresetCb,
    /// Selects document language (`es` / `en`).
    pub select_language: DocumentLangCb,
    /// Selects folder layout (`Academic` / `Simple`).
    pub select_layout: ProjectLayoutCb,
    /// Opens native directory chooser for parent location.
    pub browse: B,
    /// Creates the project and switches to Chat.
    pub create: Cr,
    /// Cancels and returns to Projects.
    pub close: Cl,
    /// Handles Escape / Enter key presses.
    pub key_down: K,
    /// Toggles `git init` after scaffolding.
    pub toggle_git: G,
}

/// Snapshot of state needed for rendering the New Project page.
pub struct NewProjectViewState<'a> {
    /// Project name text input entity.
    pub name_input: &'a Entity<InputState>,
    /// Current typed project name.
    pub name_value: &'a str,
    /// Destination parent directory.
    pub parent_dir: &'a Path,
    /// Selected project architecture (`Native`, `Dual`, `Hybrid`).
    pub architecture: ProjectArchitecture,
    /// Available Style Packs discovered from `~/.folio/styles`.
    pub style_packs: &'a [StylePreset],
    /// Selected style preset ID.
    pub selected_preset_id: &'a str,
    /// Selected primary document language (`es`, `en`).
    pub language: DocumentLanguage,
    /// Selected folder layout (`Academic`, `Simple`).
    pub layout: ProjectLayout,
    /// Whether `git init` will run after scaffolding.
    pub init_git: bool,
    /// GPUI Kit [`TreeState`] for the "Lo que se va a crear" preview.
    pub preview_tree: &'a Entity<TreeState>,
    /// Optional validation/creation error shown inline.
    pub error: Option<&'a str>,
}

/// Renders the full-page 2-column New Project view inside Home (Typst & Pandoc only).
pub fn render_new_project_page<B, Cr, Cl, K, G>(
    state: &NewProjectViewState<'_>,
    labels: &NewProjectLabels,
    actions: NewProjectActions<B, Cr, Cl, K, G>,
    cx: &App,
) -> impl IntoElement
where
    B: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    Cr: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    Cl: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    K: Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    G: Fn(&bool, &mut Window, &mut App) + 'static,
{
    let on_close = Rc::new(actions.close);
    let left_col = render_left_form(state, labels, actions.browse, actions.select_architecture, actions.select_preset, actions.select_language, actions.select_layout, actions.toggle_git, actions.create, on_close, cx);
    let right_col = render_structure_preview_column(state, labels, cx);

    div()
        .id("home-new-project-page")
        .w_full()
        .max_w(px(960.0))
        .h_full()
        .min_h_0()
        .overflow_y_scrollbar()
        .on_key_down(actions.key_down)
        .h_flex()
        .items_start()
        .gap_8()
        .child(left_col)
        .child(right_col)
}

#[expect(clippy::too_many_arguments)]
fn render_left_form<B, Cr, Cl, G>(
    state: &NewProjectViewState<'_>,
    labels: &NewProjectLabels,
    browse: B,
    select_architecture: ProjectArchCb,
    select_preset: StylePresetCb,
    select_language: DocumentLangCb,
    select_layout: ProjectLayoutCb,
    toggle_git: G,
    create: Cr,
    on_close: Rc<Cl>,
    cx: &App,
) -> impl IntoElement
where
    B: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    Cr: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    Cl: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    G: Fn(&bool, &mut Window, &mut App) + 'static,
{
    let git_row = div()
        .w_full()
        .h_flex()
        .items_center()
        .justify_between()
        .gap_3()
        .pt_1()
        .child(
            div()
                .v_flex()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().foreground)
                        .child(labels.init_git_label.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Cada cambio queda registrado en tu computadora"),
                ),
        )
        .child(
            Switch::new("new-proj-git-switch")
                .checked(state.init_git)
                .on_click(toggle_git),
        );

    let buttons = div()
        .w_full()
        .h_flex()
        .items_center()
        .gap_2()
        .pt_1()
        .child(
            Button::new("new-proj-create")
                .primary()
                .small()
                .label(labels.create_label.clone())
                .on_click(create),
        )
        .child(
            Button::new("new-proj-cancel")
                .ghost()
                .small()
                .label(labels.cancel_label.clone())
                .on_click(move |ev, win, app| on_close(ev, win, app)),
        );

    let name_loc_section = render_name_and_location_fields(state, labels, browse, cx);

    div()
        .flex_1()
        .min_w(px(340.0))
        .v_flex()
        .gap_4()
        .child(
            div()
                .v_flex()
                .gap_1()
                .child(
                    div()
                        .h_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_2xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .child(labels.title.clone()),
                        )
                        .child(Tag::secondary().xsmall().child("Typst · Pandoc")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Folio crea las carpetas y deja todo listo para escribir."),
                ),
        )
        .child(name_loc_section)
        .child(render_format_section(state, select_architecture, select_preset, cx))
        .child(render_lang_and_layout(state, select_language, select_layout, cx))
        .child(git_row)
        .when_some(state.error, |el, err| {
            el.child(
                div()
                    .w_full()
                    .p_2()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(cx.theme().danger)
                    .text_xs()
                    .text_color(cx.theme().danger)
                    .child(err.to_owned()),
            )
        })
        .child(buttons)
}

fn render_name_and_location_fields<B>(
    state: &NewProjectViewState<'_>,
    labels: &NewProjectLabels,
    browse: B,
    cx: &App,
) -> impl IntoElement
where
    B: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let full_preview_path = if state.name_value.trim().is_empty() {
        state.parent_dir.display().to_string()
    } else {
        state
            .parent_dir
            .join(state.name_value.trim())
            .display()
            .to_string()
    };
    div()
        .w_full()
        .v_flex()
        .gap_3()
        .child(
            div()
                .w_full()
                .v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().muted_foreground)
                        .child(labels.name_label.clone()),
                )
                .child(Input::new(state.name_input).small()),
        )
        .child(
            div()
                .w_full()
                .v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().muted_foreground)
                        .child(labels.location_label.clone()),
                )
                .child(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .px_2p5()
                                .py_1p5()
                                .rounded(cx.theme().radius)
                                .border_1()
                                .border_color(cx.theme().border)
                                .bg(cx.theme().secondary.opacity(0.4))
                                .h_flex()
                                .items_center()
                                .gap_2()
                                .child(Icon::new(IconName::FolderOpen).xsmall())
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .text_color(cx.theme().foreground)
                                        .child(full_preview_path),
                                ),
                        )
                        .child(
                            Button::new("new-proj-browse")
                                .outline()
                                .small()
                                .label(labels.browse_label.clone())
                                .on_click(browse),
                        ),
                ),
        )
}

fn render_format_section(
    state: &NewProjectViewState<'_>,
    select_architecture: ProjectArchCb,
    select_preset: StylePresetCb,
    cx: &App,
) -> impl IntoElement {
    let arch_choices: [(ProjectArchitecture, &str, &str); 3] = [
        (
            ProjectArchitecture::Hybrid,
            "Pandoc + Typst",
            "Capítulos en Markdown con estilo centralizado en Typst",
        ),
        (
            ProjectArchitecture::Native,
            "Typst nativo",
            "Documentos y plantillas directamente en Typst",
        ),
        (
            ProjectArchitecture::Dual,
            "Dual (Markdown + Typst)",
            "Carpetas separadas compartiendo assets/",
        ),
    ];
    let on_arch = Rc::new(select_architecture);
    let mut arch_list = div().w_full().v_flex().gap_1p5();
    for (ix, (arch_val, title, desc)) in arch_choices.into_iter().enumerate() {
        let selected = state.architecture == arch_val;
        arch_list = arch_list.child(render_arch_radio_row(
            ix,
            arch_val,
            title,
            desc,
            selected,
            Rc::clone(&on_arch),
            cx,
        ));
    }

    let preset_pills = render_preset_pills(state.style_packs, state.selected_preset_id, select_preset);

    div()
        .w_full()
        .v_flex()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().muted_foreground)
                .child("Formato"),
        )
        .child(arch_list)
        .when(!state.style_packs.is_empty(), |el| {
            el.child(
                div()
                    .pt_1()
                    .v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().muted_foreground)
                            .child("Estilo visual (Style Pack)"),
                    )
                    .child(preset_pills),
            )
        })
}

fn render_arch_radio_row(
    ix: usize,
    arch_val: ProjectArchitecture,
    title: &'static str,
    desc: &'static str,
    selected: bool,
    cb: Rc<ProjectArchCb>,
    cx: &App,
) -> impl IntoElement {
    ListItem::new(("new-proj-arch", ix))
        .px_3()
        .py_2()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(if selected {
            cx.theme().primary
        } else {
            cx.theme().border
        })
        .selected(selected)
        .on_click(move |_, win, app| cb(arch_val, win, app))
        .child(
            div()
                .w_full()
                .h_flex()
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .size(px(14.0))
                        .rounded_full()
                        .border_1()
                        .border_color(if selected {
                            cx.theme().primary
                        } else {
                            cx.theme().muted_foreground
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected, |el| {
                            el.child(div().size(px(8.0)).rounded_full().bg(cx.theme().primary))
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .v_flex()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate()
                                .child(desc),
                        ),
                ),
        )
}

fn render_preset_pills(
    style_packs: &[StylePreset],
    selected_preset_id: &str,
    select_preset: StylePresetCb,
) -> impl IntoElement {
    let on_preset = Rc::new(select_preset);
    let mut preset_pills = div().w_full().h_flex().flex_wrap().gap_1p5();
    for (ix, preset) in style_packs.iter().enumerate() {
        let selected = selected_preset_id == preset.id;
        let cb = Rc::clone(&on_preset);
        let pid = preset.id.clone();
        preset_pills = preset_pills.child(
            Button::new(ElementId::Name(format!("new-proj-preset-{ix}").into()))
                .xsmall()
                .outline()
                .selected(selected)
                .label(preset.label.clone())
                .on_click(move |_, win, app| cb(pid.clone(), win, app)),
        );
    }
    preset_pills
}

fn render_lang_and_layout(
    state: &NewProjectViewState<'_>,
    select_language: DocumentLangCb,
    select_layout: ProjectLayoutCb,
    cx: &App,
) -> impl IntoElement {
    let on_lang = Rc::new(select_language);
    let on_layout = Rc::new(select_layout);

    let mut lang_pills = div().h_flex().gap_1();
    for (ix, lang) in DocumentLanguage::ALL.iter().enumerate() {
        let selected = state.language == *lang;
        let cb = Rc::clone(&on_lang);
        let l = *lang;
        lang_pills = lang_pills.child(
            Button::new(("new-proj-lang", ix))
                .xsmall()
                .outline()
                .selected(selected)
                .label(lang.label())
                .on_click(move |_, win, app| cb(l, win, app)),
        );
    }

    let mut layout_pills = div().h_flex().gap_1();
    for (ix, layout) in ProjectLayout::ALL.iter().enumerate() {
        let selected = state.layout == *layout;
        let cb = Rc::clone(&on_layout);
        let lay = *layout;
        layout_pills = layout_pills.child(
            Button::new(("new-proj-layout", ix))
                .xsmall()
                .outline()
                .selected(selected)
                .label(layout.label())
                .on_click(move |_, win, app| cb(lay, win, app)),
        );
    }

    div()
        .w_full()
        .h_flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().muted_foreground)
                        .child("Idioma"),
                )
                .child(lang_pills),
        )
        .child(
            div()
                .v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().muted_foreground)
                        .child("Estructura"),
                )
                .child(layout_pills),
        )
}

/// Builds `gpui_kit` [`TreeItem`]s for the New Project structure preview.
#[must_use]
pub fn build_new_project_preview_items(arch: ProjectArchitecture) -> Vec<TreeItem> {
    let dir = |id: &str, label: &str, children: Vec<TreeItem>| {
        TreeItem::new(id.to_owned(), label.to_owned())
            .folder(true)
            .expanded(true)
            .children(children)
    };
    let file = |id: &str, label: &str| TreeItem::new(id.to_owned(), label.to_owned());

    match arch {
        ProjectArchitecture::Hybrid => vec![
            dir(
                "content/|Capítulos en Markdown",
                "content/",
                vec![
                    file("index.md|Portada y entrada", "index.md"),
                    file("01-intro.md|Primer capítulo", "01-intro.md"),
                ],
            ),
            dir(
                "templates/|Diseño centralizado",
                "templates/",
                vec![file("style.typ|Tipografía, colores y márgenes", "style.typ")],
            ),
            dir("assets/|Imágenes y diagramas", "assets/", vec![]),
            file(".folio/config.toml|Ajustes del proyecto", ".folio/config.toml"),
            file(".folio/pdf.toml|Configuración de PDF Studio", ".folio/pdf.toml"),
        ],
        ProjectArchitecture::Native => vec![
            dir(
                "chapters/|Capítulos en Typst",
                "chapters/",
                vec![file("01-intro.typ|Primer capítulo", "01-intro.typ")],
            ),
            dir(
                "templates/|Diseño centralizado",
                "templates/",
                vec![file("style.typ|Tipografía, colores y márgenes", "style.typ")],
            ),
            dir("assets/|Imágenes y diagramas", "assets/", vec![]),
            file("main.typ|Documento principal", "main.typ"),
            file(".folio/config.toml|Ajustes del proyecto", ".folio/config.toml"),
        ],
        ProjectArchitecture::Dual => vec![
            dir(
                "markdown/|Contenido en Markdown",
                "markdown/",
                vec![file("index.md|Entrada Markdown", "index.md")],
            ),
            dir(
                "typst/|Edición impresa en Typst",
                "typst/",
                vec![
                    file("templates/style.typ|Diseño centralizado", "templates/style.typ"),
                    file("main.typ|Entrada Typst", "main.typ"),
                ],
            ),
            dir("assets/|Imágenes compartidas", "assets/", vec![]),
            file(".folio/config.toml|Ajustes del proyecto", ".folio/config.toml"),
        ],
    }
}

fn render_structure_preview_column(
    state: &NewProjectViewState<'_>,
    labels: &NewProjectLabels,
    cx: &App,
) -> impl IntoElement {
    let tree_el = tree(state.preview_tree, move |ix, entry, _selected, _win, cx| {
        let item = entry.item();
        let is_folder = entry.is_folder();
        let expanded = entry.is_expanded();
        let desc = item
            .id
            .as_ref()
            .split_once('|')
            .map_or("", |(_, d)| d)
            .to_owned();
        let chevron = if is_folder {
            Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .xsmall()
            .text_color(cx.theme().muted_foreground)
            .into_any_element()
        } else {
            div().w(px(12.0)).into_any_element()
        };
        let icon = if is_folder {
            Icon::new(IconName::FolderOpen).xsmall()
        } else {
            Icon::new(LucideIcon::FileText).xsmall()
        };

        ListItem::new(("new-proj-tree-row", ix))
            .py_1()
            .px_2()
            .rounded(cx.theme().radius)
            .child(
                div()
                    .w_full()
                    .pl(px(if entry.depth() == 0 { 0.0 } else { 16.0 }))
                    .h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(chevron)
                            .child(icon.text_color(cx.theme().muted_foreground))
                            .child(item.label.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(desc),
                    ),
            )
    });

    div()
        .flex_1()
        .min_w(px(300.0))
        .pt_8()
        .v_flex()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().muted_foreground)
                .child(labels.preview_label.clone()),
        )
        .child(
            div()
                .w_full()
                .h(px(280.0))
                .p_3()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().secondary.opacity(0.35))
                .child(tree_el),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("Son archivos de texto. Puedes renombrarlos o abrirlos con otro editor."),
        )
}
