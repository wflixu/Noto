//! 执行菜单里选中的命令。

use noto_editor::panes::Axis;

use super::*;

impl App {
    /// 处理菜单中选中的命令 `command`：作用于弹出菜单时记录的目标。
    pub(in crate::app) fn run_menu_command(&mut self, command: MenuCommand) {
        let Some(menu) = self.overlays.context_menu.take() else {
            return;
        };
        // 弹出菜单的按钮在菜单关掉以后放开。
        self.overlays.menu_button = None;

        // 菜单中灰显的项本来点不到，这里再校验一次（例如菜单打开期间按了它的快捷键）。
        if !MenuEntry::offers(&menu.entries, command) {
            return;
        }

        match menu.target {
            MenuTarget::Tree(path) => self.run_tree_command(command, path),
            MenuTarget::Tab(id) => self.run_tab_command(command, id),
            MenuTarget::Editor(id) => self.run_editor_command(command, id),
            MenuTarget::Picture => {
                if command == MenuCommand::CopyImage {
                    self.copy_shown_picture();
                }
            }
            MenuTarget::Markdown(link) => match command {
                MenuCommand::CopyLinkText => {
                    if let Some(link) = link {
                        self.set_clipboard(link.text.to_string(), false);
                    }
                }
                MenuCommand::CopyLinkUrl => {
                    if let Some(url) = link.and_then(|link| link.url) {
                        self.set_clipboard(url, false);
                    }
                }
                MenuCommand::Cut => self.copy(true),
                MenuCommand::Copy => self.copy(false),
                MenuCommand::Paste => self.paste(),
                MenuCommand::SelectAll if self.markdown_live() => {
                    self.run(noto_editor::Command::SelectAll);
                }
                MenuCommand::SelectAll => self.markdown_select_all(),
                MenuCommand::RevealSource => self.reveal_markdown_source(),
                MenuCommand::TextWidth(i) => {
                    if let Some(&width) = noto_config::TextWidth::ALL.get(i) {
                        self.set_text_width(width);
                    }
                }
                MenuCommand::MarkdownLineNumbers => {
                    self.settings_toggle(crate::layout::Setting::MarkdownLineNumbers);
                }
                MenuCommand::Table(op) => {
                    self.live_table_tool(op);
                }
                MenuCommand::ImageWidth(percent) => self.resize_image_to(percent),
                MenuCommand::PastePlain => self.paste_plain(),
                MenuCommand::OpenImage => {
                    if let Some(path) = self.preview.markdown.menu_picture.take() {
                        self.open_path(&path);
                    }
                }
                MenuCommand::CopyImage => {
                    if let Some(path) = self.preview.markdown.menu_picture.take() {
                        self.copy_image_file(path);
                    }
                }
                _ => {}
            },
            // 块把手菜单里的各项：作用于被点击把手的那个单元。
            MenuTarget::MarkdownBlock(element, stamp) => {
                super::block::run(self, command, element, stamp)
            }
            MenuTarget::AuxTab(tab) => match command {
                MenuCommand::MoveAuxTabs(right) => self.move_aux_tab(tab, right),
                MenuCommand::MoveOutline(position) => self.set_outline_position(position),
                _ => {}
            },
            MenuTarget::OutlineHeader => {
                if let MenuCommand::MoveOutline(position) = command {
                    self.set_outline_position(position);
                }
            }
            MenuTarget::Recent(path, folder) => match command {
                MenuCommand::OpenRecentEntry(new_window) => {
                    self.close_picker();
                    if folder {
                        self.open_recent_folder(&path, new_window);
                    } else {
                        self.open_recent_file(&path, new_window);
                    }
                }
                MenuCommand::RenameRecent => {
                    self.close_picker();
                    self.ask_rename_recent(path);
                }
                MenuCommand::RemoveRecentEntry => self.remove_recent(path, folder),
                MenuCommand::Reveal => self.reveal_in_file_manager(&path),
                MenuCommand::CopyPath => self.copy_path(&path, false),
                _ => {}
            },
            MenuTarget::Project => match command {
                MenuCommand::RemoveRecentFolder(i) => {
                    if let Some(path) = menu.recent.get(i) {
                        self.remove_recent(path.clone(), true);
                    }
                }
                MenuCommand::ClearRecent => self.ask_clear_recent(),
                MenuCommand::OpenRecent(i) | MenuCommand::OpenRecentInNewWindow(i) => {
                    if let Some(path) = menu.recent.get(i) {
                        self.open_recent_folder(
                            path,
                            matches!(command, MenuCommand::OpenRecentInNewWindow(_)),
                        );
                    }
                }
                MenuCommand::NewWindow => self.new_window(None),
                MenuCommand::MoreRecent => self.open_recent_folders(),
                MenuCommand::OpenFolder => self.choose_folder_to_open(),
                MenuCommand::AddFolder => self.ask_add_folder(),
                MenuCommand::RenameGroup => self.ask_rename_group(),
                MenuCommand::SaveProjectAs | MenuCommand::SaveProject => self.ask_save_project(),
                MenuCommand::OpenProject => self.pick(Pick::OpenProject),
                MenuCommand::OpenGroup(i) => self.open_group(i),
                MenuCommand::GroupFolder(i, j) => self.open_group_folder(i, j),
                MenuCommand::OpenWslFolder(i) => {
                    if let Some(distro) = crate::system::wsl_distributions().get(i) {
                        self.pick(Pick::WslFolder(distro.clone()));
                    }
                }
                MenuCommand::CloseFolder | MenuCommand::CloseProject => self.close_folder(),
                _ => {}
            },
            MenuTarget::AddLanguage(task) => {
                if let MenuCommand::Language(i) = command
                    && let Some(&language) = noto_syntax::languages().get(i)
                {
                    self.settings_add_language(task, language);
                }
            }
            MenuTarget::ImportTheme => match command {
                MenuCommand::ImportThemeFile => self.pick(Pick::ImportTheme),
                MenuCommand::ImportTheme(i) => {
                    if let Some(source) = self.settings.theme_sources.get(i).cloned() {
                        self.preview_theme_import(&source.path, Some(&source));
                    }
                }
                _ => {}
            },
            MenuTarget::SkipOnSave => {
                if let MenuCommand::SkipOnSave(i) = command
                    && let Some(&language) = noto_syntax::languages().get(i)
                {
                    self.settings_toggle_skip(language.id);
                }
            }
            MenuTarget::NamedTheme(_) => {
                if let MenuCommand::NamedTheme(dark, i) = command
                    && i < self.themes.list(dark).len()
                {
                    self.set_named_theme(dark, i);
                }
            }
            MenuTarget::Locale => {
                if let MenuCommand::Locale(i) = command
                    && let Some(&choice) = noto_i18n::LocaleChoice::ALL.get(i)
                {
                    self.set_locale_choice(choice);
                }
            }
            MenuTarget::BracketGuides(setting) => {
                if let MenuCommand::BracketGuides(target, i) = command
                    && target == setting
                    && let Some(&choice) = noto_config::BracketGuides::ALL.get(i)
                {
                    self.set_bracket_guides(setting, choice);
                }
            }
            MenuTarget::Whitespace => {
                if let MenuCommand::Whitespace(i) = command
                    && let Some(&choice) = noto_config::RenderWhitespace::ALL.get(i)
                {
                    self.set_render_whitespace(choice);
                }
            }
            MenuTarget::SearchStyle => {
                if let MenuCommand::SearchStyle(i) = command
                    && let Some(&choice) = noto_config::SearchStyle::ALL.get(i)
                {
                    self.config.find_in_files = Some(choice);
                    self.save_config();
                    self.request_redraw();
                }
            }
            MenuTarget::DropFolder => {
                if let MenuCommand::DropFolder(i) = command
                    && let Some(&choice) = noto_config::FolderDrop::ALL.get(i)
                {
                    self.set_drop_folder(choice);
                }
            }
            MenuTarget::TreeSortOrder => {
                if let MenuCommand::TreeSortOrder(i) = command
                    && let Some(&choice) = noto_config::TreeSortOrder::ALL.get(i)
                {
                    self.set_tree_sort_order(choice);
                }
            }
            MenuTarget::AutoSave => {
                if let MenuCommand::AutoSave(i) = command
                    && let Some(&choice) = noto_config::AutoSave::ALL.get(i)
                {
                    self.set_auto_save(choice);
                }
            }
            MenuTarget::CursorStyle(setting) => {
                if let MenuCommand::CursorStyle(i) = command
                    && let Some(&choice) = noto_config::CursorStyle::ALL.get(i)
                {
                    let _ = setting;
                    self.config.cursor_style = Some(choice);
                    self.save_config();
                    self.request_redraw();
                }
            }
            MenuTarget::SmoothCaret => {
                if let MenuCommand::SmoothCaret(i) = command
                    && let Some(&choice) = noto_config::SmoothCaret::ALL.get(i)
                {
                    self.set_smooth_caret(choice);
                }
            }
            MenuTarget::StartupView => {
                if let MenuCommand::StartupView(i) = command
                    && let Some(&choice) = noto_config::StartupView::ALL.get(i)
                {
                    self.set_startup_view(choice);
                }
            }
            MenuTarget::BackgroundFit => {
                if let MenuCommand::BackgroundFit(i) = command
                    && let Some(&fit) = noto_config::BackgroundFit::ALL.get(i)
                {
                    self.set_background_fit(fit);
                }
            }
            MenuTarget::BackgroundImage => match command {
                MenuCommand::BackgroundChoose => self.pick(Pick::BackgroundImage),
                MenuCommand::BackgroundNone => self.set_background_image(None),
                _ => {}
            },
            MenuTarget::Zoom => {
                if let MenuCommand::Zoom(i) = command
                    && let Some(&zoom) = crate::app::settings::ZOOM_STEPS.get(i)
                {
                    self.set_zoom(zoom);
                }
            }
            MenuTarget::Font(setting) => match command {
                MenuCommand::FontDefault => self.settings_choose_font(setting, None),
                MenuCommand::Font(i) => {
                    if let Some(family) = cpui_render::installed_fonts().get(i) {
                        self.settings_choose_primary_font(setting, &family.name);
                    }
                }
                MenuCommand::FallbackFont(i) => {
                    if let Some(family) = cpui_render::installed_fonts().get(i) {
                        self.settings_toggle_fallback_font(setting, &family.name);
                    }
                }
                _ => {}
            },
            MenuTarget::Tool(task, id) => {
                self.settings_choose_tool(tool_setting(task, id), command)
            }
            MenuTarget::Keymap => match command {
                MenuCommand::KeymapPreset(preset) => self.set_keymap_preset(preset),
                MenuCommand::ImportKeymap(i) => self.import_keymap(i),
                MenuCommand::ResetAllShortcuts => self.reset_all_shortcuts(),
                _ => {}
            },
            MenuTarget::ThemeFile(dark, index) => match command {
                MenuCommand::EditTheme => self.edit_theme(dark, index),
                MenuCommand::DeleteTheme => self.ask_delete_theme(dark, index),
                MenuCommand::Reveal => {
                    if let Some(path) = self.theme_file(dark, index) {
                        self.reveal_in_file_manager(&path);
                    }
                }
                _ => {}
            },
            MenuTarget::Shortcut(action) => match command {
                MenuCommand::ShortcutChange => self.start_key_edit(action, false),
                MenuCommand::ShortcutAdd => self.start_key_edit(action, true),
                MenuCommand::ShortcutRemove => self.remove_shortcuts(action),
                MenuCommand::ShortcutReset => self.reset_shortcuts(action),
                _ => {}
            },
            MenuTarget::SearchResult(path, m) => self.run_search_result_command(command, path, m),
            MenuTarget::VimKey(c) => {
                if let MenuCommand::VimKeyOwner(vim) = command {
                    self.set_vim_key_owner(c, vim);
                }
            }
            MenuTarget::VimClipboard => {
                if let MenuCommand::VimClipboard(i) = command
                    && let Some(&choice) = noto_config::VimClipboard::ALL.get(i)
                {
                    self.set_vim_clipboard(choice);
                }
            }
            MenuTarget::Proxy => match command {
                MenuCommand::ProxyMode(ProxyMode::Custom) => {
                    self.settings_start_editing(Setting::Proxy);
                }
                MenuCommand::ProxyMode(mode) => {
                    let system = (mode != ProxyMode::DEFAULT).then_some(mode == ProxyMode::System);
                    self.set_proxy(None, system);
                }
                _ => {}
            },
            MenuTarget::DefaultLanguage => {
                let language = match command {
                    MenuCommand::UseLanguage(i) => noto_syntax::languages().get(i).copied(),
                    _ => None,
                };
                self.config.default_language = language.map(|language| language.id.to_owned());
                self.save_config();
                self.request_redraw();
            }
            MenuTarget::SplitPreviewPosition => {
                if let MenuCommand::SplitPreviewPosition(position) = command {
                    self.set_split_preview_position(position);
                }
            }
            MenuTarget::OutlinePosition => {
                if let MenuCommand::OutlinePosition(position) = command {
                    self.set_outline_position(position);
                }
            }
            MenuTarget::TextWidth => {
                if let MenuCommand::TextWidth(i) = command
                    && let Some(&width) = noto_config::TextWidth::ALL.get(i)
                {
                    self.set_text_width(width);
                }
            }
            MenuTarget::Indent(id)
            | MenuTarget::LineEnding(id)
            | MenuTarget::Encoding(id)
            | MenuTarget::ReadOnly(id)
            | MenuTarget::Language(id) => self.run_status_command(command, id),
            MenuTarget::TabList => {
                if let MenuCommand::ShowTab(i) = command {
                    self.activate_tab(i);
                }
            }
            MenuTarget::LatexProblems => match command {
                MenuCommand::LatexProblem(i) => self.show_latex_problem(i),
                MenuCommand::LatexRunRc => self.ask_skipped_latex_rc(),
                _ => {}
            },
            MenuTarget::TreeTools => {
                if let Some(tool) = tree_tool_of(command) {
                    self.run_tree_tool(tool);
                }
            }
            // 目录菜单没有命令，选中的文件直接打开（`PopupRow::Entry`）。
            MenuTarget::Folder => {}
        }

        self.request_redraw();
    }

    /// 执行文件树菜单中的命令 `command`；`path` 为右键点中的项，`None` 表示根目录。
    pub(in crate::app) fn run_tree_command(&mut self, command: MenuCommand, path: Option<PathBuf>) {
        let Some(root) = self.editor.root().map(Path::to_path_buf) else {
            return;
        };
        let target = path.clone().unwrap_or_else(|| root.clone());

        // 选中了多项时（菜单只有这几项）作用于选中的各项。
        if path.is_some()
            && self
                .editor
                .workspace
                .as_ref()
                .is_some_and(|w| w.multi_selected())
        {
            let selection = self.editor.workspace.as_ref().map(|w| w.selection());
            let selection = selection.unwrap_or_default();
            match command {
                MenuCommand::OpenFiles => self.open_tree_selection(),
                MenuCommand::Cut => self.cut_entries(&self.tree_targets()),
                MenuCommand::Copy => {
                    self.copy_entries(&self.tree_targets());
                }
                MenuCommand::Delete => self.ask_delete_all(self.tree_targets(), false),
                MenuCommand::CopyPath => self.copy_paths(&selection, false),
                MenuCommand::CopyRelativePath => self.copy_paths(&selection, true),
                MenuCommand::CopyFileName => self.copy_file_names(&selection),
                MenuCommand::CopyAsPrompt => self.copy_as_prompt(selection),
                _ => {}
            }
            return;
        }

        match command {
            MenuCommand::NewFile | MenuCommand::NewFolder => {
                // 右键时已选中了那一行（空白处则取消选中），新建的位置由选中的行决定。
                self.start_new_entry(command == MenuCommand::NewFolder);
            }
            MenuCommand::TreeFilter => self.open_tree_filter(),
            MenuCommand::AddFolder => self.ask_add_folder(),
            MenuCommand::RemoveFolder => self.remove_folder(&target),
            MenuCommand::OpenWithDefaultApp => self.open_with_default_app(&target),
            MenuCommand::Reveal => self.reveal_in_file_manager(&target),
            MenuCommand::OpenInNewWindow => {
                if let Some(path) = path {
                    self.open_tree_entry_in_new_window(&path);
                }
            }
            MenuCommand::FindInFolder => self.find_in_folder(&target),
            MenuCommand::CopyPath => self.copy_path(&target, false),
            MenuCommand::CopyRelativePath => self.copy_path(&target, true),
            MenuCommand::CopyFileName => self.copy_file_names(&[target]),
            MenuCommand::CopyAsPrompt if path.is_some() => self.copy_as_prompt(vec![target]),
            MenuCommand::Rename => self.start_rename(&target),
            MenuCommand::Delete => self.ask_delete(&target),
            MenuCommand::Cut => self.cut_entries(std::slice::from_ref(&target)),
            MenuCommand::Copy => self.copy_entry(&target),
            MenuCommand::CopyImage => self.copy_image_file(target),
            // 右键时已选中了那一行（空白处则取消选中），粘贴到的目录由选中的行决定。
            MenuCommand::Paste => self.paste_into_tree(),
            _ => {}
        }
    }

    fn run_editor_command(&mut self, command: MenuCommand, id: DocumentId) {
        if self.editor.active().map(|d| d.id) != Some(id) {
            return;
        }
        match command {
            MenuCommand::Cut => self.copy(true),
            MenuCommand::Copy => self.copy(false),
            MenuCommand::HexCopyText => self.copy_hex(true),
            MenuCommand::SelectAll if self.hex_active() => self.select_all_hex(),
            MenuCommand::HexGoTo => self.open_goto(),
            MenuCommand::Paste => self.paste(),
            MenuCommand::PastePlain => self.paste_plain(),
            MenuCommand::Format => self.format_active(),
            MenuCommand::FormatSelection => self.format_selection(),
            MenuCommand::Fix => self.fix_active(),
            MenuCommand::GoToDefinition => self.go_to_definition(),
            MenuCommand::OpenLink => self.open_caret_link(),
            MenuCommand::FindReferences => self.find_references(),
            MenuCommand::AddBookmark => self.set_bookmark(true),
            MenuCommand::RemoveBookmark => self.set_bookmark(false),
            MenuCommand::ListBookmarks => self.list_bookmarks(),
            MenuCommand::CopyReference => self.copy_reference(false),
            _ => {}
        }
    }

    fn run_tab_command(&mut self, command: MenuCommand, id: DocumentId) {
        let Some(index) = self
            .editor
            .index_of(id)
            .filter(|&i| i < self.editor.tab_count())
        else {
            return;
        };
        let docs = self.editor.tabs();
        let path = docs[index].path.clone();

        // 右键点在多选的标签上：关闭、关闭其他、保存作用于选中的各个标签，关闭左侧、右侧以选中的
        // 最左、最右一个为界。
        let selection = self.tab_selection();
        let (first, last) = self.tab_span(id, index);
        if selection.len() > 1 && selection.contains(&id) {
            match command {
                MenuCommand::Close => return self.close_tabs(selection),
                MenuCommand::Save => return self.save_documents(&selection),
                MenuCommand::MoveToNewWindow => return self.move_tabs_to_new_window(&selection),
                MenuCommand::CloseOthers => {
                    let ids = docs
                        .iter()
                        .map(|d| d.id)
                        .filter(|d| !selection.contains(d))
                        .collect();
                    return self.close_tabs(ids);
                }
                _ => {}
            }
        }

        match command {
            MenuCommand::Save => self.save_tab(id, false),
            MenuCommand::SaveAs => self.pick(Pick::SaveAs(id)),
            MenuCommand::Close => self.close_tab(index),
            MenuCommand::MoveToNewWindow => self.move_tabs_to_new_window(&[id]),
            MenuCommand::SplitRight | MenuCommand::SplitDown => {
                self.activate_tab(index);
                let down = command == MenuCommand::SplitDown;
                self.split_editor(if down { Axis::Column } else { Axis::Row });
            }
            MenuCommand::MoveToSplitRight | MenuCommand::MoveToSplitDown => {
                self.activate_tab(index);
                let down = command == MenuCommand::MoveToSplitDown;
                self.move_to_split(if down { Axis::Column } else { Axis::Row });
            }
            MenuCommand::ReadOnly(on) => self.set_read_only(id, on),
            MenuCommand::CloseOthers => {
                let ids = docs.iter().filter(|d| d.id != id).map(|d| d.id).collect();
                self.close_tabs(ids);
            }
            MenuCommand::CloseRight => {
                let ids = docs[last + 1..].iter().map(|d| d.id).collect();
                self.close_tabs(ids);
            }
            MenuCommand::CloseLeft => {
                let ids = docs[..first].iter().map(|d| d.id).collect();
                self.close_tabs(ids);
            }
            MenuCommand::CloseSaved => {
                let ids = docs
                    .iter()
                    .filter(|d| !d.is_dirty())
                    .map(|d| d.id)
                    .collect();
                self.close_tabs(ids);
            }
            MenuCommand::CloseAll => {
                let ids = docs.iter().map(|d| d.id).collect();
                self.close_tabs(ids);
            }
            MenuCommand::CopyPath | MenuCommand::CopyRelativePath => {
                if let Some(path) = self.document_file_target(id).map(Path::to_owned) {
                    self.copy_path(&path, command == MenuCommand::CopyRelativePath);
                }
            }
            MenuCommand::CopyFileName => {
                if let Some(path) = self.document_file_target(id).map(Path::to_owned) {
                    self.copy_file_names(&[path]);
                }
            }
            MenuCommand::OpenWithDefaultApp => {
                if let Some(path) = path {
                    self.open_with_default_app(&path);
                }
            }
            MenuCommand::Reveal => {
                if let Some(path) = self.document_reveal_path(id).map(Path::to_owned) {
                    self.reveal_in_file_manager(&path);
                }
            }
            MenuCommand::RevealInTree => {
                if let Some(path) = path {
                    self.show_files();
                    self.reveal_path(&path);
                }
            }
            _ => {}
        }
    }

    /// 右键点在第 `index` 个标签（文档 `id`）上时，菜单作用的标签范围：它在多选的选区里时是
    /// 选中的最左、最右一个的下标，否则只是它自己。
    pub(super) fn tab_span(&self, id: DocumentId, index: usize) -> (usize, usize) {
        let selection = self.tab_selection();
        if selection.len() < 2 || !selection.contains(&id) {
            return (index, index);
        }
        let indices = selection.iter().filter_map(|&id| self.editor.index_of(id));
        let (first, last) = indices.fold((index, index), |(a, b), i| (a.min(i), b.max(i)));
        (first, last)
    }

    /// 文件树里选中的文件（不含目录），按显示顺序。
    pub(in crate::app) fn tree_selected_files(&self) -> Vec<PathBuf> {
        let Some(ws) = self.editor.workspace.as_ref() else {
            return Vec::new();
        };
        ws.rows()
            .iter()
            .enumerate()
            .filter(|&(i, e)| e.kind == EntryKind::File && ws.is_selected(i))
            .map(|(_, e)| e.path.clone())
            .collect()
    }

    /// 在编辑区打开文件树里选中的各个文件（目录跳过），最后一个成为当前标签；焦点留在文件树。
    pub(in crate::app) fn open_tree_selection(&mut self) {
        let selection = self.editor.workspace.as_ref().map(|w| w.selection());
        let files = self.tree_selected_files();
        for path in &files {
            self.editor.choose_spelling(path);
            self.open_path(path);
        }
        if files.is_empty() {
            return;
        }
        // 打开时文件树会跟着定位到当前文件，选区随之收成一行；打开完再选回去。
        if let (Some(ws), Some(selection)) = (&mut self.editor.workspace, selection) {
            ws.select_paths(&selection);
        }
        self.focus = Focus::Tree;
    }
}

/// 文件树工具栏「⋯」菜单里的命令对应的工具。
fn tree_tool_of(command: MenuCommand) -> Option<TreeTool> {
    Some(match command {
        MenuCommand::NewFile => TreeTool::NewFile,
        MenuCommand::NewFolder => TreeTool::NewFolder,
        MenuCommand::TreeRefresh => TreeTool::Refresh,
        MenuCommand::TreeCollapseAll => TreeTool::CollapseAll,
        MenuCommand::TreeLocate => TreeTool::Locate,
        _ => return None,
    })
}
