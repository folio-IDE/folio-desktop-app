use super::super::*;
use crate::shell::HomeSection;
use folio_settings::i18n::MessageKey;
use folio_settings::i18n::locales::keys;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::tag::Tag;
use gpui_kit::gpui::{
    Anchor, AnyElement, ClickEvent, Image, ImageFormat, ObjectFit, PathPromptOptions, img,
};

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
                Button::new("home-projects-convert")
                    .outline()
                    .small()
                    .icon(Icon::new(LucideIcon::FolderSync).small())
                    .label(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_IMPORT_FOLDER)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_convert_folder_view(cx);
                    })),
            )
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
            .or_else(|| recents.first().cloned())
            .filter(|p| p.exists());
        let featured_card = featured_path
            .as_deref()
            .map(|p| self.render_continue_where_left_off_card(p, cx));
        let body_section = if recents.is_empty() {
            self.render_projects_empty_guide(cx).into_any_element()
        } else {
            self.render_projects_table(&recents, &empty, cx)
                .into_any_element()
        };

        let list = div()
            .id("home-projects-scroll")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .v_flex()
            .gap_4()
            .when_some(featured_card, gpui_kit::gpui::ParentElement::child)
            .child(body_section);

        div()
            .w_full()
            .max_w(px(760.0))
            .h_full()
            .min_h_0()
            .v_flex()
            .gap_4()
            .child(render_section_header(title, actions, cx))
            .child(list)
    }

    pub(super) fn render_home_new_project(&self, cx: &mut Context<Self>) -> AnyElement {
        let name_value = self.new_project_name_input.read(cx).value().to_string();
        let labels = NewProjectLabels {
            title: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TITLE)),
            subtitle: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_SUBTITLE)),
            name_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_NAME)),
            location_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_LOCATION)),
            browse_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_BROWSE)),
            format_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_FORMAT_LABEL)),
            style_pack_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_STYLE_PACK_LABEL)),
            language_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_LANGUAGE_LABEL)),
            structure_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_STRUCTURE_LABEL)),
            preview_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_PREVIEW)),
            preview_hint: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_PREVIEW_HINT)),
            init_git_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_INIT_GIT)),
            git_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_GIT_DESC)),
            create_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_CREATE)),
            cancel_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_CANCEL)),
            arch_hybrid_title: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_HYBRID_TITLE)),
            arch_hybrid_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_HYBRID_DESC)),
            arch_native_title: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_NATIVE_TITLE)),
            arch_native_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_NATIVE_DESC)),
            arch_dual_title: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_DUAL_TITLE)),
            arch_dual_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_ARCH_DUAL_DESC)),
            layout_academic_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_LAYOUT_ACADEMIC_DESC)),
            layout_simple_desc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_LAYOUT_SIMPLE_DESC)),
        };

        let view_state = NewProjectViewState {
            name_input: &self.new_project_name_input,
            name_value: &name_value,
            parent_dir: &self.new_project_parent_dir,
            architecture: self.new_project_architecture,
            style_packs: &self.available_style_packs,
            selected_preset_id: &self.new_project_preset_id,
            language: self.new_project_language,
            layout: self.new_project_layout,
            init_git: self.new_project_init_git,
            preview_tree: &self.new_project_preview_tree,
            error: self.new_project_error.as_deref(),
        };

        let this_for_arch = cx.entity();
        let this_for_preset = cx.entity();
        let this_for_lang = cx.entity();
        let this_for_layout = cx.entity();
        let actions = NewProjectActions {
            select_architecture: Box::new(move |arch, _, cx| {
                this_for_arch.update(cx, |shell, cx| {
                    shell.new_project_architecture = arch;
                    shell.new_project_template_id = match arch {
                        folio_authoring::workspace::ProjectArchitecture::Native => {
                            "typst".to_owned()
                        }
                        folio_authoring::workspace::ProjectArchitecture::Dual
                        | folio_authoring::workspace::ProjectArchitecture::Hybrid => {
                            "pandoc-typst".to_owned()
                        }
                    };
                    shell.new_project_error = None;
                    shell.sync_new_project_preview_tree(cx);
                    cx.notify();
                });
            }),
            select_preset: Box::new(move |id, _, cx| {
                this_for_preset.update(cx, |shell, cx| {
                    shell.new_project_preset_id = id;
                    cx.notify();
                });
            }),
            select_language: Box::new(move |lang, _, cx| {
                this_for_lang.update(cx, |shell, cx| {
                    shell.new_project_language = lang;
                    cx.notify();
                });
            }),
            select_layout: Box::new(move |layout, _, cx| {
                this_for_layout.update(cx, |shell, cx| {
                    shell.new_project_layout = layout;
                    shell.sync_new_project_preview_tree(cx);
                    cx.notify();
                });
            }),
            browse: cx.listener(Self::browse_new_project_dir),
            create: cx.listener(Self::create_new_project),
            close: cx.listener(Self::close_new_project_modal),
            key_down: cx.listener(Self::on_new_project_key_down),
            toggle_git: cx.listener(|this, checked: &bool, _, cx| {
                this.new_project_init_git = *checked;
                cx.notify();
            }),
        };

        render_new_project_page(&view_state, &labels, actions, cx).into_any_element()
    }

    pub(crate) fn new_project_preview_labels(
        &self,
    ) -> crate::authoring::new_project_modal::NewProjectPreviewLabels {
        crate::authoring::new_project_modal::NewProjectPreviewLabels {
            front_matter: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_FRONT_MATTER)),
            cover_page: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_COVER_PAGE)),
            chapters_per_file: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_CHAPTERS_PER_FILE)),
            intro: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_INTRO)),
            methods: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_METHODS)),
            markdown_doc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_MARKDOWN_DOC)),
            main_doc: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_MAIN_DOC)),
            centralized_styling: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_CENTRALIZED_STYLING)),
            typst_styles: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_TYPST_STYLES)),
            images_diagrams: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_IMAGES_DIAGRAMS)),
            bibliography: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_BIBLIOGRAPHY)),
            project_settings: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_PROJECT_SETTINGS)),
            typst_chapters: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_TYPST_CHAPTERS)),
            markdown_content: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_MARKDOWN_CONTENT)),
            markdown_entry: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_MARKDOWN_ENTRY)),
            print_edition: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_PRINT_EDITION)),
            typst_entry: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_TYPST_ENTRY)),
            shared_assets: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TREE_SHARED_ASSETS)),
        }
    }

    pub(crate) fn sync_new_project_preview_tree(&mut self, cx: &mut Context<Self>) {
        let preview_labels = self.new_project_preview_labels();
        let items = crate::authoring::new_project_modal::build_new_project_preview_items(
            self.new_project_architecture,
            self.new_project_layout,
            &preview_labels,
        );
        self.new_project_preview_tree.update(cx, |tree_state, cx| {
            tree_state.set_items(items, cx);
        });
    }

    fn render_projects_table(
        &self,
        recents: &[PathBuf],
        empty: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let query = self.home_projects_filter.trim().to_lowercase();
        let filtered_recents: Vec<PathBuf> = recents
            .iter()
            .filter(|p| {
                if query.is_empty() {
                    return true;
                }
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                let title = self
                    .project_snapshots
                    .get(p)
                    .and_then(|s| s.title.as_deref())
                    .map(str::to_lowercase)
                    .unwrap_or_default();
                name.contains(&query)
                    || title.contains(&query)
                    || p.to_string_lossy().to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        let table_header = div()
            .w_full()
            .h_flex()
            .items_center()
            .justify_between()
            .gap_3()
            .pt_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(cx.theme().foreground)
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_ALL_TITLE))),
            )
            .child(
                div().w(px(220.0)).child(
                    Input::new(&self.home_projects_filter_input)
                        .small()
                        .prefix(Icon::new(LucideIcon::Search).xsmall()),
                ),
            );

        let columns_bar = div()
            .w_full()
            .px_3()
            .py_1p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .h_flex()
            .items_center()
            .gap_3()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_COL_NAME))),
            )
            .child(
                div()
                    .w(px(130.0))
                    .flex_shrink_0()
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_COL_FORMAT))),
            )
            .child(
                div()
                    .w(px(64.0))
                    .flex_shrink_0()
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_COL_PAGES))),
            )
            .child(
                div()
                    .w(px(90.0))
                    .flex_shrink_0()
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_COL_MODIFIED))),
            )
            .child(div().w(px(32.0)).flex_shrink_0());

        let empty_msg = if query.is_empty() {
            empty.to_owned()
        } else {
            self.t(
                &LocalizedMessage::new(keys::HOME_PROJECTS_SEARCH_NO_RESULTS)
                    .with_arg("query", self.home_projects_filter.trim().to_owned()),
            )
            .to_string()
        };
        let rows_box = div()
            .w_full()
            .v_flex()
            .child(columns_bar)
            .when(filtered_recents.is_empty(), |el| {
                el.child(
                    div()
                        .p_6()
                        .v_flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .text_center()
                                .text_color(cx.theme().muted_foreground)
                                .child(empty_msg),
                        )
                        .when(!query.is_empty(), |box_el| {
                            box_el.child(
                                div()
                                    .h_flex()
                                    .gap_2()
                                    .child(
                                        Button::new("projects-search-clear")
                                            .outline()
                                            .small()
                                            .label(self.t(&LocalizedMessage::new(
                                                keys::HOME_PROJECTS_SEARCH_CLEAR,
                                            )))
                                            .on_click(cx.listener(|this, _, win, cx| {
                                                this.home_projects_filter.clear();
                                                this.home_projects_filter_input.update(
                                                    cx,
                                                    |state, cx| {
                                                        state.set_value("", win, cx);
                                                    },
                                                );
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("projects-search-open-folder")
                                            .primary()
                                            .small()
                                            .icon(IconName::FolderOpen)
                                            .label(self.t(&LocalizedMessage::new(
                                                keys::HOME_QUICK_OPEN_FOLDER,
                                            )))
                                            .on_click(cx.listener(Self::prompt_open_folder)),
                                    ),
                            )
                        }),
                )
            })
            .children(filtered_recents.into_iter().enumerate().map(|(ix, path)| {
                self.render_home_project_table_row(ix, &path, cx)
            }));

        div().w_full().v_flex().gap_2().child(table_header).child(rows_box)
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
        let recents = self.config.general.recent_workspaces.clone();
        for ws in recents {
            if self.project_snapshots.get(&ws).is_none() {
                let snap = super::snapshots::inspect_project_snapshot_from_disk(&ws);
                self.project_snapshots.upsert(&ws, snap);
            }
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
        let pages_label = snap.and_then(|s| s.page_count).map(|n| {
            self.t(
                &LocalizedMessage::new(keys::HOME_PROJECTS_PAGES_PILL)
                    .with_plural_count(i64::try_from(n).unwrap_or(i64::MAX))
                    .with_arg("count", n.to_string()),
            )
        });
        let diag_count = snap.map_or(0, |s| s.diagnostics_count);
        let diag_label = self.t(
            &LocalizedMessage::new(keys::HOME_PROJECTS_ISSUES_PILL)
                .with_plural_count(i64::try_from(diag_count).unwrap_or(i64::MAX))
                .with_arg("count", diag_count.to_string()),
        );
        let pills = render_snapshot_pills(snap, pages_label, diag_label);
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
                                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_CONTINUE))),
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
                    .label(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_OPEN)))
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.select_home_project(Some(path_open.clone()), cx);
                        this.open_home_project_in_editor(win, cx);
                    })),
            )
    }

    fn render_home_project_table_row(
        &self,
        ix: usize,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let exists = path.exists();
        let (title, format_label, pages_label, modified_label) =
            format_project_row_meta(path, self.project_snapshots.get(path));
        let is_compliant = exists
            && folio_agent::application::migration::inspect_workspace_structure(path)
                .is_folio_compliant;
        let display_path = path.display().to_string();
        let is_selected = self.home_selected_project.as_deref() == Some(path);
        let path_open = path.to_path_buf();
        let path_new = path.to_path_buf();
        let path_locate = path.to_path_buf();
        let path_remove = path.to_path_buf();
        let path_remove_missing = path.to_path_buf();

        ListItem::new(("home-project-row", ix))
            .py_2p5()
            .px_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .selected(is_selected)
            .on_click(cx.listener(move |this, _, win, cx| {
                if path_open.exists() {
                    this.select_home_project(Some(path_open.clone()), cx);
                    this.home_section = HomeSection::Compose;
                    cx.notify();
                } else {
                    this.open_missing_project_dialog(path_open.clone(), win, cx);
                }
            }))
            .child(
                div()
                    .w_full()
                    .h_flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                Icon::new(LucideIcon::FileText)
                                    .small()
                                    .text_color(cx.theme().muted_foreground),
                            )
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
                                                    .text_color(cx.theme().foreground)
                                                    .child(title),
                                            )
                                            .child(if !exists {
                                                Tag::danger().xsmall().outline().child(
                                                    self.t(&LocalizedMessage::new(
                                                        keys::HOME_PROJECTS_ROW_NOT_FOUND,
                                                    )),
                                                )
                                            } else if is_compliant {
                                                Tag::success().xsmall().outline().child(
                                                    self.t(&LocalizedMessage::new(
                                                        keys::HOME_PROJECTS_STATUS_COMPLIANT,
                                                    )),
                                                )
                                            } else {
                                                Tag::warning().xsmall().outline().child(
                                                    self.t(&LocalizedMessage::new(
                                                        keys::HOME_PROJECTS_STATUS_NEEDS_ADAPTATION,
                                                    )),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(display_path),
                                    ),
                            ),
                    )
                    .when(exists, |el| {
                        el.child(
                            div()
                                .w(px(130.0))
                                .flex_shrink_0()
                                .truncate()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format_label),
                        )
                        .child(
                            div()
                                .w(px(64.0))
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(pages_label),
                        )
                        .child(
                            div()
                                .w(px(90.0))
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(modified_label),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .h_flex()
                                .items_center()
                                .gap_1()
                                .child({
                                    let shell_entity = cx.entity();
                                    let open_lbl = self
                                        .t(&LocalizedMessage::new(keys::HOME_PROJECTS_MENU_OPEN));
                                    let reveal_lbl = self
                                        .t(&LocalizedMessage::new(keys::HOME_PROJECTS_MENU_REVEAL));
                                    let remove_lbl = self.t(&LocalizedMessage::new(
                                        keys::HOME_PROJECTS_ROW_REMOVE_RECENT,
                                    ));
                                    let p_open = path_new.clone();
                                    let p_reveal = path_new.clone();
                                    let p_remove = path_remove.clone();

                                    Button::new(("home-proj-row-menu", ix))
                                        .ghost()
                                        .xsmall()
                                        .icon(LucideIcon::Ellipsis)
                                        .dropdown_menu_with_anchor(
                                            Anchor::TopRight,
                                            move |menu, _, _| {
                                                let sh1 = shell_entity.clone();
                                                let sh2 = shell_entity.clone();
                                                let p1 = p_open.clone();
                                                let p2 = p_reveal.clone();
                                                let p3 = p_remove.clone();
                                                menu.item(
                                                    PopupMenuItem::new(open_lbl.clone())
                                                        .icon(IconName::FolderOpen)
                                                        .on_click(move |_, win, cx| {
                                                            sh1.update(cx, |s, cx| {
                                                                s.select_home_project(
                                                                    Some(p1.clone()),
                                                                    cx,
                                                                );
                                                                s.open_home_project_in_editor(
                                                                    win, cx,
                                                                );
                                                            });
                                                        }),
                                                )
                                                .item(
                                                    PopupMenuItem::new(reveal_lbl.clone())
                                                        .icon(LucideIcon::FolderSearch)
                                                        .on_click(move |_, _, _| {
                                                            reveal_path_in_os(&p2);
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    PopupMenuItem::new(remove_lbl.clone())
                                                        .icon(IconName::Close)
                                                        .on_click(move |_, win, cx| {
                                                            sh2.update(cx, |s, cx| {
                                                                s.remove_recent_project(
                                                                    &p3, win, cx,
                                                                );
                                                            });
                                                        }),
                                                )
                                            },
                                        )
                                }),
                        )
                    })
                    .when(!exists, |el| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .h_flex()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    Button::new(("home-proj-row-locate", ix))
                                        .outline()
                                        .xsmall()
                                        .label(self.t(&LocalizedMessage::new(
                                            keys::HOME_PROJECTS_ROW_LOCATE,
                                        )))
                                        .on_click(cx.listener(move |this, _, win, cx| {
                                            cx.stop_propagation();
                                            this.relocate_missing_project(
                                                path_locate.clone(),
                                                win,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    Button::new(("home-proj-row-remove-missing", ix))
                                        .ghost()
                                        .xsmall()
                                        .label(self.t(&LocalizedMessage::new(
                                            keys::HOME_PROJECTS_ROW_REMOVE_RECENT,
                                        )))
                                        .on_click(cx.listener(move |this, _, win, cx| {
                                            cx.stop_propagation();
                                            this.remove_recent_project(
                                                &path_remove_missing,
                                                win,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                    }),
            )
    }

    fn render_projects_empty_guide(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<(&'static str, LucideIcon, MessageKey, MessageKey)> = vec![
            (
                "projects-empty-ask",
                LucideIcon::Sparkles,
                keys::HOME_PROJECTS_EMPTY_ASK_TITLE,
                keys::HOME_PROJECTS_EMPTY_ASK_DESC,
            ),
            (
                "projects-empty-create",
                LucideIcon::FilePlus,
                keys::HOME_PROJECTS_EMPTY_CREATE_TITLE,
                keys::HOME_PROJECTS_EMPTY_CREATE_DESC,
            ),
            (
                "projects-empty-open",
                LucideIcon::FolderOpen,
                keys::HOME_PROJECTS_EMPTY_OPEN_TITLE,
                keys::HOME_PROJECTS_EMPTY_OPEN_DESC,
            ),
            (
                "projects-empty-adapt",
                LucideIcon::FolderSync,
                keys::HOME_PROJECTS_EMPTY_ADAPT_TITLE,
                keys::HOME_PROJECTS_EMPTY_ADAPT_DESC,
            ),
        ];

        div()
            .w_full()
            .v_flex()
            .gap_3()
            .pt_2()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_EMPTY_LEAD))),
            )
            .child(
                div()
                    .w_full()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().secondary.opacity(0.4))
                    .overflow_hidden()
                    .v_flex()
                    .children(rows.into_iter().enumerate().map(
                        |(ix, (id, icon, title_key, desc_key))| {
                            ListItem::new(id)
                                .py_3()
                                .px_4()
                                .when(ix < 3, |el| el.border_b_1().border_color(cx.theme().border))
                                .on_click(cx.listener(move |this, ev, win, cx| {
                                    match ix {
                                        0 => {
                                            this.home_section = HomeSection::Compose;
                                            cx.notify();
                                        }
                                        1 => this.open_new_project_modal(ev, win, cx),
                                        2 => this.prompt_open_folder(ev, win, cx),
                                        _ => this.open_convert_folder_view(cx),
                                    }
                                }))
                                .child(
                                    div()
                                        .w_full()
                                        .h_flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .h_flex()
                                                .items_center()
                                                .gap_3()
                                                .child(
                                                    Icon::new(icon)
                                                        .small()
                                                        .text_color(cx.theme().muted_foreground),
                                                )
                                                .child(
                                                    div()
                                                        .v_flex()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(cx.theme().foreground)
                                                                .child(self.t(&LocalizedMessage::new(
                                                                    title_key,
                                                                ))),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(
                                                                    cx.theme().muted_foreground,
                                                                )
                                                                .child(self.t(&LocalizedMessage::new(
                                                                    desc_key,
                                                                ))),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            Icon::new(IconName::ChevronRight)
                                                .xsmall()
                                                .text_color(cx.theme().muted_foreground),
                                        ),
                                )
                        },
                    )),
            )
    }

    pub(crate) fn remove_recent_project(
        &mut self,
        path: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pos) = self
            .config
            .general
            .recent_workspaces
            .iter()
            .position(|p| p == path)
        else {
            return;
        };
        let removed_path = self.config.general.recent_workspaces.remove(pos);
        if self.home_selected_project.as_deref() == Some(path) {
            self.home_selected_project = None;
        }
        let _ = self.config.save_global();
        cx.notify();

        let name = removed_path
            .file_name()
            .map_or_else(|| removed_path.display().to_string(), |n| n.to_string_lossy().into_owned());
        let title = self.t(
            &LocalizedMessage::new(keys::HOME_PROJECTS_REMOVED_TITLE).with_arg("name", name),
        );
        let desc = self.t(
            &LocalizedMessage::new(keys::HOME_PROJECTS_REMOVED_DESC)
                .with_arg("path", removed_path.display().to_string()),
        );
        let undo_label = self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_REMOVED_UNDO));
        let shell_entity = cx.entity();
        let restore_path = removed_path.clone();

        let notif = Notification::success(desc).title(title).action(move |_, _, cx| {
            let shell = shell_entity.clone();
            let path_to_restore = restore_path.clone();
            let n_entity = cx.entity();
            Button::new("recent-removed-undo")
                .outline()
                .xsmall()
                .label(undo_label.clone())
                .on_click(move |_, _win, cx| {
                    shell.update(cx, |s, cx| {
                        if !s.config.general.recent_workspaces.contains(&path_to_restore) {
                            let idx = pos.min(s.config.general.recent_workspaces.len());
                            s.config
                                .general
                                .recent_workspaces
                                .insert(idx, path_to_restore.clone());
                            let _ = s.config.save_global();
                            cx.notify();
                        }
                    });
                    n_entity.update(cx, |toast, cx| {
                        toast.dismiss(_win, cx);
                    });
                })
        });
        window.push_notification(notif, cx);
    }

    pub(crate) fn relocate_missing_project(
        &mut self,
        old_path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt_title = self.t(&LocalizedMessage::new(keys::HOME_PROJECTS_MISSING_LOCATE_BTN));
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt_title),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(new_path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update_in(cx, |shell, window, cx| {
                if let Some(pos) = shell
                    .config
                    .general
                    .recent_workspaces
                    .iter()
                    .position(|p| p == &old_path)
                {
                    shell.config.general.recent_workspaces[pos] = new_path.clone();
                } else {
                    shell.config.general.record_recent_workspace(&new_path);
                }
                if shell.home_selected_project.as_deref() == Some(old_path.as_path()) {
                    shell.home_selected_project = Some(new_path.clone());
                }
                let _ = shell.config.save_global();
                shell.ensure_home_project_thumbnail(&new_path, cx);
                cx.notify();

                let name = new_path.file_name().map_or_else(
                    || new_path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                let title = shell.t(
                    &LocalizedMessage::new(keys::HOME_PROJECTS_RELOCATED_TITLE)
                        .with_arg("name", name)
                        .with_arg("path", new_path.display().to_string()),
                );
                let desc = shell.t(&LocalizedMessage::new(keys::HOME_PROJECTS_RELOCATED_DESC));
                let open_label =
                    shell.t(&LocalizedMessage::new(keys::HOME_PROJECTS_RELOCATED_OPEN));
                let shell_entity = cx.entity();
                let open_target = new_path.clone();

                let notif = Notification::success(desc).title(title).action(move |_, _, cx| {
                    let shell = shell_entity.clone();
                    let target = open_target.clone();
                    let n_entity = cx.entity();
                    Button::new("recent-relocated-open")
                        .outline()
                        .xsmall()
                        .label(open_label.clone())
                        .on_click(move |_, win, cx| {
                            shell.update(cx, |s, cx| {
                                s.load_workspace(&target, win, cx);
                                s.editor_workspace_mode = true;
                                cx.notify();
                            });
                            n_entity.update(cx, |toast, cx| {
                                toast.dismiss(win, cx);
                            });
                        })
                });
                window.push_notification(notif, cx);
            });
        })
        .detach();
    }

    pub(crate) fn open_missing_project_dialog(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shell_entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let (title, desc, remove_lbl, cancel_lbl, locate_lbl) = {
                let s = shell_entity.read(cx);
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                (
                    s.t(&LocalizedMessage::new(keys::HOME_PROJECTS_MISSING_TITLE)
                        .with_arg("name", name)),
                    s.t(&LocalizedMessage::new(keys::HOME_PROJECTS_MISSING_DESC)
                        .with_arg("path", path.display().to_string())),
                    s.t(&LocalizedMessage::new(keys::HOME_PROJECTS_ROW_REMOVE_RECENT)),
                    s.t(&LocalizedMessage::new(keys::CONVERT_BTN_CANCEL)),
                    s.t(&LocalizedMessage::new(keys::HOME_PROJECTS_MISSING_LOCATE_BTN)),
                )
            };

            let shell_remove = shell_entity.clone();
            let path_remove = path.clone();
            let shell_locate = shell_entity.clone();
            let path_locate = path.clone();

            dialog
                .title(title)
                .w(px(460.0))
                .child(
                    div()
                        .py_1()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(desc),
                )
                .footer(
                    div()
                        .w_full()
                        .h_flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            Button::new("missing-proj-remove")
                                .ghost()
                                .small()
                                .label(remove_lbl)
                                .on_click(move |_, win, cx| {
                                    win.close_dialog(cx);
                                    shell_remove.update(cx, |s, cx| {
                                        s.remove_recent_project(&path_remove, win, cx);
                                    });
                                }),
                        )
                        .child(
                            div()
                                .h_flex()
                                .gap_2()
                                .child(
                                    Button::new("missing-proj-cancel")
                                        .ghost()
                                        .small()
                                        .label(cancel_lbl)
                                        .on_click(|_, win, cx| {
                                            win.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("missing-proj-locate")
                                        .primary()
                                        .small()
                                        .icon(IconName::FolderOpen)
                                        .label(locate_lbl)
                                        .on_click(move |_, win, cx| {
                                            win.close_dialog(cx);
                                            shell_locate.update(cx, |s, cx| {
                                                s.relocate_missing_project(
                                                    path_locate.clone(),
                                                    win,
                                                    cx,
                                                );
                                            });
                                        }),
                                ),
                        ),
                )
        });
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
            .max_w(px(840.0))
            .h_full()
            .min_h_0()
            .v_flex()
            .gap_4()
            .child(render_section_header(title, action, cx))
            .child(
                div()
                    .id("home-agents-scroll")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .v_flex()
                    .gap_6()
                    .child(list)
                    .child(self.render_agent_settings_tabbed(cx)),
            )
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

fn format_project_row_meta(
    path: &std::path::Path,
    snap: Option<&super::snapshots::ProjectSnapshot>,
) -> (String, String, String, String) {
    let folder_name = path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let title = snap
        .and_then(|s| s.title.as_deref())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(&folder_name)
        .to_owned();
    let format_label = match (
        snap.and_then(|s| s.preset.as_deref()),
        snap.and_then(|s| s.language.as_deref()),
    ) {
        (Some(p), Some(l)) => format!("{p}, {l}"),
        (Some(p), None) => p.to_owned(),
        (None, Some(l)) => l.to_owned(),
        (None, None) => "—".to_owned(),
    };
    let pages_label = snap
        .and_then(|s| s.page_count)
        .map_or_else(|| "—".to_owned(), |n| n.to_string());
    let modified_label = snap
        .map(|s| s.updated_epoch_secs)
        .filter(|t| *t > 0)
        .map_or_else(
            || "—".to_owned(),
            folio_agent::infrastructure::threads::format_relative_age,
        );
    (title, format_label, pages_label, modified_label)
}

fn render_snapshot_pills(
    snap: Option<&super::snapshots::ProjectSnapshot>,
    pages_label: Option<SharedString>,
    diag_label: SharedString,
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
    let diag_count = snap.map_or(0, |s| s.diagnostics_count);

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

fn reveal_path_in_os(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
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
