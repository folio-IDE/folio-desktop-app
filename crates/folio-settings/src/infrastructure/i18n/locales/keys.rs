//! Built-in semantic localization keys shared across Folio crates.

use crate::i18n::MessageKey;

/// Application display name.
pub const APP_NAME: MessageKey = MessageKey::from_static("app.name");
/// Diagnostic count summary (pluralized with `count`).
pub const DIAGNOSTICS_SUMMARY: MessageKey = MessageKey::from_static("diagnostics.summary");
/// Broken internal link diagnostic message (`target`).
pub const VALIDATOR_BROKEN_LINK: MessageKey =
    MessageKey::from_static("validator.broken_link.message");
/// Missing asset diagnostic message (`path`).
pub const VALIDATOR_MISSING_ASSET: MessageKey =
    MessageKey::from_static("validator.missing_asset.message");
/// Engine compilation failure message (`engine`, `reason`).
pub const ENGINE_COMPILE_FAILED: MessageKey =
    MessageKey::from_static("engine.compile_failed.message");
/// Sidebar section heading for workspace files.
pub const SHELL_EXPLORER_TITLE: MessageKey = MessageKey::from_static("shell.explorer.title");
/// Sidebar empty state text when no workspace is open.
pub const SHELL_EXPLORER_EMPTY: MessageKey = MessageKey::from_static("shell.explorer.empty");
/// Main empty state headline when no folder is open.
pub const SHELL_EMPTY_TITLE: MessageKey = MessageKey::from_static("shell.empty.title");
/// Main empty state supporting description.
pub const SHELL_EMPTY_DESCRIPTION: MessageKey =
    MessageKey::from_static("shell.empty.description");
/// Primary action to open a workspace folder.
pub const SHELL_ACTION_OPEN_FOLDER: MessageKey =
    MessageKey::from_static("shell.action.open_folder");
/// Tooltip or label for toggling the explorer sidebar.
pub const SHELL_ACTION_TOGGLE_SIDEBAR: MessageKey =
    MessageKey::from_static("shell.action.toggle_sidebar");
/// Tooltip or label for switching between light and dark theme.
pub const SHELL_ACTION_TOGGLE_THEME: MessageKey =
    MessageKey::from_static("shell.action.toggle_theme");
/// Label indicating dark mode action.
pub const SHELL_THEME_DARK: MessageKey = MessageKey::from_static("shell.theme.dark");
/// Label indicating light mode action.
pub const SHELL_THEME_LIGHT: MessageKey = MessageKey::from_static("shell.theme.light");
/// Tooltip or label for switching the interface language.
pub const SHELL_ACTION_SWITCH_LOCALE: MessageKey =
    MessageKey::from_static("shell.action.switch_locale");
/// Status bar label when no repository branch is active.
pub const SHELL_STATUS_NO_BRANCH: MessageKey =
    MessageKey::from_static("shell.status.no_branch");
/// Status bar label when no document is active.
pub const SHELL_STATUS_READY: MessageKey = MessageKey::from_static("shell.status.ready");
/// Sidebar message when a workspace has no supported documentation files.
pub const EXPLORER_NO_DOCUMENTS: MessageKey = MessageKey::from_static("explorer.no_documents");
/// Tooltip or label for saving the active document.
pub const EDITOR_ACTION_SAVE: MessageKey = MessageKey::from_static("editor.action.save");
/// Tooltip for splitting the current editor pane to the right.
pub const EDITOR_ACTION_SPLIT_RIGHT: MessageKey =
    MessageKey::from_static("editor.action.split_right");
/// Tooltip for splitting the current editor pane downward.
pub const EDITOR_ACTION_SPLIT_DOWN: MessageKey =
    MessageKey::from_static("editor.action.split_down");
/// Tooltip for opening a preview tab for the active document.
pub const EDITOR_ACTION_OPEN_PREVIEW_TAB: MessageKey =
    MessageKey::from_static("editor.action.open_preview_tab");
/// Tab label prefix for an independent preview tab (`name`).
pub const PREVIEW_TAB_TITLE: MessageKey = MessageKey::from_static("preview.tab_title");
/// Status indicator when active document has unsaved edits.
pub const EDITOR_UNSAVED: MessageKey = MessageKey::from_static("editor.unsaved");
/// Status indicator when active document is saved.
pub const EDITOR_SAVED: MessageKey = MessageKey::from_static("editor.saved");
/// Placeholder title when a workspace is open but no file tab is active.
pub const EDITOR_NO_FILE_OPEN: MessageKey = MessageKey::from_static("editor.no_file_open");
/// Placeholder description guiding the user to pick a file from the explorer.
pub const EDITOR_SELECT_FILE_HINT: MessageKey =
    MessageKey::from_static("editor.select_file_hint");
/// Error label when saving a document fails (`reason`).
pub const EDITOR_SAVE_FAILED: MessageKey = MessageKey::from_static("editor.save_failed");
/// Header title for the live preview pane.
pub const PREVIEW_TITLE: MessageKey = MessageKey::from_static("preview.title");
/// Tooltip for toggling the live preview pane.
pub const PREVIEW_ACTION_TOGGLE: MessageKey = MessageKey::from_static("preview.action.toggle");
/// Placeholder shown while the active document compiles.
pub const PREVIEW_COMPILING: MessageKey = MessageKey::from_static("preview.compiling");
/// Placeholder shown when no preview pages have been rendered yet.
pub const PREVIEW_EMPTY: MessageKey = MessageKey::from_static("preview.empty");
/// Message shown when no preview engine supports the active format.
pub const PREVIEW_UNSUPPORTED: MessageKey = MessageKey::from_static("preview.unsupported");
/// Header title for the collapsible diagnostics panel.
pub const DIAGNOSTICS_TITLE: MessageKey = MessageKey::from_static("diagnostics.title");
/// Empty state message inside the diagnostics panel.
pub const DIAGNOSTICS_EMPTY: MessageKey = MessageKey::from_static("diagnostics.empty");
/// Tooltip for toggling the diagnostics panel.
pub const DIAGNOSTICS_ACTION_TOGGLE: MessageKey =
    MessageKey::from_static("diagnostics.action.toggle");
/// Placeholder text inside the command palette search input.
pub const COMMAND_PALETTE_PLACEHOLDER: MessageKey =
    MessageKey::from_static("command_palette.placeholder");
/// Tooltip for opening the command palette.
pub const COMMAND_PALETTE_OPEN: MessageKey = MessageKey::from_static("command_palette.open");
/// Message shown when a command palette filter matches nothing.
pub const COMMAND_PALETTE_EMPTY: MessageKey = MessageKey::from_static("command_palette.empty");
/// Sidebar section heading for Git source control.
pub const GIT_TITLE: MessageKey = MessageKey::from_static("git.title");
/// Message shown when a Git repository has no uncommitted changes.
pub const GIT_CLEAN: MessageKey = MessageKey::from_static("git.clean");
/// Tooltip for refreshing Git repository status.
pub const GIT_ACTION_REFRESH: MessageKey = MessageKey::from_static("git.action.refresh");
/// Tooltip for staging a file.
pub const GIT_ACTION_STAGE: MessageKey = MessageKey::from_static("git.action.stage");
/// Tooltip for unstaging a file.
pub const GIT_ACTION_UNSTAGE: MessageKey = MessageKey::from_static("git.action.unstage");
/// Button label for committing staged changes.
pub const GIT_ACTION_COMMIT: MessageKey = MessageKey::from_static("git.action.commit");
/// Tooltip for switching between Explorer and Source Control sidebar views.
pub const GIT_ACTION_TOGGLE_VIEW: MessageKey =
    MessageKey::from_static("git.action.toggle_view");
/// Placeholder for the Git commit message input.
pub const GIT_COMMIT_PLACEHOLDER: MessageKey =
    MessageKey::from_static("git.commit.placeholder");
/// Heading for the staged changes section.
pub const GIT_SECTION_STAGED: MessageKey = MessageKey::from_static("git.section.staged");
/// Heading for the unstaged changes section.
pub const GIT_SECTION_CHANGES: MessageKey = MessageKey::from_static("git.section.changes");
/// Message shown when no diff is available for the selected file.
pub const GIT_DIFF_EMPTY: MessageKey = MessageKey::from_static("git.diff.empty");
/// Settings view title and tooltip.
pub const SETTINGS_TITLE: MessageKey = MessageKey::from_static("settings.title");
/// Settings category: General.
pub const SETTINGS_CAT_GENERAL: MessageKey = MessageKey::from_static("settings.cat.general");
/// Settings category: Editor.
pub const SETTINGS_CAT_EDITOR: MessageKey = MessageKey::from_static("settings.cat.editor");
/// Settings category: Preview.
pub const SETTINGS_CAT_PREVIEW: MessageKey = MessageKey::from_static("settings.cat.preview");
/// Settings category: Analyzer.
pub const SETTINGS_CAT_ANALYZER: MessageKey = MessageKey::from_static("settings.cat.analyzer");
/// Settings category: Git.
pub const SETTINGS_CAT_GIT: MessageKey = MessageKey::from_static("settings.cat.git");
/// Setting label: soft wrap.
pub const SETTINGS_EDITOR_SOFT_WRAP: MessageKey =
    MessageKey::from_static("settings.editor.soft_wrap");
/// Setting label: auto save.
pub const SETTINGS_EDITOR_AUTO_SAVE: MessageKey =
    MessageKey::from_static("settings.editor.auto_save");
/// Setting option: auto save off.
pub const SETTINGS_EDITOR_AUTO_SAVE_OFF: MessageKey =
    MessageKey::from_static("settings.editor.auto_save.off");
/// Setting option: auto save after delay.
pub const SETTINGS_EDITOR_AUTO_SAVE_AFTER_DELAY: MessageKey =
    MessageKey::from_static("settings.editor.auto_save.after_delay");
/// Setting option: auto save on focus change.
pub const SETTINGS_EDITOR_AUTO_SAVE_ON_FOCUS_CHANGE: MessageKey =
    MessageKey::from_static("settings.editor.auto_save.on_focus_change");
/// Setting option: auto save on window change.
pub const SETTINGS_EDITOR_AUTO_SAVE_ON_WINDOW_CHANGE: MessageKey =
    MessageKey::from_static("settings.editor.auto_save.on_window_change");
/// Setting label: auto save delay.
pub const SETTINGS_EDITOR_AUTO_SAVE_DELAY: MessageKey =
    MessageKey::from_static("settings.editor.auto_save_delay");
/// Setting label: preview open by default.
pub const SETTINGS_PREVIEW_OPEN_DEFAULT: MessageKey =
    MessageKey::from_static("settings.preview.open_default");
/// Setting label: preview auto compile.
pub const SETTINGS_PREVIEW_AUTO_COMPILE: MessageKey =
    MessageKey::from_static("settings.preview.auto_compile");
/// Setting label: analyzer broken link rule.
pub const SETTINGS_ANALYZER_BROKEN_LINK: MessageKey =
    MessageKey::from_static("settings.analyzer.broken_link");
/// Setting label: analyzer missing asset rule.
pub const SETTINGS_ANALYZER_MISSING_ASSET: MessageKey =
    MessageKey::from_static("settings.analyzer.missing_asset");
/// Setting label: git badges in file tree.
pub const SETTINGS_GIT_TREE_BADGES: MessageKey =
    MessageKey::from_static("settings.git.tree_badges");
/// Setting label: git auto refresh on save.
pub const SETTINGS_GIT_AUTO_REFRESH: MessageKey =
    MessageKey::from_static("settings.git.auto_refresh");
/// Settings category label: Terminal.
pub const SETTINGS_CAT_TERMINAL: MessageKey = MessageKey::from_static("settings.cat.terminal");
/// Setting label: preview synchronized scroll.
pub const SETTINGS_PREVIEW_SYNC_SCROLL: MessageKey =
    MessageKey::from_static("settings.preview.sync_scroll");
/// Setting label: render raw `{=typst}` blocks inside Markdown.
pub const SETTINGS_PREVIEW_TYPST_BLOCKS: MessageKey =
    MessageKey::from_static("settings.preview.typst_blocks");
/// Setting label: render raw `{=html}` blocks inside Markdown.
pub const SETTINGS_PREVIEW_HTML_BLOCKS: MessageKey =
    MessageKey::from_static("settings.preview.html_blocks");
/// Setting label: download remote images in Markdown preview.
pub const SETTINGS_PREVIEW_REMOTE_IMAGES: MessageKey =
    MessageKey::from_static("settings.preview.remote_images");
/// Setting label: strip Pandoc image attributes in Markdown preview.
pub const SETTINGS_PREVIEW_STRIP_PANDOC_ATTRS: MessageKey =
    MessageKey::from_static("settings.preview.strip_pandoc_attrs");
/// Setting label: preview placement mode (follow focus vs independent tabs).
pub const SETTINGS_PREVIEW_MODE: MessageKey = MessageKey::from_static("settings.preview.mode");
/// Setting option: preview follows the focused pane.
pub const SETTINGS_PREVIEW_MODE_FOLLOW_FOCUS: MessageKey =
    MessageKey::from_static("settings.preview.mode_follow_focus");
/// Setting option: preview opens as independent draggable tabs.
pub const SETTINGS_PREVIEW_MODE_INDEPENDENT_TABS: MessageKey =
    MessageKey::from_static("settings.preview.mode_independent_tabs");
/// Setting label: preview debounce interval in milliseconds.
pub const SETTINGS_PREVIEW_DEBOUNCE: MessageKey =
    MessageKey::from_static("settings.preview.debounce");
/// Setting label: analyzer format mismatch rule.
pub const SETTINGS_ANALYZER_FORMAT_MISMATCH: MessageKey =
    MessageKey::from_static("settings.analyzer.format_mismatch");
/// Setting label: analyzer unclosed block rule.
pub const SETTINGS_ANALYZER_UNCLOSED_BLOCK: MessageKey =
    MessageKey::from_static("settings.analyzer.unclosed_block");
/// Setting label: analyzer non-portable path rule.
pub const SETTINGS_ANALYZER_NON_PORTABLE_PATH: MessageKey =
    MessageKey::from_static("settings.analyzer.non_portable_path");
/// Setting label: fetch remote Git author avatars.
pub const SETTINGS_GIT_REMOTE_AVATARS: MessageKey =
    MessageKey::from_static("settings.git.remote_avatars");
/// Setting label: default Git diff layout mode.
pub const SETTINGS_GIT_DEFAULT_DIFF_MODE: MessageKey =
    MessageKey::from_static("settings.git.default_diff_mode");
/// Setting label: large diff auto-parse threshold in KB.
pub const SETTINGS_GIT_LARGE_PATCH_LIMIT: MessageKey =
    MessageKey::from_static("settings.git.large_patch_limit");
/// Setting label: terminal max output lines per command.
pub const SETTINGS_TERMINAL_MAX_LINES: MessageKey =
    MessageKey::from_static("settings.terminal.max_lines");
/// Setting label: terminal max history entries.
pub const SETTINGS_TERMINAL_MAX_ENTRIES: MessageKey =
    MessageKey::from_static("settings.terminal.max_entries");
/// App menu item: open global TOML settings file.
pub const MENU_OPEN_SETTINGS_FILE: MessageKey =
    MessageKey::from_static("menu.open_settings_file");
/// App menu item: quit the application.
pub const MENU_QUIT: MessageKey = MessageKey::from_static("menu.quit");
/// Action / modal title: create a new Docs-as-Code project.
pub const PROJECT_NEW_TITLE: MessageKey = MessageKey::from_static("project.new.title");
/// Field label: project folder name.
pub const PROJECT_NEW_NAME: MessageKey = MessageKey::from_static("project.new.name");
/// Placeholder inside the project name input.
pub const PROJECT_NEW_NAME_PLACEHOLDER: MessageKey =
    MessageKey::from_static("project.new.name_placeholder");
/// Field label: destination parent directory.
pub const PROJECT_NEW_LOCATION: MessageKey = MessageKey::from_static("project.new.location");
/// Button label: browse for destination directory.
pub const PROJECT_NEW_BROWSE: MessageKey = MessageKey::from_static("project.new.browse");
/// Section label: template cards grid.
pub const PROJECT_NEW_TEMPLATE: MessageKey = MessageKey::from_static("project.new.template");
/// Section label: live preview tree box.
pub const PROJECT_NEW_PREVIEW: MessageKey = MessageKey::from_static("project.new.preview");
/// Switch label: run `git init` in the new project.
pub const PROJECT_NEW_INIT_GIT: MessageKey = MessageKey::from_static("project.new.init_git");
/// Primary submit button: create the project.
pub const PROJECT_NEW_CREATE: MessageKey = MessageKey::from_static("project.new.create");
/// Cancel button inside the New Project modal.
pub const PROJECT_NEW_CANCEL: MessageKey = MessageKey::from_static("project.new.cancel");
/// Source control tab label: Changes.
pub const GIT_TAB_CHANGES: MessageKey = MessageKey::from_static("git.tab.changes");
/// Source control tab label: Commit History (commits only).
pub const GIT_TAB_HISTORY: MessageKey = MessageKey::from_static("git.tab.history");
/// Source control tab label: Branch Graph / Tree.
pub const GIT_TAB_GRAPH: MessageKey = MessageKey::from_static("git.tab.graph");
/// Empty state shown when the repository has no commits yet.
pub const GIT_HISTORY_EMPTY: MessageKey = MessageKey::from_static("git.history.empty");
/// Label above the changed files list inside Commit Detail.
pub const GIT_COMMIT_FILES: MessageKey = MessageKey::from_static("git.commit.files");
/// Button label showing all changed files in a commit diff.
pub const GIT_COMMIT_ALL_FILES: MessageKey = MessageKey::from_static("git.commit.all_files");
/// Tooltip for copying the full commit hash.
pub const GIT_COMMIT_COPY_HASH: MessageKey = MessageKey::from_static("git.commit.copy_hash");
/// Diff viewer mode toggle label: Unified.
pub const GIT_DIFF_MODE_UNIFIED: MessageKey = MessageKey::from_static("git.diff.mode.unified");
/// Diff viewer mode toggle label: Split.
pub const GIT_DIFF_MODE_SPLIT: MessageKey = MessageKey::from_static("git.diff.mode.split");
/// Status message while a commit diff is loading in the background.
pub const GIT_DIFF_LOADING: MessageKey = MessageKey::from_static("git.diff.loading");
/// Warning shown when a patch exceeds the auto-parse size limit.
pub const GIT_DIFF_LARGE_WARNING: MessageKey =
    MessageKey::from_static("git.diff.large_warning");
/// Button label allowing the user to load a skipped large diff.
pub const GIT_DIFF_LOAD_ANYWAY: MessageKey = MessageKey::from_static("git.diff.load_anyway");
/// Integrated terminal panel title.
pub const TERMINAL_TITLE: MessageKey = MessageKey::from_static("terminal.title");
/// Placeholder inside the terminal command input.
pub const TERMINAL_PLACEHOLDER: MessageKey = MessageKey::from_static("terminal.placeholder");
/// Action tooltip to toggle the integrated terminal panel.
pub const TERMINAL_ACTION_TOGGLE: MessageKey =
    MessageKey::from_static("terminal.action.toggle");
/// Action tooltip to clear terminal output.
pub const TERMINAL_ACTION_CLEAR: MessageKey = MessageKey::from_static("terminal.action.clear");
/// Action tooltip to stop a running command.
pub const TERMINAL_ACTION_STOP: MessageKey = MessageKey::from_static("terminal.action.stop");
/// Empty state hint when no commands have been run yet.
pub const TERMINAL_EMPTY: MessageKey = MessageKey::from_static("terminal.empty");
/// Status label while a command is executing.
pub const TERMINAL_RUNNING: MessageKey = MessageKey::from_static("terminal.running");
/// Diagnostic warning when Typst directives appear raw inside a Markdown file.
pub const VALIDATOR_TYPST_IN_MARKDOWN: MessageKey =
    MessageKey::from_static("validator.typst_in_markdown");
/// Diagnostic warning when Markdown syntax appears inside a Typst file.
pub const VALIDATOR_MARKDOWN_IN_TYPST: MessageKey =
    MessageKey::from_static("validator.markdown_in_typst");
/// Diagnostic warning when a raw fence or centered HTML block is unclosed.
pub const VALIDATOR_UNCLOSED_BLOCK: MessageKey =
    MessageKey::from_static("validator.unclosed_block");
/// Diagnostic warning when a path uses non-portable backslashes.
pub const VALIDATOR_NON_PORTABLE_PATH: MessageKey =
    MessageKey::from_static("validator.non_portable_path");
/// Placeholder inside the branch switcher search input.
pub const GIT_BRANCH_PLACEHOLDER: MessageKey =
    MessageKey::from_static("git.branch.placeholder");
/// Action label to create and switch to a new branch (`name`).
pub const GIT_BRANCH_CREATE: MessageKey = MessageKey::from_static("git.branch.create");
/// Empty state when no local branches match the filter.
pub const GIT_BRANCH_EMPTY: MessageKey = MessageKey::from_static("git.branch.empty");
/// Tooltip for the clickable branch indicator in the status bar.
pub const GIT_BRANCH_SWITCH: MessageKey = MessageKey::from_static("git.branch.switch");
/// Sidebar heading for project-wide text search.
pub const SEARCH_TITLE: MessageKey = MessageKey::from_static("search.title");
/// Placeholder inside the project search input.
pub const SEARCH_PLACEHOLDER: MessageKey = MessageKey::from_static("search.placeholder");
/// Prompt shown before the user enters a search query.
pub const SEARCH_EMPTY: MessageKey = MessageKey::from_static("search.empty");
/// Message shown when a search query matches no lines.
pub const SEARCH_NO_RESULTS: MessageKey = MessageKey::from_static("search.no_results");
/// Placeholder inside the compact in-file find bar.
pub const EDITOR_FIND_PLACEHOLDER: MessageKey =
    MessageKey::from_static("editor.find.placeholder");
/// Tooltip for opening the in-file find bar in the editor header.
pub const EDITOR_FIND_TOOLTIP: MessageKey = MessageKey::from_static("editor.find.tooltip");
/// Label describing unstaged working-tree diff header.
pub const GIT_DIFF_WORKING_TREE: MessageKey = MessageKey::from_static("git.diff.working_tree");
/// Label describing staged index diff header.
pub const GIT_DIFF_STAGED: MessageKey = MessageKey::from_static("git.diff.staged");
/// Title for the PDF Studio / multi-file PDF export view.
pub const PDF_STUDIO_TITLE: MessageKey = MessageKey::from_static("pdf.studio.title");
/// Action label to open PDF Studio from menus or command palette.
pub const PDF_ACTION_OPEN: MessageKey = MessageKey::from_static("pdf.action.open");
/// Button label to export the compiled PDF file.
pub const PDF_ACTION_EXPORT: MessageKey = MessageKey::from_static("pdf.action.export");
/// Section heading for ordered input files.
pub const PDF_FILES_HEADING: MessageKey = MessageKey::from_static("pdf.files.heading");
/// Section heading for paper and layout options.
pub const PDF_LAYOUT_HEADING: MessageKey = MessageKey::from_static("pdf.layout.heading");
/// Option label: paper size.
pub const PDF_OPTION_PAPER: MessageKey = MessageKey::from_static("pdf.option.paper");
/// Option label: page orientation.
pub const PDF_OPTION_ORIENTATION: MessageKey =
    MessageKey::from_static("pdf.option.orientation");
/// Option label: page margins.
pub const PDF_OPTION_MARGINS: MessageKey = MessageKey::from_static("pdf.option.margins");
/// Option label: page break between files.
pub const PDF_OPTION_PAGE_BREAK: MessageKey = MessageKey::from_static("pdf.option.page_break");
/// Option label: footer page numbers.
pub const PDF_OPTION_PAGE_NUMBERS: MessageKey =
    MessageKey::from_static("pdf.option.page_numbers");
/// Option label: automatic table of contents.
pub const PDF_OPTION_TOC: MessageKey = MessageKey::from_static("pdf.option.toc");
/// Empty state when no files are selected for PDF export.
pub const PDF_EMPTY_SELECTION: MessageKey = MessageKey::from_static("pdf.empty_selection");
/// Page counter label (`current` / `total`).
pub const PDF_PAGE_COUNTER: MessageKey = MessageKey::from_static("pdf.page_counter");
/// Status message after successful PDF export (`path`).
pub const PDF_EXPORT_SUCCESS: MessageKey = MessageKey::from_static("pdf.export_success");
/// Option label: font family.
pub const PDF_OPTION_FONT_FAMILY: MessageKey =
    MessageKey::from_static("pdf.option.font_family");
/// Option label: font size.
pub const PDF_OPTION_FONT_SIZE: MessageKey = MessageKey::from_static("pdf.option.font_size");
/// Setting label: live preview font family.
pub const SETTINGS_PREVIEW_FONT_FAMILY: MessageKey =
    MessageKey::from_static("settings.preview.font_family");
/// Setting label: live preview font size.
pub const SETTINGS_PREVIEW_FONT_SIZE: MessageKey =
    MessageKey::from_static("settings.preview.font_size");
/// Font option label for using the default font.
pub const FONT_DEFAULT_OPTION: MessageKey = MessageKey::from_static("font.default_option");
/// Label for the active PDF engine selector.
pub const PDF_ENGINE_LABEL: MessageKey = MessageKey::from_static("pdf.engine.label");
/// Guidance shown when workspace has no `.typ` files for Typst PDF compilation.
pub const PDF_NO_TYPST_FILES: MessageKey = MessageKey::from_static("pdf.no_typst_files");
/// Action button to scaffold a starter `main.typ` file.
pub const PDF_ACTION_CREATE_MAIN_TYP: MessageKey =
    MessageKey::from_static("pdf.action.create_main_typ");
/// Collapsible section title: Page setup.
pub const PDF_SECTION_PAGE: MessageKey = MessageKey::from_static("pdf.section.page");
/// Collapsible section title: Typography.
pub const PDF_SECTION_TYPOGRAPHY: MessageKey =
    MessageKey::from_static("pdf.section.typography");
/// Collapsible section title: Colors.
pub const PDF_SECTION_COLORS: MessageKey = MessageKey::from_static("pdf.section.colors");
/// Collapsible section title: Design & blocks.
pub const PDF_SECTION_DESIGN: MessageKey = MessageKey::from_static("pdf.section.design");
/// Option label: paragraph line leading.
pub const PDF_OPTION_LEADING: MessageKey = MessageKey::from_static("pdf.option.leading");
/// Option label: justify paragraphs.
pub const PDF_OPTION_JUSTIFY: MessageKey = MessageKey::from_static("pdf.option.justify");
/// Option label: accent color.
pub const PDF_OPTION_ACCENT_COLOR: MessageKey =
    MessageKey::from_static("pdf.option.accent_color");
/// Option label: body text color.
pub const PDF_OPTION_TEXT_COLOR: MessageKey = MessageKey::from_static("pdf.option.text_color");
/// Option label: heading visual preset.
pub const PDF_OPTION_HEADING_STYLE: MessageKey =
    MessageKey::from_static("pdf.option.heading_style");
/// Option label: callout/box visual preset.
pub const PDF_OPTION_CALLOUT_STYLE: MessageKey =
    MessageKey::from_static("pdf.option.callout_style");
/// Option label: running header.
pub const PDF_OPTION_HEADER: MessageKey = MessageKey::from_static("pdf.option.header");
/// Color popover section: Swatches.
pub const PDF_COLOR_SWATCHES: MessageKey = MessageKey::from_static("pdf.color.swatches");
/// Agent panel title.
pub const AGENT_PANEL_TITLE: MessageKey = MessageKey::from_static("agent.panel.title");
/// Agent new thread button.
pub const AGENT_NEW_THREAD: MessageKey = MessageKey::from_static("agent.new_thread");
/// Agent prompt placeholder.
pub const AGENT_PROMPT_PLACEHOLDER: MessageKey =
    MessageKey::from_static("agent.prompt.placeholder");
/// Agent send button.
pub const AGENT_SEND: MessageKey = MessageKey::from_static("agent.send");
/// Agent restore checkpoint button.
pub const AGENT_RESTORE_CHECKPOINT: MessageKey =
    MessageKey::from_static("agent.restore_checkpoint");
/// Non-compliant project banner message.
pub const AGENT_MIGRATION_BANNER: MessageKey =
    MessageKey::from_static("agent.migration.banner");
/// Non-compliant project banner CTA button.
pub const AGENT_MIGRATION_CTA: MessageKey = MessageKey::from_static("agent.migration.cta");
/// Settings category: Agent.
pub const SETTINGS_CAT_AGENT: MessageKey = MessageKey::from_static("settings.cat.agent");
/// Settings label: Agent provider.
pub const SETTINGS_AGENT_PROVIDER: MessageKey =
    MessageKey::from_static("settings.agent.provider");
/// Setting label: AI edit prediction.
pub const SETTINGS_EDITOR_EDIT_PREDICTION: MessageKey =
    MessageKey::from_static("settings.editor.edit_prediction");
/// Setting label: edit prediction provider.
pub const SETTINGS_EDITOR_EDIT_PREDICTION_PROVIDER: MessageKey =
    MessageKey::from_static("settings.editor.edit_prediction_provider");
/// Setting label: edit prediction delay.
pub const SETTINGS_EDITOR_EDIT_PREDICTION_DELAY: MessageKey =
    MessageKey::from_static("settings.editor.edit_prediction_delay");
/// Onboarding splash status message.
pub const ONBOARDING_SPLASH_PREPARING: MessageKey =
    MessageKey::from_static("onboarding.splash.preparing");
/// Onboarding brand header title.
pub const ONBOARDING_WELCOME_TITLE: MessageKey =
    MessageKey::from_static("onboarding.welcome.title");
/// Onboarding brand header subtitle.
pub const ONBOARDING_WELCOME_SUBTITLE: MessageKey =
    MessageKey::from_static("onboarding.welcome.subtitle");
/// Onboarding skip button label.
pub const ONBOARDING_SKIP: MessageKey = MessageKey::from_static("onboarding.skip");
/// Onboarding step counter (`Step {current} of {total}`).
pub const ONBOARDING_STEP_COUNTER: MessageKey =
    MessageKey::from_static("onboarding.step_counter");
/// Onboarding back button.
pub const ONBOARDING_BACK: MessageKey = MessageKey::from_static("onboarding.back");
/// Onboarding next button.
pub const ONBOARDING_NEXT: MessageKey = MessageKey::from_static("onboarding.next");
/// Onboarding finish button.
pub const ONBOARDING_FINISH: MessageKey = MessageKey::from_static("onboarding.finish");
/// Onboarding step 1 title.
pub const ONBOARDING_STEP1_TITLE: MessageKey = MessageKey::from_static("onboarding.step1.title");
/// Onboarding step 1 subtitle.
pub const ONBOARDING_STEP1_SUBTITLE: MessageKey =
    MessageKey::from_static("onboarding.step1.subtitle");
/// Onboarding step 2 title.
pub const ONBOARDING_STEP2_TITLE: MessageKey = MessageKey::from_static("onboarding.step2.title");
/// Onboarding step 2 subtitle.
pub const ONBOARDING_STEP2_SUBTITLE: MessageKey =
    MessageKey::from_static("onboarding.step2.subtitle");
/// Onboarding step 3 title.
pub const ONBOARDING_STEP3_TITLE: MessageKey = MessageKey::from_static("onboarding.step3.title");
/// Onboarding step 3 subtitle.
pub const ONBOARDING_STEP3_SUBTITLE: MessageKey =
    MessageKey::from_static("onboarding.step3.subtitle");
/// Onboarding step 4 title.
pub const ONBOARDING_STEP4_TITLE: MessageKey = MessageKey::from_static("onboarding.step4.title");
/// Onboarding step 4 subtitle.
pub const ONBOARDING_STEP4_SUBTITLE: MessageKey =
    MessageKey::from_static("onboarding.step4.subtitle");
/// Onboarding language section header.
pub const ONBOARDING_SECTION_LANGUAGE: MessageKey =
    MessageKey::from_static("onboarding.section.language");
/// Onboarding interface language row label.
pub const ONBOARDING_LANG_LABEL: MessageKey = MessageKey::from_static("onboarding.lang.label");
/// Onboarding interface language row description.
pub const ONBOARDING_LANG_DESC: MessageKey = MessageKey::from_static("onboarding.lang.desc");
/// Onboarding appearance section header.
pub const ONBOARDING_SECTION_APPEARANCE: MessageKey =
    MessageKey::from_static("onboarding.section.appearance");
/// Onboarding theme mode row label.
pub const ONBOARDING_THEME_MODE_LABEL: MessageKey =
    MessageKey::from_static("onboarding.theme_mode.label");
/// Onboarding theme mode row description.
pub const ONBOARDING_THEME_MODE_DESC: MessageKey =
    MessageKey::from_static("onboarding.theme_mode.desc");
/// Onboarding dark theme button label.
pub const ONBOARDING_THEME_DARK: MessageKey = MessageKey::from_static("onboarding.theme.dark");
/// Onboarding light theme button label.
pub const ONBOARDING_THEME_LIGHT: MessageKey = MessageKey::from_static("onboarding.theme.light");
/// Onboarding theme catalog section header.
pub const ONBOARDING_SECTION_THEME_CATALOG: MessageKey =
    MessageKey::from_static("onboarding.section.theme_catalog");
/// Onboarding document engines section header.
pub const ONBOARDING_SECTION_ENGINES: MessageKey =
    MessageKey::from_static("onboarding.section.engines");
/// Onboarding document engines section description.
pub const ONBOARDING_ENGINES_DESC: MessageKey =
    MessageKey::from_static("onboarding.engines.desc");
/// Onboarding editing assistance section header.
pub const ONBOARDING_SECTION_ASSISTANCE: MessageKey =
    MessageKey::from_static("onboarding.section.assistance");
/// Onboarding edit prediction toggle label.
pub const ONBOARDING_PRED_LABEL: MessageKey = MessageKey::from_static("onboarding.pred.label");
/// Onboarding edit prediction toggle description.
pub const ONBOARDING_PRED_DESC: MessageKey = MessageKey::from_static("onboarding.pred.desc");
/// Onboarding auto-save toggle label.
pub const ONBOARDING_AUTOSAVE_LABEL: MessageKey =
    MessageKey::from_static("onboarding.autosave.label");
/// Onboarding auto-save toggle description.
pub const ONBOARDING_AUTOSAVE_DESC: MessageKey =
    MessageKey::from_static("onboarding.autosave.desc");
/// Onboarding ACP registry section header.
pub const ONBOARDING_SECTION_ACP: MessageKey = MessageKey::from_static("onboarding.section.acp");
/// Onboarding toggle active label.
pub const ONBOARDING_TOGGLE_ON: MessageKey = MessageKey::from_static("onboarding.toggle.on");
/// Onboarding toggle inactive label.
pub const ONBOARDING_TOGGLE_OFF: MessageKey = MessageKey::from_static("onboarding.toggle.off");
/// Onboarding start step section header.
pub const ONBOARDING_SECTION_READY: MessageKey =
    MessageKey::from_static("onboarding.section.ready");
/// Onboarding summary stat: language.
pub const ONBOARDING_STAT_LANGUAGE: MessageKey =
    MessageKey::from_static("onboarding.stat.language");
/// Onboarding summary stat: theme.
pub const ONBOARDING_STAT_THEME: MessageKey = MessageKey::from_static("onboarding.stat.theme");
/// Onboarding summary stat: engines.
pub const ONBOARDING_STAT_ENGINES: MessageKey =
    MessageKey::from_static("onboarding.stat.engines");
/// Onboarding summary stat: ACP agents.
pub const ONBOARDING_STAT_ACP: MessageKey = MessageKey::from_static("onboarding.stat.acp");
/// Onboarding quick-start new project card title.
pub const ONBOARDING_NEW_PROJECT_TITLE: MessageKey =
    MessageKey::from_static("onboarding.new_project.title");
/// Onboarding quick-start new project card description.
pub const ONBOARDING_NEW_PROJECT_DESC: MessageKey =
    MessageKey::from_static("onboarding.new_project.desc");
/// Onboarding quick-start open folder card title.
pub const ONBOARDING_OPEN_FOLDER_TITLE: MessageKey =
    MessageKey::from_static("onboarding.open_folder.title");
/// Onboarding quick-start open folder card description.
pub const ONBOARDING_OPEN_FOLDER_DESC: MessageKey =
    MessageKey::from_static("onboarding.open_folder.desc");
/// Home sidebar navigation: Home.
pub const HOME_NAV_HOME: MessageKey = MessageKey::from_static("home.nav.home");
/// Home sidebar navigation: Projects.
pub const HOME_NAV_PROJECTS: MessageKey = MessageKey::from_static("home.nav.projects");
/// Home sidebar navigation: Styles.
pub const HOME_NAV_STYLES: MessageKey = MessageKey::from_static("home.nav.styles");
/// Home sidebar navigation: Agents and models.
pub const HOME_NAV_AGENTS: MessageKey = MessageKey::from_static("home.nav.agents");
/// Home sidebar footer: What's new.
pub const HOME_NAV_WHATS_NEW: MessageKey = MessageKey::from_static("home.nav.whats_new");
/// Home sidebar footer: Settings.
pub const HOME_NAV_SETTINGS: MessageKey = MessageKey::from_static("home.nav.settings");
/// Home hero heading.
pub const HOME_HERO_TITLE: MessageKey = MessageKey::from_static("home.hero.title");
/// Home hero subtitle.
pub const HOME_HERO_SUBTITLE: MessageKey = MessageKey::from_static("home.hero.subtitle");
/// Home composer placeholder.
pub const HOME_COMPOSER_PLACEHOLDER: MessageKey =
    MessageKey::from_static("home.composer.placeholder");
/// Home quick action: open folder title.
pub const HOME_QUICK_OPEN_FOLDER: MessageKey =
    MessageKey::from_static("home.quick.open_folder");
/// Home quick action: open folder description.
pub const HOME_QUICK_OPEN_FOLDER_DESC: MessageKey =
    MessageKey::from_static("home.quick.open_folder.desc");
/// Home quick action: new custom project title.
pub const HOME_QUICK_NEW_PROJECT: MessageKey =
    MessageKey::from_static("home.quick.new_project");
/// Home quick action: new custom project description.
pub const HOME_QUICK_NEW_PROJECT_DESC: MessageKey =
    MessageKey::from_static("home.quick.new_project.desc");
/// Home footer trust note about bundled Typst.
pub const HOME_TYPST_INCLUDED: MessageKey = MessageKey::from_static("home.typst_included");
/// Home projects list empty hint.
pub const HOME_PROJECTS_EMPTY: MessageKey = MessageKey::from_static("home.projects.empty");
/// Home featured project card eyebrow label.
pub const HOME_PROJECTS_CONTINUE: MessageKey =
    MessageKey::from_static("home.projects.continue_label");
/// Home featured project card Open button.
pub const HOME_PROJECTS_OPEN: MessageKey = MessageKey::from_static("home.projects.open_btn");
/// Home all-projects table heading.
pub const HOME_PROJECTS_ALL_TITLE: MessageKey =
    MessageKey::from_static("home.projects.all_title");
/// Home projects table column: Name.
pub const HOME_PROJECTS_COL_NAME: MessageKey =
    MessageKey::from_static("home.projects.col_name");
/// Home projects table column: Format.
pub const HOME_PROJECTS_COL_FORMAT: MessageKey =
    MessageKey::from_static("home.projects.col_format");
/// Home projects table column: Pages.
pub const HOME_PROJECTS_COL_PAGES: MessageKey =
    MessageKey::from_static("home.projects.col_pages");
/// Home projects table column: Modified.
pub const HOME_PROJECTS_COL_MODIFIED: MessageKey =
    MessageKey::from_static("home.projects.col_modified");
/// Home project pages pill (pluralized with `count`).
pub const HOME_PROJECTS_PAGES_PILL: MessageKey =
    MessageKey::from_static("home.projects.pages_pill");
/// Home project issues pill (pluralized with `count`).
pub const HOME_PROJECTS_ISSUES_PILL: MessageKey =
    MessageKey::from_static("home.projects.issues_pill");
/// New project page subtitle.
pub const PROJECT_NEW_SUBTITLE: MessageKey = MessageKey::from_static("project.new.subtitle");
/// New project format section label.
pub const PROJECT_NEW_FORMAT_LABEL: MessageKey =
    MessageKey::from_static("project.new.format_label");
/// New project style pack label.
pub const PROJECT_NEW_STYLE_PACK_LABEL: MessageKey =
    MessageKey::from_static("project.new.style_pack_label");
/// New project language label.
pub const PROJECT_NEW_LANGUAGE_LABEL: MessageKey =
    MessageKey::from_static("project.new.language_label");
/// New project structure label.
pub const PROJECT_NEW_STRUCTURE_LABEL: MessageKey =
    MessageKey::from_static("project.new.structure_label");
/// New project Git init description.
pub const PROJECT_NEW_GIT_DESC: MessageKey = MessageKey::from_static("project.new.git_desc");
/// New project preview footer hint.
pub const PROJECT_NEW_PREVIEW_HINT: MessageKey =
    MessageKey::from_static("project.new.preview_hint");
/// New project architecture option: Hybrid title.
pub const PROJECT_NEW_ARCH_HYBRID_TITLE: MessageKey =
    MessageKey::from_static("project.new.arch.hybrid.title");
/// New project architecture option: Hybrid description.
pub const PROJECT_NEW_ARCH_HYBRID_DESC: MessageKey =
    MessageKey::from_static("project.new.arch.hybrid.desc");
/// New project architecture option: Native Typst title.
pub const PROJECT_NEW_ARCH_NATIVE_TITLE: MessageKey =
    MessageKey::from_static("project.new.arch.native.title");
/// New project architecture option: Native Typst description.
pub const PROJECT_NEW_ARCH_NATIVE_DESC: MessageKey =
    MessageKey::from_static("project.new.arch.native.desc");
/// New project architecture option: Dual title.
pub const PROJECT_NEW_ARCH_DUAL_TITLE: MessageKey =
    MessageKey::from_static("project.new.arch.dual.title");
/// New project architecture option: Dual description.
pub const PROJECT_NEW_ARCH_DUAL_DESC: MessageKey =
    MessageKey::from_static("project.new.arch.dual.desc");
/// New project layout option: Academic description.
pub const PROJECT_NEW_LAYOUT_ACADEMIC_DESC: MessageKey =
    MessageKey::from_static("project.new.layout.academic.desc");
/// New project layout option: Simple description.
pub const PROJECT_NEW_LAYOUT_SIMPLE_DESC: MessageKey =
    MessageKey::from_static("project.new.layout.simple.desc");
/// New project preview tree: front-matter description.
pub const PROJECT_NEW_TREE_FRONT_MATTER: MessageKey =
    MessageKey::from_static("project.new.tree.front_matter");
/// New project preview tree: cover page description.
pub const PROJECT_NEW_TREE_COVER_PAGE: MessageKey =
    MessageKey::from_static("project.new.tree.cover_page");
/// New project preview tree: one file per chapter description.
pub const PROJECT_NEW_TREE_CHAPTERS_PER_FILE: MessageKey =
    MessageKey::from_static("project.new.tree.chapters_per_file");
/// New project preview tree: introduction description.
pub const PROJECT_NEW_TREE_INTRO: MessageKey = MessageKey::from_static("project.new.tree.intro");
/// New project preview tree: methods description.
pub const PROJECT_NEW_TREE_METHODS: MessageKey =
    MessageKey::from_static("project.new.tree.methods");
/// New project preview tree: Markdown document description.
pub const PROJECT_NEW_TREE_MARKDOWN_DOC: MessageKey =
    MessageKey::from_static("project.new.tree.markdown_doc");
/// New project preview tree: main document description.
pub const PROJECT_NEW_TREE_MAIN_DOC: MessageKey =
    MessageKey::from_static("project.new.tree.main_doc");
/// New project preview tree: centralized styling description.
pub const PROJECT_NEW_TREE_CENTRALIZED_STYLING: MessageKey =
    MessageKey::from_static("project.new.tree.centralized_styling");
/// New project preview tree: Typst styles description.
pub const PROJECT_NEW_TREE_TYPST_STYLES: MessageKey =
    MessageKey::from_static("project.new.tree.typst_styles");
/// New project preview tree: images and diagrams description.
pub const PROJECT_NEW_TREE_IMAGES_DIAGRAMS: MessageKey =
    MessageKey::from_static("project.new.tree.images_diagrams");
/// New project preview tree: bibliography description.
pub const PROJECT_NEW_TREE_BIBLIOGRAPHY: MessageKey =
    MessageKey::from_static("project.new.tree.bibliography");
/// New project preview tree: project settings description.
pub const PROJECT_NEW_TREE_PROJECT_SETTINGS: MessageKey =
    MessageKey::from_static("project.new.tree.project_settings");
/// New project preview tree: Typst chapters description.
pub const PROJECT_NEW_TREE_TYPST_CHAPTERS: MessageKey =
    MessageKey::from_static("project.new.tree.typst_chapters");
/// New project preview tree: Markdown content description.
pub const PROJECT_NEW_TREE_MARKDOWN_CONTENT: MessageKey =
    MessageKey::from_static("project.new.tree.markdown_content");
/// New project preview tree: Markdown entry description.
pub const PROJECT_NEW_TREE_MARKDOWN_ENTRY: MessageKey =
    MessageKey::from_static("project.new.tree.markdown_entry");
/// New project preview tree: print edition in Typst description.
pub const PROJECT_NEW_TREE_PRINT_EDITION: MessageKey =
    MessageKey::from_static("project.new.tree.print_edition");
/// New project preview tree: Typst entry description.
pub const PROJECT_NEW_TREE_TYPST_ENTRY: MessageKey =
    MessageKey::from_static("project.new.tree.typst_entry");
/// New project preview tree: shared assets description.
pub const PROJECT_NEW_TREE_SHARED_ASSETS: MessageKey =
    MessageKey::from_static("project.new.tree.shared_assets");
/// IDE sidebar nav: Document.
pub const IDE_NAV_DOCUMENT: MessageKey = MessageKey::from_static("ide.nav.document");
/// IDE sidebar nav: Bibliography.
pub const IDE_NAV_BIBLIOGRAPHY: MessageKey = MessageKey::from_static("ide.nav.bibliography");
/// IDE sidebar nav: Assets/Resources.
pub const IDE_NAV_ASSETS: MessageKey = MessageKey::from_static("ide.nav.assets");
/// IDE sidebar nav: Diagrams.
pub const IDE_NAV_DIAGRAMS: MessageKey = MessageKey::from_static("ide.nav.diagrams");
/// IDE sidebar nav: Style.
pub const IDE_NAV_STYLE: MessageKey = MessageKey::from_static("ide.nav.style");
/// IDE sidebar nav: Project settings.
pub const IDE_NAV_PROJECT_SETTINGS: MessageKey =
    MessageKey::from_static("ide.nav.project_settings");
/// IDE sidebar section: Structure.
pub const IDE_SIDEBAR_STRUCTURE: MessageKey = MessageKey::from_static("ide.sidebar.structure");
/// IDE sidebar footer: Issues.
pub const IDE_SIDEBAR_ISSUES: MessageKey = MessageKey::from_static("ide.sidebar.issues");
/// IDE sidebar footer: Agent.
pub const IDE_SIDEBAR_AGENT: MessageKey = MessageKey::from_static("ide.sidebar.agent");
/// IDE sidebar footer: App settings.
pub const IDE_SIDEBAR_SETTINGS: MessageKey = MessageKey::from_static("ide.sidebar.settings");
/// IDE topbar: Export button.
pub const IDE_ACTION_EXPORT: MessageKey = MessageKey::from_static("ide.action.export");
/// IDE preview scope: Chapter.
pub const IDE_PREVIEW_SCOPE_CHAPTER: MessageKey =
    MessageKey::from_static("ide.preview.scope_chapter");
/// IDE preview scope: Document.
pub const IDE_PREVIEW_SCOPE_DOCUMENT: MessageKey =
    MessageKey::from_static("ide.preview.scope_document");
/// IDE preview page counter (`current`, `total`).
pub const IDE_PREVIEW_PAGE_OF: MessageKey = MessageKey::from_static("ide.preview.page_of");
/// IDE status bar cursor position (`line`, `col`).
pub const IDE_STATUS_CURSOR: MessageKey = MessageKey::from_static("ide.status.cursor");
/// IDE status bar preview up to date (`ms`).
pub const IDE_STATUS_PREVIEW_OK: MessageKey = MessageKey::from_static("ide.status.preview_ok");
/// IDE status bar preview compiling.
pub const IDE_STATUS_PREVIEW_COMPILING: MessageKey =
    MessageKey::from_static("ide.status.preview_compiling");
/// IDE status bar issues count (pluralized with `count`).
pub const IDE_STATUS_ISSUES: MessageKey = MessageKey::from_static("ide.status.issues");
/// IDE status bar pages count (pluralized with `count`).
pub const IDE_STATUS_PAGES: MessageKey = MessageKey::from_static("ide.status.pages");
/// IDE status bar chapters count (pluralized with `count`).
pub const IDE_STATUS_CHAPTERS: MessageKey = MessageKey::from_static("ide.status.chapters");
/// IDE status bar words count (pluralized with `count`).
pub const IDE_STATUS_WORDS: MessageKey = MessageKey::from_static("ide.status.words");
/// IDE Document Viewer rail tab: Pages.
pub const IDE_VIEWER_TAB_PAGES: MessageKey = MessageKey::from_static("ide.viewer.tab_pages");
/// IDE Document Viewer rail tab: Outline/Index.
pub const IDE_VIEWER_TAB_OUTLINE: MessageKey = MessageKey::from_static("ide.viewer.tab_outline");
/// IDE Document Viewer empty outline hint.
pub const IDE_VIEWER_OUTLINE_EMPTY: MessageKey =
    MessageKey::from_static("ide.viewer.outline_empty");
/// IDE Assets Catalog: search placeholder.
pub const IDE_ASSETS_SEARCH: MessageKey = MessageKey::from_static("ide.assets.search");
/// IDE Assets Catalog: filter All.
pub const IDE_ASSETS_FILTER_ALL: MessageKey = MessageKey::from_static("ide.assets.filter_all");
/// IDE Assets Catalog: filter Raster.
pub const IDE_ASSETS_FILTER_RASTER: MessageKey =
    MessageKey::from_static("ide.assets.filter_raster");
/// IDE Assets Catalog: filter Vector.
pub const IDE_ASSETS_FILTER_VECTOR: MessageKey =
    MessageKey::from_static("ide.assets.filter_vector");
/// IDE Assets Catalog: empty state.
pub const IDE_ASSETS_EMPTY: MessageKey = MessageKey::from_static("ide.assets.empty");
/// IDE Assets Catalog: copy relative path tooltip/label.
pub const IDE_ASSETS_COPY_PATH: MessageKey = MessageKey::from_static("ide.assets.copy_path");
/// IDE Diagrams Studio: render button label.
pub const IDE_DIAGRAMS_RENDER: MessageKey = MessageKey::from_static("ide.diagrams.render");
/// IDE Diagrams Studio: rendering status label.
pub const IDE_DIAGRAMS_RENDERING: MessageKey =
    MessageKey::from_static("ide.diagrams.rendering");
/// IDE Diagrams Studio: save to assets button label.
pub const IDE_DIAGRAMS_SAVE_ASSET: MessageKey =
    MessageKey::from_static("ide.diagrams.save_asset");
/// IDE Diagrams Studio: copy snippet button label.
pub const IDE_DIAGRAMS_COPY_SNIPPET: MessageKey =
    MessageKey::from_static("ide.diagrams.copy_snippet");
/// IDE Diagrams Studio: copy diagram source code button label.
pub const IDE_DIAGRAMS_COPY_CODE: MessageKey =
    MessageKey::from_static("ide.diagrams.copy_code");
/// IDE Diagrams Studio: empty preview hint.
pub const IDE_DIAGRAMS_EMPTY_PREVIEW: MessageKey =
    MessageKey::from_static("ide.diagrams.empty_preview");
/// IDE Diagrams Studio: saved confirmation (`path`).
pub const IDE_DIAGRAMS_SAVED_NOTE: MessageKey =
    MessageKey::from_static("ide.diagrams.saved_note");
/// IDE Diagrams Studio: create missing `assets/diagrams/` folder button label.
pub const IDE_DIAGRAMS_CREATE_DIR: MessageKey =
    MessageKey::from_static("ide.diagrams.create_dir");
/// IDE Diagrams Studio: missing `assets/diagrams/` folder prompt.
pub const IDE_DIAGRAMS_MISSING_DIR: MessageKey =
    MessageKey::from_static("ide.diagrams.missing_dir");
/// IDE Diagrams Studio: open draw.io tooltip/recommendation.
pub const IDE_DIAGRAMS_DRAWIO_TIP: MessageKey =
    MessageKey::from_static("ide.diagrams.drawio_tip");
/// IDE Diagrams Studio: right-pane live preview tab label.
pub const IDE_DIAGRAMS_TAB_PREVIEW: MessageKey =
    MessageKey::from_static("ide.diagrams.tab_preview");
/// IDE Diagrams Studio: right-pane saved diagrams folder tab label.
pub const IDE_DIAGRAMS_TAB_SAVED: MessageKey =
    MessageKey::from_static("ide.diagrams.tab_saved");
/// Project Settings: Files and order heading.
pub const PROJ_FILES_HEADING: MessageKey =
    MessageKey::from_static("project_settings.files.heading");
/// Project Settings: Files and order subtitle.
pub const PROJ_FILES_SUBTITLE: MessageKey =
    MessageKey::from_static("project_settings.files.subtitle");
/// Project Settings: Add file button label.
pub const PROJ_FILES_ADD_FILE: MessageKey =
    MessageKey::from_static("project_settings.files.add_file");
/// Project Settings: Pending reorder default title.
pub const PROJ_FILES_PENDING_TITLE: MessageKey =
    MessageKey::from_static("project_settings.files.pending_title");
/// Project Settings: Pending reorder before-target title (`moved`, `target`).
pub const PROJ_FILES_PENDING_BEFORE: MessageKey =
    MessageKey::from_static("project_settings.files.pending_before");
/// Project Settings: Pending reorder subtitle.
pub const PROJ_FILES_PENDING_SUBTITLE: MessageKey =
    MessageKey::from_static("project_settings.files.pending_subtitle");
/// Project Settings: Apply order button label.
pub const PROJ_FILES_APPLY_ORDER: MessageKey =
    MessageKey::from_static("project_settings.files.apply_order");
/// Project Settings: Cancel order button label.
pub const PROJ_FILES_CANCEL: MessageKey =
    MessageKey::from_static("project_settings.files.cancel");
/// Project Settings: Files count (`count`).
pub const PROJ_FILES_COUNT: MessageKey =
    MessageKey::from_static("project_settings.files.count");
/// Project Settings: Order badge (`pos`).
pub const PROJ_FILES_POS: MessageKey =
    MessageKey::from_static("project_settings.files.pos");
/// Project Settings: Applied order notification subtitle.
pub const PROJ_FILES_APPLIED_SUBTITLE: MessageKey =
    MessageKey::from_static("project_settings.files.applied_subtitle");
/// Project Settings: Undo order action label.
pub const PROJ_FILES_UNDO: MessageKey =
    MessageKey::from_static("project_settings.files.undo");
/// Project Settings: Manual order card title.
pub const PROJ_FILES_MANUAL_ORDER_TITLE: MessageKey =
    MessageKey::from_static("project_settings.files.manual_order_title");
/// Project Settings: Manual order card description.
pub const PROJ_FILES_MANUAL_ORDER_DESC: MessageKey =
    MessageKey::from_static("project_settings.files.manual_order_desc");
/// Project Settings: Reset to alphabetical order button label.
pub const PROJ_FILES_RESET_ALPHA: MessageKey =
    MessageKey::from_static("project_settings.files.reset_alpha");
/// Project Settings: Duplicate number warning title (`num`).
pub const PROJ_FILES_DUP_TITLE: MessageKey =
    MessageKey::from_static("project_settings.files.dup_title");
/// Project Settings: Duplicate number warning description (`first`, `second`).
pub const PROJ_FILES_DUP_DESC: MessageKey =
    MessageKey::from_static("project_settings.files.dup_desc");
/// Project Settings: View order action button label.
pub const PROJ_FILES_VIEW_ORDER: MessageKey =
    MessageKey::from_static("project_settings.files.view_order");
/// Project Settings: Git uncommitted order change title.
pub const PROJ_FILES_GIT_ORDER_TITLE: MessageKey =
    MessageKey::from_static("project_settings.files.git_order_title");
/// Project Settings: Git uncommitted order change description.
pub const PROJ_FILES_GIT_ORDER_DESC: MessageKey =
    MessageKey::from_static("project_settings.files.git_order_desc");
/// Explorer: new file added to end of folder when manual order is active (`name`, `folder`).
pub const EXPLORER_MANUAL_ORDER_ADDED_TITLE: MessageKey =
    MessageKey::from_static("explorer.manual_order_added_title");
/// Explorer: description for new file added under manual order.
pub const EXPLORER_MANUAL_ORDER_ADDED_DESC: MessageKey =
    MessageKey::from_static("explorer.manual_order_added_desc");
/// Explorer: duplicate name warning title.
pub const EXPLORER_DUPLICATE_NAME_TITLE: MessageKey =
    MessageKey::from_static("explorer.duplicate_name_title");
/// Explorer: duplicate name warning description (`name`).
pub const EXPLORER_DUPLICATE_NAME_DESC: MessageKey =
    MessageKey::from_static("explorer.duplicate_name_desc");
/// Explorer: confirm delete file prompt (`name`).
pub const EXPLORER_DELETE_FILE_MSG: MessageKey =
    MessageKey::from_static("explorer.delete_file_msg");
/// Explorer: confirm delete folder prompt (`name`, `count`).
pub const EXPLORER_DELETE_FOLDER_MSG: MessageKey =
    MessageKey::from_static("explorer.delete_folder_msg");
/// Explorer: don't ask again checkbox label for delete confirmation.
pub const EXPLORER_DELETE_SKIP_CONFIRM: MessageKey =
    MessageKey::from_static("explorer.delete_skip_confirm");
/// Explorer: delete confirmation button label.
pub const EXPLORER_DELETE_BTN: MessageKey =
    MessageKey::from_static("explorer.delete_btn");
/// Explorer: cancel button label.
pub const EXPLORER_CANCEL_BTN: MessageKey =
    MessageKey::from_static("explorer.cancel_btn");
/// Explorer: deleted notification title (`name`).
pub const EXPLORER_DELETED_TITLE: MessageKey =
    MessageKey::from_static("explorer.deleted_title");
/// Explorer: deleted notification description.
pub const EXPLORER_DELETED_DESC: MessageKey =
    MessageKey::from_static("explorer.deleted_desc");
/// Explorer: undo delete button label.
pub const EXPLORER_UNDO_DELETE: MessageKey =
    MessageKey::from_static("explorer.undo_delete");

/// Home Projects: import/convert folder button.
pub const HOME_PROJECTS_IMPORT_FOLDER: MessageKey =
    MessageKey::from_static("home.projects.import_folder");
/// Home Projects: compliant badge.
pub const HOME_PROJECTS_STATUS_COMPLIANT: MessageKey =
    MessageKey::from_static("home.projects.status.compliant");
/// Home Projects: non-compliant badge.
pub const HOME_PROJECTS_STATUS_NEEDS_ADAPTATION: MessageKey =
    MessageKey::from_static("home.projects.status.needs_adaptation");
/// Home Projects: subtitle under heading.
pub const HOME_PROJECTS_SUBTITLE: MessageKey =
    MessageKey::from_static("home.projects.subtitle");
/// Home Projects empty state: lead text.
pub const HOME_PROJECTS_EMPTY_LEAD: MessageKey =
    MessageKey::from_static("home.projects.empty.lead");
/// Home Projects empty state: ask for document title.
pub const HOME_PROJECTS_EMPTY_ASK_TITLE: MessageKey =
    MessageKey::from_static("home.projects.empty.ask_title");
/// Home Projects empty state: ask for document subtitle.
pub const HOME_PROJECTS_EMPTY_ASK_DESC: MessageKey =
    MessageKey::from_static("home.projects.empty.ask_desc");
/// Home Projects empty state: create project title.
pub const HOME_PROJECTS_EMPTY_CREATE_TITLE: MessageKey =
    MessageKey::from_static("home.projects.empty.create_title");
/// Home Projects empty state: create project subtitle.
pub const HOME_PROJECTS_EMPTY_CREATE_DESC: MessageKey =
    MessageKey::from_static("home.projects.empty.create_desc");
/// Home Projects empty state: open project title.
pub const HOME_PROJECTS_EMPTY_OPEN_TITLE: MessageKey =
    MessageKey::from_static("home.projects.empty.open_title");
/// Home Projects empty state: open project subtitle.
pub const HOME_PROJECTS_EMPTY_OPEN_DESC: MessageKey =
    MessageKey::from_static("home.projects.empty.open_desc");
/// Home Projects empty state: adapt folder title.
pub const HOME_PROJECTS_EMPTY_ADAPT_TITLE: MessageKey =
    MessageKey::from_static("home.projects.empty.adapt_title");
/// Home Projects empty state: adapt folder subtitle.
pub const HOME_PROJECTS_EMPTY_ADAPT_DESC: MessageKey =
    MessageKey::from_static("home.projects.empty.adapt_desc");
/// Home Projects row: not found badge.
pub const HOME_PROJECTS_ROW_NOT_FOUND: MessageKey =
    MessageKey::from_static("home.projects.row.not_found");
/// Home Projects row: locate button.
pub const HOME_PROJECTS_ROW_LOCATE: MessageKey =
    MessageKey::from_static("home.projects.row.locate");
/// Home Projects row: remove from recents button.
pub const HOME_PROJECTS_ROW_REMOVE_RECENT: MessageKey =
    MessageKey::from_static("home.projects.row.remove_recent");
/// Missing project dialog: title (`name`).
pub const HOME_PROJECTS_MISSING_TITLE: MessageKey =
    MessageKey::from_static("home.projects.missing.title");
/// Missing project dialog: description (`path`).
pub const HOME_PROJECTS_MISSING_DESC: MessageKey =
    MessageKey::from_static("home.projects.missing.desc");
/// Missing project dialog: locate folder button.
pub const HOME_PROJECTS_MISSING_LOCATE_BTN: MessageKey =
    MessageKey::from_static("home.projects.missing.locate_btn");
/// Recent removed notification: title (`name`).
pub const HOME_PROJECTS_REMOVED_TITLE: MessageKey =
    MessageKey::from_static("home.projects.removed.title");
/// Recent removed notification: description (`path`).
pub const HOME_PROJECTS_REMOVED_DESC: MessageKey =
    MessageKey::from_static("home.projects.removed.desc");
/// Recent removed notification: undo button.
pub const HOME_PROJECTS_REMOVED_UNDO: MessageKey =
    MessageKey::from_static("home.projects.removed.undo");
/// Relocated project notification: title (`name`, `path`).
pub const HOME_PROJECTS_RELOCATED_TITLE: MessageKey =
    MessageKey::from_static("home.projects.relocated.title");
/// Relocated project notification: description.
pub const HOME_PROJECTS_RELOCATED_DESC: MessageKey =
    MessageKey::from_static("home.projects.relocated.desc");
/// Relocated project notification: open project button.
pub const HOME_PROJECTS_RELOCATED_OPEN: MessageKey =
    MessageKey::from_static("home.projects.relocated.open");
/// Home Projects row menu: open project.
pub const HOME_PROJECTS_MENU_OPEN: MessageKey =
    MessageKey::from_static("home.projects.menu.open");
/// Home Projects row menu: show in folder.
pub const HOME_PROJECTS_MENU_REVEAL: MessageKey =
    MessageKey::from_static("home.projects.menu.reveal");
/// Home Projects search empty: no results (`query`).
pub const HOME_PROJECTS_SEARCH_NO_RESULTS: MessageKey =
    MessageKey::from_static("home.projects.search.no_results");
/// Home Projects search empty: clear search button.
pub const HOME_PROJECTS_SEARCH_CLEAR: MessageKey =
    MessageKey::from_static("home.projects.search.clear");
/// Status bar: saving in progress.
pub const EDITOR_STATUS_SAVING: MessageKey = MessageKey::from_static("editor.status.saving");
/// Status bar: external conflict on unsaved file.
pub const EDITOR_STATUS_CONFLICT: MessageKey = MessageKey::from_static("editor.status.conflict");
/// Save error notification: title (`file`).
pub const EDITOR_SAVE_ERROR_TITLE: MessageKey =
    MessageKey::from_static("editor.save_error.title");
/// Save error notification: description (`reason`).
pub const EDITOR_SAVE_ERROR_DESC: MessageKey = MessageKey::from_static("editor.save_error.desc");
/// Save error notification: retry button.
pub const EDITOR_SAVE_ERROR_RETRY: MessageKey =
    MessageKey::from_static("editor.save_error.retry");
/// Save error notification: save a copy button.
pub const EDITOR_SAVE_ERROR_SAVE_COPY: MessageKey =
    MessageKey::from_static("editor.save_error.save_copy");
/// External update notification: title (`file`).
pub const EDITOR_EXTERNAL_UPDATED_TITLE: MessageKey =
    MessageKey::from_static("editor.external_updated.title");
/// External update notification: description.
pub const EDITOR_EXTERNAL_UPDATED_DESC: MessageKey =
    MessageKey::from_static("editor.external_updated.desc");
/// External conflict dialog: title (`file`).
pub const EDITOR_CONFLICT_TITLE: MessageKey = MessageKey::from_static("editor.conflict.title");
/// External conflict dialog: description.
pub const EDITOR_CONFLICT_DESC: MessageKey = MessageKey::from_static("editor.conflict.desc");
/// External conflict dialog: local column title.
pub const EDITOR_CONFLICT_LOCAL_TITLE: MessageKey =
    MessageKey::from_static("editor.conflict.local_title");
/// External conflict dialog: disk column title.
pub const EDITOR_CONFLICT_DISK_TITLE: MessageKey =
    MessageKey::from_static("editor.conflict.disk_title");
/// External conflict dialog: decide later button.
pub const EDITOR_CONFLICT_DECIDE_LATER: MessageKey =
    MessageKey::from_static("editor.conflict.decide_later");
/// External conflict dialog: use file's version button.
pub const EDITOR_CONFLICT_USE_DISK: MessageKey =
    MessageKey::from_static("editor.conflict.use_disk");
/// External conflict dialog: use local version button.
pub const EDITOR_CONFLICT_USE_LOCAL: MessageKey =
    MessageKey::from_static("editor.conflict.use_local");
/// Typst block diagnostic: unclosed delimiter (`delimiter`).
pub const TYPST_BLOCK_UNCLOSED_DELIMITER: MessageKey =
    MessageKey::from_static("typst.block.unclosed_delimiter");
/// Typst block diagnostic: unclosed delimiter hint.
pub const TYPST_BLOCK_UNCLOSED_HINT: MessageKey =
    MessageKey::from_static("typst.block.unclosed_hint");
/// Typst block diagnostic: missing preview package (`package`).
pub const TYPST_BLOCK_MISSING_PKG: MessageKey =
    MessageKey::from_static("typst.block.missing_pkg");
/// Typst block diagnostic: missing tablex package hint.
pub const TYPST_BLOCK_MISSING_TABLEX_HINT: MessageKey =
    MessageKey::from_static("typst.block.missing_tablex_hint");
/// Typst block diagnostic: missing generic package hint.
pub const TYPST_BLOCK_MISSING_PKG_HINT: MessageKey =
    MessageKey::from_static("typst.block.missing_pkg_hint");
/// Typst block diagnostic: unknown field typo (`field`).
pub const TYPST_BLOCK_UNKNOWN_FIELD: MessageKey =
    MessageKey::from_static("typst.block.unknown_field");
/// Typst block diagnostic: unknown field typo hint (`suggestion`).
pub const TYPST_BLOCK_UNKNOWN_FIELD_HINT: MessageKey =
    MessageKey::from_static("typst.block.unknown_field_hint");
/// Typst block diagnostic: compile error (`reason`).
pub const TYPST_BLOCK_COMPILE_ERROR: MessageKey =
    MessageKey::from_static("typst.block.compile_error");
/// Typst block action: see how to write native Typst table.
pub const TYPST_BLOCK_ACTION_SEE_EXAMPLE: MessageKey =
    MessageKey::from_static("typst.block.action.see_example");
/// Typst block action: quick-fix field typo (`suggestion`).
pub const TYPST_BLOCK_ACTION_FIX_FIELD: MessageKey =
    MessageKey::from_static("typst.block.action.fix_field");
/// Typst block action: send diagnostic to active agent.
pub const TYPST_BLOCK_ACTION_SEND_AGENT: MessageKey =
    MessageKey::from_static("typst.block.action.send_agent");
/// Typst block example dialog title.
pub const TYPST_BLOCK_EXAMPLE_TITLE: MessageKey =
    MessageKey::from_static("typst.block.example_title");
/// Convert Folder: breadcrumb.
pub const CONVERT_BREADCRUMB: MessageKey = MessageKey::from_static("convert.breadcrumb");
/// Convert Folder: page title.
pub const CONVERT_TITLE: MessageKey = MessageKey::from_static("convert.title");
/// Convert Folder: page subtitle.
pub const CONVERT_SUBTITLE: MessageKey = MessageKey::from_static("convert.subtitle");
/// Convert Folder: folder label.
pub const CONVERT_FOLDER_LABEL: MessageKey = MessageKey::from_static("convert.folder.label");
/// Convert Folder: no folder placeholder.
pub const CONVERT_FOLDER_NONE: MessageKey = MessageKey::from_static("convert.folder.none");
/// Convert Folder: choose folder button.
pub const CONVERT_FOLDER_CHOOSE: MessageKey = MessageKey::from_static("convert.folder.choose");
/// Convert Folder: compliant badge.
pub const CONVERT_FOLDER_COMPLIANT: MessageKey =
    MessageKey::from_static("convert.folder.compliant");
/// Convert Folder: needs adaptation badge.
pub const CONVERT_FOLDER_NEEDS_ADAPTATION: MessageKey =
    MessageKey::from_static("convert.folder.needs_adaptation");
/// Convert Folder: style section label.
pub const CONVERT_STYLE_LABEL: MessageKey = MessageKey::from_static("convert.style.label");
/// Convert Folder: style metadata (`label`, `paper`, `margin`).
pub const CONVERT_STYLE_META: MessageKey = MessageKey::from_static("convert.style.meta");
/// Convert Folder: folder structure label.
pub const CONVERT_LAYOUT_LABEL: MessageKey = MessageKey::from_static("convert.layout.label");
/// Convert Folder: Academic layout title.
pub const CONVERT_LAYOUT_ACADEMIC: MessageKey =
    MessageKey::from_static("convert.layout.academic");
/// Convert Folder: Academic layout description.
pub const CONVERT_LAYOUT_ACADEMIC_DESC: MessageKey =
    MessageKey::from_static("convert.layout.academic_desc");
/// Convert Folder: Simple layout title.
pub const CONVERT_LAYOUT_SIMPLE: MessageKey = MessageKey::from_static("convert.layout.simple");
/// Convert Folder: Simple layout description.
pub const CONVERT_LAYOUT_SIMPLE_DESC: MessageKey =
    MessageKey::from_static("convert.layout.simple_desc");
/// Home Compose: no project selected label.
pub const HOME_COMPOSE_NO_PROJECT: MessageKey =
    MessageKey::from_static("home.compose.no_project");
/// Home Compose: no git branch label.
pub const HOME_COMPOSE_NO_BRANCH: MessageKey = MessageKey::from_static("home.compose.no_branch");
/// Home Compose: quick adapt non-compliant project button.
pub const HOME_COMPOSE_ADAPT_TO_FOLIO: MessageKey =
    MessageKey::from_static("home.compose.adapt_to_folio");
/// Document Proposal: page title.
pub const PROPOSAL_TITLE: MessageKey = MessageKey::from_static("proposal.title");
/// Document Proposal: page subtitle.
pub const PROPOSAL_SUBTITLE: MessageKey = MessageKey::from_static("proposal.subtitle");
/// Document Proposal: prompt section label.
pub const PROPOSAL_REQUEST_LABEL: MessageKey = MessageKey::from_static("proposal.request.label");
/// Document Proposal: change link/button.
pub const PROPOSAL_CHANGE: MessageKey = MessageKey::from_static("proposal.change");
/// Document Proposal: style label.
pub const PROPOSAL_STYLE_LABEL: MessageKey = MessageKey::from_static("proposal.style.label");
/// Document Proposal: style subtitle (last used).
pub const PROPOSAL_STYLE_LAST_USED: MessageKey =
    MessageKey::from_static("proposal.style.last_used");
/// Document Proposal: style subtitle (detected from request).
pub const PROPOSAL_STYLE_DETECTED: MessageKey =
    MessageKey::from_static("proposal.style.detected");
/// Document Proposal: missing requested style warning (`style`).
pub const PROPOSAL_STYLE_MISSING_ALERT: MessageKey =
    MessageKey::from_static("proposal.style.missing_alert");
/// Document Proposal: language label.
pub const PROPOSAL_LANGUAGE_LABEL: MessageKey =
    MessageKey::from_static("proposal.language.label");
/// Document Proposal: language subtitle (Folio default).
pub const PROPOSAL_LANGUAGE_FOLIO: MessageKey =
    MessageKey::from_static("proposal.language.folio");
/// Document Proposal: language subtitle (detected).
pub const PROPOSAL_LANGUAGE_DETECTED: MessageKey =
    MessageKey::from_static("proposal.language.detected");
/// Document Proposal: name label.
pub const PROPOSAL_NAME_LABEL: MessageKey = MessageKey::from_static("proposal.name.label");
/// Document Proposal: name subtitle.
pub const PROPOSAL_NAME_HINT: MessageKey = MessageKey::from_static("proposal.name.hint");
/// Document Proposal: location label.
pub const PROPOSAL_LOCATION_LABEL: MessageKey =
    MessageKey::from_static("proposal.location.label");
/// Document Proposal: location subtitle.
pub const PROPOSAL_LOCATION_HINT: MessageKey = MessageKey::from_static("proposal.location.hint");
/// Document Proposal: agent will write footer (`agent`).
pub const PROPOSAL_AGENT_FOOTER: MessageKey = MessageKey::from_static("proposal.agent.footer");
/// Document Proposal: no AI connected title.
pub const PROPOSAL_NO_AI_TITLE: MessageKey = MessageKey::from_static("proposal.no_ai.title");
/// Document Proposal: no AI connected description.
pub const PROPOSAL_NO_AI_DESC: MessageKey = MessageKey::from_static("proposal.no_ai.desc");
/// Document Proposal: connect AI button.
pub const PROPOSAL_NO_AI_CONNECT: MessageKey = MessageKey::from_static("proposal.no_ai.connect");
/// Document Proposal: create and write manually button.
pub const PROPOSAL_CREATE_MANUAL: MessageKey = MessageKey::from_static("proposal.create_manual");
/// Document Proposal: create and start button.
pub const PROPOSAL_CREATE_AND_START: MessageKey =
    MessageKey::from_static("proposal.create_and_start");
/// Convert Folder: document language label.
pub const CONVERT_DOC_LANG_LABEL: MessageKey = MessageKey::from_static("convert.doc_lang.label");
/// Convert Folder: Spanish option.
pub const CONVERT_DOC_LANG_ES: MessageKey = MessageKey::from_static("convert.doc_lang.es");
/// Convert Folder: English option.
pub const CONVERT_DOC_LANG_EN: MessageKey = MessageKey::from_static("convert.doc_lang.en");
/// Convert Folder: prompt language label.
pub const CONVERT_PROMPT_LANG_LABEL: MessageKey =
    MessageKey::from_static("convert.prompt_lang.label");
/// Convert Folder: offline guide title.
pub const CONVERT_OFFLINE_TITLE: MessageKey = MessageKey::from_static("convert.offline.title");
/// Convert Folder: offline guide description.
pub const CONVERT_OFFLINE_DESC: MessageKey = MessageKey::from_static("convert.offline.desc");
/// Convert Folder: open prepared project button.
pub const CONVERT_OFFLINE_OPEN_PROJECT: MessageKey =
    MessageKey::from_static("convert.offline.open_project");
/// Convert Folder: cancel button.
pub const CONVERT_BTN_CANCEL: MessageKey = MessageKey::from_static("convert.btn.cancel");
/// Convert Folder: prepare without agent button.
pub const CONVERT_BTN_PREPARE_OFFLINE: MessageKey =
    MessageKey::from_static("convert.btn.prepare_offline");
/// Convert Folder: delegate to agent button.
pub const CONVERT_BTN_DELEGATE_AGENT: MessageKey =
    MessageKey::from_static("convert.btn.delegate_agent");
/// Convert Folder: scan summary title.
pub const CONVERT_SCAN_TITLE: MessageKey = MessageKey::from_static("convert.scan.title");
/// Convert Folder: scan summary file count (`count`).
pub const CONVERT_SCAN_FILES_COUNT: MessageKey =
    MessageKey::from_static("convert.scan.files_count");
/// Convert Folder: empty folder message.
pub const CONVERT_SCAN_EMPTY: MessageKey = MessageKey::from_static("convert.scan.empty");
/// Convert Folder: pick folder hint.
pub const CONVERT_SCAN_PICK_HINT: MessageKey = MessageKey::from_static("convert.scan.pick_hint");
/// Convert Folder: markdown word count (`count`).
pub const CONVERT_SCAN_WORDS: MessageKey = MessageKey::from_static("convert.scan.words");
/// Convert Folder: image folder count (`count`).
pub const CONVERT_SCAN_IMAGES: MessageKey = MessageKey::from_static("convert.scan.images");
/// Convert Folder: unsupported file tag.
pub const CONVERT_SCAN_NOT_CONVERTED: MessageKey =
    MessageKey::from_static("convert.scan.not_converted");
/// Convert Folder: unsupported docs alert title.
pub const CONVERT_UNSUPPORTED_TITLE: MessageKey =
    MessageKey::from_static("convert.unsupported.title");
/// Convert Folder: unsupported docs alert description (`count`).
pub const CONVERT_UNSUPPORTED_DESC: MessageKey =
    MessageKey::from_static("convert.unsupported.desc");
/// Migration banner: recent adaptation review prompt.
pub const AGENT_MIGRATION_RECENT_READY: MessageKey =
    MessageKey::from_static("agent.migration.recent_ready");
/// Migration banner: review changes button.
pub const AGENT_MIGRATION_REVIEW_CHANGES: MessageKey =
    MessageKey::from_static("agent.migration.review_changes");
/// Migration banner: undo button.
pub const AGENT_MIGRATION_UNDO: MessageKey = MessageKey::from_static("agent.migration.undo");
/// Migration review dialog: undo all button.
pub const AGENT_MIGRATION_UNDO_ALL: MessageKey =
    MessageKey::from_static("agent.migration.undo_all");
/// Migration review dialog: title.
pub const AGENT_MIGRATION_REVIEW_TITLE: MessageKey =
    MessageKey::from_static("agent.migration.review.title");
/// Migration review dialog: empty diff message.
pub const AGENT_MIGRATION_REVIEW_EMPTY: MessageKey =
    MessageKey::from_static("agent.migration.review.empty");
/// Migration review dialog: moved/renamed tag.
pub const AGENT_MIGRATION_REVIEW_MOVED: MessageKey =
    MessageKey::from_static("agent.migration.review.moved");
/// Migration review dialog: created tag.
pub const AGENT_MIGRATION_REVIEW_CREATED: MessageKey =
    MessageKey::from_static("agent.migration.review.created");
/// Migration review dialog: modified tag.
pub const AGENT_MIGRATION_REVIEW_MODIFIED: MessageKey =
    MessageKey::from_static("agent.migration.review.modified");
/// Migration review dialog: deleted tag.
pub const AGENT_MIGRATION_REVIEW_DELETED: MessageKey =
    MessageKey::from_static("agent.migration.review.deleted");
/// Migration review dialog: close button.
pub const AGENT_MIGRATION_REVIEW_CLOSE: MessageKey =
    MessageKey::from_static("agent.migration.review.close");
