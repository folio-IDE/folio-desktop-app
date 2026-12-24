use super::super::*;
use folio_authoring::workspace::ProjectArchitecture;

impl FolioShell {
    pub(super) fn render_new_project_modal_overlay(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        self.new_project_open.then(|| {
            let name_value = self.new_project_name_input.read(cx).value().to_string();
            let labels = NewProjectLabels {
                title: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_TITLE)),
                name_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_NAME)),
                location_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_LOCATION)),
                browse_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_BROWSE)),
                preview_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_PREVIEW)),
                init_git_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_INIT_GIT)),
                create_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_CREATE)),
                cancel_label: self.t(&LocalizedMessage::new(keys::PROJECT_NEW_CANCEL)),
            };

            let view_state = NewProjectViewState {
                name_input: &self.new_project_name_input,
                name_value: &name_value,
                parent_dir: &self.new_project_parent_dir,
                selected_template_id: &self.new_project_template_id,
                architecture: self.new_project_architecture,
                style_packs: &self.available_style_packs,
                selected_preset_id: &self.new_project_preset_id,
                language: self.new_project_language,
                layout: self.new_project_layout,
                init_git: self.new_project_init_git,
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
                            ProjectArchitecture::Native => "typst".to_owned(),
                            ProjectArchitecture::Dual | ProjectArchitecture::Hybrid => {
                                "pandoc-typst".to_owned()
                            }
                        };
                        shell.new_project_error = None;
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

            render_new_project_modal(&self.template_registry, &view_state, &labels, actions, cx)
                .into_any_element()
        })
    }
}
