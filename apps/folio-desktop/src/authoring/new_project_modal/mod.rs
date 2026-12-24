//! Clean GPUI Kit New Project modal specialized in Typst and Pandoc workflows.

mod tree_preview;

use std::path::Path;
use std::rc::Rc;

use folio_authoring::workspace::{
    DocumentLanguage, ProjectArchitecture, ProjectLayout, StylePreset, TemplateRegistry,
};
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::gpui::{
    App, ClickEvent, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, deferred, div, px,
};
use gpui_kit::prelude::FluentBuilder as _;
use tree_preview::template_icon;

/// Callback invoked when the user switches project architecture (`Typst`, `Dual`, `Hybrid`).
pub type ProjectArchCb = Box<dyn Fn(ProjectArchitecture, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user picks a style preset (`StylePreset::id`).
pub type StylePresetCb = Box<dyn Fn(String, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user switches document language (`es` / `en`).
pub type DocumentLangCb = Box<dyn Fn(DocumentLanguage, &mut Window, &mut App) + 'static>;
/// Callback invoked when the user switches folder layout (`Academic` / `Simple`).
pub type ProjectLayoutCb = Box<dyn Fn(ProjectLayout, &mut Window, &mut App) + 'static>;

/// Localized labels for the New Project dialog.
pub struct NewProjectLabels {
    /// Dialog title.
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

/// Callbacks wired from `FolioShell` into the New Project dialog.
pub struct NewProjectActions<B, Cr, Cl, K, G> {
    /// Selects project architecture (`Typst Native`, `Pandoc + Typst Hybrid`, `Dual`).
    pub select_architecture: ProjectArchCb,
    /// Selects a style preset (`StylePreset::id`).
    pub select_preset: StylePresetCb,
    /// Selects document language (`es` / `en`).
    pub select_language: DocumentLangCb,
    /// Selects folder layout (`Academic` / `Simple`).
    pub select_layout: ProjectLayoutCb,
    /// Opens native directory chooser for parent location.
    pub browse: B,
    /// Creates the project and closes the dialog.
    pub create: Cr,
    /// Cancels and closes the dialog.
    pub close: Cl,
    /// Handles Escape / Enter key presses in the modal.
    pub key_down: K,
    /// Toggles `git init` after scaffolding.
    pub toggle_git: G,
}

/// Snapshot of modal state needed for rendering.
pub struct NewProjectViewState<'a> {
    /// Project name text input entity.
    pub name_input: &'a Entity<InputState>,
    /// Current typed project name.
    pub name_value: &'a str,
    /// Destination parent directory.
    pub parent_dir: &'a Path,
    /// Active selected template ID (`"typst"` or `"pandoc-typst"`).
    pub selected_template_id: &'a str,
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
    /// Optional validation/creation error shown inline.
    pub error: Option<&'a str>,
}

/// Renders the refactored New Project dialog using `gpui_kit` components (Typst & Pandoc only).
pub fn render_new_project_modal<B, Cr, Cl, K, G>(
    registry: &TemplateRegistry,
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
    let on_close_bg = Rc::new(actions.close);
    let header = render_new_project_header(&labels.title, Rc::clone(&on_close_bg), cx);
    let name_and_loc = render_name_and_location(state, labels, actions.browse, cx);
    let arch_section = render_architecture_section(state, actions.select_architecture, cx);
    let preset_section = render_preset_and_options(
        state,
        actions.select_preset,
        actions.select_language,
        actions.select_layout,
        cx,
    );
    let preview_tree_el = registry
        .find(state.selected_template_id)
        .map(|tpl| render_preview_tree_box(tpl.preview_tree(), &labels.preview_label, cx));
    let footer = render_new_project_footer(labels, Rc::clone(&on_close_bg), actions.create, cx);

    let body = div()
        .id("new-proj-body-scroll")
        .w_full()
        .max_h(px(520.0))
        .overflow_y_scrollbar()
        .p_5()
        .v_flex()
        .gap_4()
        .child(name_and_loc)
        .child(arch_section)
        .child(preset_section)
        .when_some(preview_tree_el, gpui_kit::gpui::ParentElement::child)
        .child(
            div()
                .w_full()
                .h_flex()
                .items_center()
                .justify_between()
                .pt_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(labels.init_git_label.clone()),
                )
                .child(
                    Switch::new("new-proj-git-switch")
                        .checked(state.init_git)
                        .on_click(actions.toggle_git),
                ),
        )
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
        });

    deferred(
        div()
            .id("new-project-backdrop")
            .absolute()
            .inset_0()
            .bg(cx.theme().background.opacity(0.72))
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .occlude()
            .on_click(move |ev, win, app| on_close_bg(ev, win, app))
            .on_key_down(actions.key_down)
            .child(
                div()
                    .id("new-project-dialog")
                    .w(px(640.0))
                    .max_w_full()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().popover)
                    .shadow_lg()
                    .v_flex()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(header)
                    .child(body)
                    .child(footer),
            ),
    )
    .with_priority(3)
}

fn render_new_project_header<Cl>(
    title: &SharedString,
    on_close: Rc<Cl>,
    cx: &App,
) -> impl IntoElement
where
    Cl: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    div()
        .w_full()
        .px_5()
        .py_3p5()
        .border_b_1()
        .border_color(cx.theme().border)
        .h_flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .h_flex()
                .items_center()
                .gap_2()
                .child(Icon::new(template_icon("typst")).small())
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().foreground)
                        .child(title.clone()),
                )
                .child(Tag::secondary().xsmall().child("Typst · Pandoc")),
        )
        .child(
            Button::new("new-proj-close-x")
                .ghost()
                .xsmall()
                .icon(IconName::Close)
                .on_click(move |ev, win, app| on_close(ev, win, app)),
        )
}

fn render_name_and_location<B>(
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
                                .bg(cx.theme().background)
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate()
                                .child(full_preview_path),
                        )
                        .child(
                            Button::new("new-proj-browse")
                                .outline()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label(labels.browse_label.clone())
                                .on_click(browse),
                        ),
                ),
        )
}

fn render_preview_tree_box(tree: &'static str, label: &SharedString, cx: &App) -> impl IntoElement {
    div()
        .w_full()
        .v_flex()
        .gap_1p5()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().muted_foreground)
                .child(label.clone()),
        )
        .child(
            div()
                .w_full()
                .p_2p5()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(tree),
        )
}

fn render_new_project_footer<Cl, Cr>(
    labels: &NewProjectLabels,
    on_close: Rc<Cl>,
    create: Cr,
    cx: &App,
) -> impl IntoElement
where
    Cl: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    Cr: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    div()
        .w_full()
        .px_5()
        .py_3()
        .border_t_1()
        .border_color(cx.theme().border)
        .h_flex()
        .items_center()
        .justify_end()
        .gap_2()
        .child(
            Button::new("new-proj-cancel")
                .outline()
                .small()
                .label(labels.cancel_label.clone())
                .on_click(move |ev, win, app| on_close(ev, win, app)),
        )
        .child(
            Button::new("new-proj-create")
                .primary()
                .small()
                .icon(IconName::Plus)
                .label(labels.create_label.clone())
                .on_click(create),
        )
}

fn render_architecture_section(
    state: &NewProjectViewState<'_>,
    select_architecture: ProjectArchCb,
    cx: &App,
) -> impl IntoElement {
    let arch_choices: [(ProjectArchitecture, &str, &str); 3] = [
        (
            ProjectArchitecture::Native,
            "Typst",
            "main.typ + templates/style.typ",
        ),
        (
            ProjectArchitecture::Hybrid,
            "Pandoc + Typst",
            "content/*.md + templates/style.typ",
        ),
        (
            ProjectArchitecture::Dual,
            "Dual",
            "markdown/ + typst/ + assets/",
        ),
    ];
    let on_select = Rc::new(select_architecture);
    let mut row = div().w_full().h_flex().gap_2();
    for (ix, (arch_val, title, desc)) in arch_choices.into_iter().enumerate() {
        let selected = state.architecture == arch_val;
        let cb = Rc::clone(&on_select);
        row = row.child(
            div().flex_1().min_w_0().child(
                ListItem::new(("new-proj-arch", ix))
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
                            .v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(title),
                                    )
                                    .when(selected, |el| {
                                        el.child(
                                            Icon::new(IconName::Check)
                                                .xsmall()
                                                .text_color(cx.theme().primary),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .truncate()
                                    .child(desc),
                            ),
                    ),
            ),
        );
    }

    div()
        .w_full()
        .v_flex()
        .gap_1p5()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().muted_foreground)
                .child("Formato (Typst & Pandoc)"),
        )
        .child(row)
}

fn render_preset_and_options(
    state: &NewProjectViewState<'_>,
    select_preset: StylePresetCb,
    select_language: DocumentLangCb,
    select_layout: ProjectLayoutCb,
    cx: &App,
) -> impl IntoElement {
    let on_preset = Rc::new(select_preset);
    let on_lang = Rc::new(select_language);
    let on_layout = Rc::new(select_layout);

    let mut preset_pills = div().w_full().h_flex().flex_wrap().gap_1p5();
    for (ix, preset) in state.style_packs.iter().enumerate() {
        let selected = state.selected_preset_id == preset.id;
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
        .v_flex()
        .gap_3()
        .when(!state.style_packs.is_empty(), |el| {
            el.child(
                div()
                    .w_full()
                    .v_flex()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().muted_foreground)
                            .child("Estilo / Preset"),
                    )
                    .child(preset_pills),
            )
        })
        .child(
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
                ),
        )
}
