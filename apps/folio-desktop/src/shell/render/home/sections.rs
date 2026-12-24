use super::super::*;
use crate::shell::HomeSection;
use folio_agent::infrastructure::threads::format_relative_age;
use folio_settings::i18n::locales::keys;
use gpui_kit::component::Icon;
use gpui_kit::component::badge::Badge;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::tag::Tag;
use gpui_kit::gpui::{AnyElement, ClickEvent, Image, ImageFormat, ObjectFit, img};

impl FolioShell {
    pub(super) fn render_home_projects(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_PROJECTS));
        let empty = self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_EMPTY));
        let open_label = self.t(&LocalizedMessage::new(keys::HOME_QUICK_OPEN_FOLDER));
        let new_label = self.t(&LocalizedMessage::new(keys::HOME_QUICK_NEW_PROJECT));
        let recents = self.config.general.recent_workspaces.clone();

        let actions = div()
            .h_flex()
            .gap_2()
            .child(
                Button::new("home-projects-open")
                    .outline()
                    .small()
                    .icon(IconName::FolderOpen)
                    .label(open_label)
                    .on_click(cx.listener(Self::prompt_open_folder)),
            )
            .child(
                Button::new("home-projects-new")
                    .primary()
                    .small()
                    .icon(IconName::Plus)
                    .label(new_label)
                    .on_click(cx.listener(Self::open_new_project_modal)),
            );

        let featured_path = self
            .home_selected_project
            .clone()
            .or_else(|| recents.first().cloned());

        let featured_card = featured_path
            .as_deref()
            .map(|p| self.render_continue_where_left_off_card(p, cx));

        let list = div()
            .id("home-projects-scroll")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .v_flex()
            .gap_3()
            .when_some(featured_card, gpui_kit::gpui::ParentElement::child)
            .when(recents.is_empty(), |el| {
                el.child(
                    div()
                        .w_full()
                        .rounded(cx.theme().radius_lg)
                        .border_1()
                        .border_color(cx.theme().border)
                        .p_6()
                        .text_sm()
                        .text_center()
                        .text_color(cx.theme().muted_foreground)
                        .child(empty),
                )
            })
            .children(recents.into_iter().enumerate().map(|(ix, path)| {
                self.render_home_project_card(ix, &path, cx)
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .h_full()
            .min_h_0()
            .v_flex()
            .gap_4()
            .child(render_section_header(title, actions, cx))
            .child(list)
    }

    pub(crate) fn update_active_project_snapshot(&mut self) {
        let Some(ws) = &self.workspace else {
            return;
        };
        let ws_root = ws.root().to_path_buf();
        let mut snap = self
            .project_snapshots
            .get(&ws_root)
            .cloned()
            .unwrap_or_else(|| super::snapshots::inspect_project_snapshot_from_disk(&ws_root));
        if let Some(doc) = self.active_doc() {
            snap.last_file = Some(doc.as_str().to_owned());
        }
        match &self.preview {
            crate::authoring::preview::PreviewContent::Pages(pages) if !pages.is_empty() => {
                snap.page_count = Some(pages.len());
            }
            crate::authoring::preview::PreviewContent::LazyPdf { page_count, .. } => {
                snap.page_count = Some(*page_count);
            }
            _ => {}
        }
        snap.diagnostics_count = self.diagnostics.len();
        snap.updated_epoch_secs = folio_agent::infrastructure::threads::now_epoch_secs();
        self.project_snapshots.upsert(&ws_root, snap);
    }

    pub(crate) fn ensure_latest_project_thumbnail(&mut self, cx: &mut Context<Self>) {
        let target = self
            .home_selected_project
            .clone()
            .or_else(|| self.config.general.recent_workspaces.first().cloned());
        if let Some(ws_path) = target {
            self.ensure_home_project_thumbnail(&ws_path, cx);
        }
    }

    pub(crate) fn ensure_home_project_thumbnail(
        &mut self,
        ws_path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let needs_thumb = !self.home_project_thumbs.contains_key(ws_path)
            && !self.home_project_thumb_loading.contains(ws_path);
        let needs_snap = self.project_snapshots.get(ws_path).is_none();
        if !needs_thumb && !needs_snap {
            return;
        }
        let typst_bin = self
            .active_engine_binaries
            .get("typst")
            .and_then(|rw| rw.read().ok().and_then(|g| g.clone()))
            .unwrap_or_else(|| PathBuf::from("typst"));
        let ws_owned = ws_path.to_path_buf();
        if needs_thumb {
            self.home_project_thumb_loading.insert(ws_owned.clone());
        }

        cx.spawn(async move |this, cx| {
            let ws_bg = ws_owned.clone();
            let (thumb_res, snap_res) = std::thread::spawn(move || {
                let thumb = if needs_thumb {
                    render_project_thumbnail(&typst_bin, &ws_bg)
                } else {
                    None
                };
                let snap = if needs_snap {
                    Some(super::snapshots::inspect_project_snapshot_from_disk(&ws_bg))
                } else {
                    None
                };
                (thumb, snap)
            })
            .join()
            .unwrap_or((None, None));

            let _ = this.update(cx, |shell, cx| {
                if needs_thumb {
                    shell.home_project_thumb_loading.remove(&ws_owned);
                    shell
                        .home_project_thumbs
                        .insert(ws_owned.clone(), thumb_res.map(Arc::new));
                }
                if let Some(snap) = snap_res {
                    shell.project_snapshots.upsert(&ws_owned, snap);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_continue_where_left_off_card(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let snap = self.project_snapshots.get(path);
        let folder_name = path.file_name().map_or_else(
            || path.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        let title = snap
            .and_then(|s| s.title.as_deref())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&folder_name)
            .to_owned();
        let subtitle = snap
            .and_then(|s| s.last_file.as_deref())
            .map_or_else(|| path.display().to_string(), str::to_owned);
        let pills = render_snapshot_pills(snap);
        let thumb_el = self.render_project_thumb_box(path, cx);
        let path_open = path.to_path_buf();

        div()
            .w_full()
            .p_4()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            .h_flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_flex()
                    .items_center()
                    .gap_4()
                    .when_some(thumb_el, gpui_kit::gpui::ParentElement::child)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Continúa donde lo dejaste"),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cx.theme().foreground)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(subtitle),
                            )
                            .child(pills),
                    ),
            )
            .child(
                Button::new("home-featured-open")
                    .outline()
                    .small()
                    .label("Abrir")
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.select_home_project(Some(path_open.clone()), cx);
                        this.open_home_project_in_editor(win, cx);
                    })),
            )
    }

    fn render_home_project_card(
        &self,
        ix: usize,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_selected = self.home_selected_project.as_deref() == Some(path);
        let header = Self::render_home_project_card_header(ix, path, is_selected, cx);
        let status_label = if is_selected && self.agent_panel.running {
            "Running"
        } else {
            "Idle"
        };

        div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            .overflow_hidden()
            .v_flex()
            .child(header)
            .child(
                div()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(status_label),
            )
            .child(self.render_home_project_card_rows(ix, path, cx))
    }

    fn render_project_thumb_box(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.home_project_thumb_loading.contains(path) {
            return Some(
                Skeleton::new()
                    .w(px(124.0))
                    .h(px(175.0))
                    .rounded(cx.theme().radius)
                    .into_any_element(),
            );
        }
        let thumb = self.home_project_thumbs.get(path)?.as_ref()?;
        let path_open = path.to_path_buf();
        Some(
            div()
                .id("home-project-latest-thumb")
                .w(px(124.0))
                .h(px(175.0))
                .flex_shrink_0()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(gpui_kit::gpui::white())
                .overflow_hidden()
                .shadow_sm()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, win, cx| {
                    this.select_home_project(Some(path_open.clone()), cx);
                    this.open_home_project_in_editor(win, cx);
                }))
                .child(
                    img(Arc::clone(thumb))
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
        )
    }

    fn render_home_project_card_header(
        ix: usize,
        path: &std::path::Path,
        is_selected: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = path.file_name().map_or_else(
            || path.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        let full = path.display().to_string();
        let path_select = path.to_path_buf();
        let path_new = path.to_path_buf();

        div()
            .w_full()
            .px_3()
            .py_2p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .h_flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .child(Icon::new(IconName::FolderOpen).small())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .v_flex()
                            .child(
                                div()
                                    .h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(name),
                                    )
                                    .when(is_selected, |el| el.child(Badge::new().dot())),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(full),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new(("home-proj-card-new", ix))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Plus)
                            .label("New Conversation")
                            .on_click(cx.listener(move |this, _, win, cx| {
                                this.select_home_project(Some(path_new.clone()), cx);
                                let kind = this.agent_panel.current_thread().map_or(
                                    folio_agent::infrastructure::threads::ThreadKind::FolioAgent,
                                    |t| t.kind.clone(),
                                );
                                this.start_new_agent_thread_kind(&kind, win, cx);
                                this.home_section = HomeSection::Compose;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(("home-proj-card-open", ix))
                            .outline()
                            .xsmall()
                            .label("Open")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select_home_project(Some(path_select.clone()), cx);
                                this.home_section = HomeSection::Compose;
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_home_project_card_rows(
        &self,
        ix: usize,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        const INITIAL_VISIBLE: usize = 5;
        let active_thread_id = self.agent_panel.current_thread().map(|t| t.id.as_str());
        let threads: Vec<_> = self
            .agent_panel
            .thread_store
            .threads
            .iter()
            .filter(|t| t.workspace_root == path)
            .collect();
        let total = threads.len();
        if total == 0 {
            return div()
                .px_3()
                .pb_2p5()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("No conversations yet");
        }

        let expanded = self.home_history_expanded_ws.contains(path);
        let visible_count = if expanded {
            total
        } else {
            INITIAL_VISIBLE.min(total)
        };
        let hidden_count = total.saturating_sub(visible_count);
        let path_toggle = path.to_path_buf();

        let mut rows = div().w_full().px_1p5().pb_1p5().v_flex().gap_0p5();
        for (t_ix, thread) in threads.into_iter().take(visible_count).enumerate() {
            let is_active = active_thread_id == Some(thread.id.as_str());
            let tid = thread.id.clone();
            let ws_click = path.to_path_buf();
            let age = format_relative_age(thread.updated_epoch_secs);
            rows = rows.child(
                ListItem::new(("home-proj-thread", ix * 1000 + t_ix))
                    .rounded(cx.theme().radius)
                    .selected(is_active)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        if this.home_selected_project.as_ref() != Some(&ws_click) {
                            this.select_home_project(Some(ws_click.clone()), cx);
                        }
                        this.select_persisted_agent_thread(&tid, win, cx);
                        this.home_section = HomeSection::Compose;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w_full()
                            .h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .child(thread.title.clone()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(age),
                            ),
                    ),
            );
        }

        if total > INITIAL_VISIBLE {
            let label = if expanded {
                "Show Less".to_owned()
            } else {
                format!("Show {hidden_count} More")
            };
            rows = rows.child(
                ListItem::new(("home-proj-more", ix))
                    .rounded(cx.theme().radius)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.home_history_expanded_ws.remove(&path_toggle) {
                            this.home_history_expanded_ws.insert(path_toggle.clone());
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(label),
                    ),
            );
        }

        rows
    }

    pub(super) fn render_home_styles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_STYLES));
        let lang = self.default_document_language();

        let action = Button::new("home-styles-settings")
            .outline()
            .small()
            .label(self.t(&LocalizedMessage::new(keys::HOME_NAV_SETTINGS)))
            .on_click(cx.listener(|this, _, win, cx| {
                this.settings_category = SettingsCategory::Appearance;
                this.toggle_settings(&ClickEvent::default(), win, cx);
            }));

        let list = div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .overflow_hidden()
            .v_flex()
            .children(self.available_style_packs.iter().map(|preset| {
                let pid = preset.id.clone();
                let subtitle = format!("{} · {}", preset.paper.to_uppercase(), preset.margin);
                ListItem::new(SharedString::from(format!("home-style-{pid}")))
                    .py_2p5()
                    .px_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.open_home_style_pack(&pid, lang, win, cx);
                    }))
                    .child(render_section_row(preset.label.clone(), subtitle, false, cx))
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .v_flex()
            .gap_4()
            .child(render_section_header(title, action, cx))
            .child(list)
    }

    pub(super) fn render_home_agents(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.t(&LocalizedMessage::new(keys::HOME_NAV_AGENTS));
        let options = self.collect_available_agent_options();
        let active_kind = self
            .agent_panel
            .current_thread()
            .map(|t| t.kind.clone());

        let action = Button::new("home-agents-settings")
            .outline()
            .small()
            .icon(IconName::Settings)
            .label(self.t(&LocalizedMessage::new(keys::HOME_NAV_SETTINGS)))
            .on_click(cx.listener(|this, _, win, cx| {
                this.settings_category = SettingsCategory::Agent;
                this.toggle_settings(&ClickEvent::default(), win, cx);
            }));

        let list = div()
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .overflow_hidden()
            .v_flex()
            .children(options.into_iter().enumerate().map(|(ix, opt)| {
                let active = active_kind.as_ref() == Some(&opt.kind);
                let kind = opt.kind;
                ListItem::new(("home-agent-row", ix))
                    .py_2p5()
                    .px_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .selected(active)
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.start_new_agent_thread_kind(&kind, win, cx);
                        this.home_section = HomeSection::Compose;
                        cx.notify();
                    }))
                    .child(render_section_row(opt.label, opt.badge.to_owned(), active, cx))
            }));

        div()
            .w_full()
            .max_w(px(640.0))
            .v_flex()
            .gap_4()
            .child(render_section_header(title, action, cx))
            .child(list)
    }
}

fn render_section_header(
    title: SharedString,
    right: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    div()
        .h_flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(cx.theme().foreground)
                .child(title),
        )
        .child(right)
}

fn render_section_row(
    title: String,
    subtitle: String,
    checked: bool,
    cx: &App,
) -> impl IntoElement {
    div()
        .w_full()
        .h_flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .v_flex()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(subtitle),
                ),
        )
        .child(Icon::new(if checked { IconName::Check } else { IconName::ChevronRight }).small())
}

fn render_snapshot_pills(
    snap: Option<&super::snapshots::ProjectSnapshot>,
) -> impl IntoElement + use<> {
    let preset_lang = match (
        snap.and_then(|s| s.preset.as_deref()),
        snap.and_then(|s| s.language.as_deref()),
    ) {
        (Some(p), Some(l)) => Some(format!("{p}, {l}")),
        (Some(p), None) => Some(p.to_owned()),
        (None, Some(l)) => Some(l.to_owned()),
        (None, None) => None,
    };
    let pages_label = snap.and_then(|s| s.page_count).map(|n| {
        if n == 1 {
            "1 página".to_owned()
        } else {
            format!("{n} páginas")
        }
    });
    let diag_count = snap.map_or(0, |s| s.diagnostics_count);
    let diag_label = if diag_count == 1 {
        "1 problema".to_owned()
    } else {
        format!("{diag_count} problemas")
    };

    div()
        .pt_1()
        .h_flex()
        .items_center()
        .gap_1p5()
        .when_some(preset_lang, |el, label| {
            el.child(Tag::secondary().xsmall().child(label))
        })
        .when_some(pages_label, |el, label| {
            el.child(Tag::secondary().xsmall().child(label))
        })
        .child(if diag_count > 0 {
            Tag::warning().xsmall().child(diag_label)
        } else {
            Tag::secondary().xsmall().child(diag_label)
        })
}

fn render_project_thumbnail(
    typst_bin: &std::path::Path,
    ws_root: &std::path::Path,
) -> Option<Image> {
    if let Some(pdf_path) = find_dist_pdf(ws_root)
        && let Some(img) = rasterize_pdf_first_page(&pdf_path)
    {
        return Some(img);
    }
    if let Some(entry) = resolve_project_typst_entry(ws_root)
        && let Some(img) = render_first_page_png(typst_bin, ws_root, &entry)
    {
        return Some(img);
    }
    if let Some(md_entry) = resolve_project_markdown_entry(ws_root) {
        return render_markdown_first_page_png(typst_bin, ws_root, &md_entry);
    }
    None
}

fn find_dist_pdf(ws_root: &std::path::Path) -> Option<PathBuf> {
    let dist = ws_root.join("dist");
    let entries = std::fs::read_dir(dist).ok()?;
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

fn rasterize_pdf_first_page(pdf_path: &std::path::Path) -> Option<Image> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let prefix = std::env::temp_dir().join(format!("folio-pdf-thumb-{stamp}"));
    let out_png = prefix.with_extension("png");
    let output = std::process::Command::new("pdftoppm")
        .arg("-png")
        .arg("-f")
        .arg("1")
        .arg("-l")
        .arg("1")
        .arg("-r")
        .arg("120")
        .arg("-singlefile")
        .arg(pdf_path)
        .arg(&prefix)
        .output()
        .ok()?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&out_png);
        return None;
    }
    let bytes = std::fs::read(&out_png).ok()?;
    let _ = std::fs::remove_file(&out_png);
    Some(Image::from_bytes(ImageFormat::Png, bytes))
}

fn resolve_project_typst_entry(ws_root: &std::path::Path) -> Option<PathBuf> {
    for rel in ["typst/main.typ", "main.typ"] {
        let candidate = ws_root.join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn resolve_project_markdown_entry(ws_root: &std::path::Path) -> Option<PathBuf> {
    let index = ws_root.join("content/index.md");
    if index.is_file() {
        return Some(index);
    }
    let content_dir = ws_root.join("content");
    let mut mds: Vec<PathBuf> = std::fs::read_dir(content_dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
        .collect();
    mds.sort();
    mds.into_iter().next()
}

fn render_markdown_first_page_png(
    typst_bin: &std::path::Path,
    ws_root: &std::path::Path,
    md_path: &std::path::Path,
) -> Option<Image> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp_typ = std::env::temp_dir().join(format!("folio-md-thumb-{stamp}.typ"));
    let pandoc = std::process::Command::new("pandoc")
        .arg(md_path)
        .arg("--from=markdown")
        .arg("--to=typst")
        .arg("-o")
        .arg(&tmp_typ)
        .output()
        .ok()?;
    if !pandoc.status.success() {
        let _ = std::fs::remove_file(&tmp_typ);
        return None;
    }
    let img = render_first_page_png(typst_bin, ws_root, &tmp_typ);
    let _ = std::fs::remove_file(&tmp_typ);
    img
}

fn render_first_page_png(
    typst_bin: &std::path::Path,
    ws_root: &std::path::Path,
    entry: &std::path::Path,
) -> Option<Image> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let out_path = std::env::temp_dir().join(format!("folio-thumb-{stamp}.png"));
    let output = std::process::Command::new(typst_bin)
        .arg("compile")
        .arg("--root")
        .arg(ws_root)
        .arg("--pages")
        .arg("1")
        .arg("--format")
        .arg("png")
        .arg("--ppi")
        .arg("144")
        .arg(entry)
        .arg(&out_path)
        .output()
        .ok()?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&out_path);
        return None;
    }
    let bytes = std::fs::read(&out_path).ok()?;
    let _ = std::fs::remove_file(&out_path);
    Some(Image::from_bytes(ImageFormat::Png, bytes))
}
