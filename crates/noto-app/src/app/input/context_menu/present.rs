//! 弹出菜单：按右键位置选择菜单、各项的文字和勾选、交给系统菜单显示。

use noto_i18n::t;

use crate::app::preview::images::is_picture_file;

#[cfg(target_os = "macos")]
use super::prepare::Prepared;
use super::*;

/// 子菜单 `items` 这一行用谁的图标：第一项打开整个目录组时用它的，其余子菜单没有图标。
pub(super) fn submenu_lead(items: &[MenuEntry]) -> Option<MenuCommand> {
    match items.first() {
        Some(&MenuEntry::Item(command @ MenuCommand::OpenGroup(_), _)) => Some(command),
        _ => None,
    }
}

impl App {
    pub(super) fn submenu_label(&self, title: &str, items: &[MenuEntry]) -> MenuLabel {
        if let Some(MenuCommand::OpenGroup(index)) = submenu_lead(items) {
            self.recent_label(index)
        } else {
            MenuLabel::plain(title)
        }
    }

    /// 处理右键点击（macOS 上也包括 `⌃` 单击）：点在标签上弹出标签菜单，点在文件树里弹出
    /// 文件树菜单，点在编辑区里弹出编辑区菜单。
    ///
    /// 文件树中点中的那一行先被选中，点在空白处表示根目录。其他位置没有菜单。设置浮层或
    /// 快速打开面板打开时不处理，点在卡片、补全列表等遮挡下方的部件上时也不处理。
    pub(in crate::app) fn context_click(&mut self, x: f32, y: f32) {
        if self.settings.open
            && let Some(SettingsPart::KeyRow(action)) = self.settings_part_at(x, y)
        {
            self.cancel_key_edit();
            self.open_context_menu(MenuTarget::Shortcut(action), (x, y));
            return;
        }
        // 仅用户主题提供文件管理菜单。
        if self.settings.open
            && let Some(SettingsPart::NamedTheme(dark, index)) = self.settings_part_at(x, y)
            && self.theme_file(dark, index).is_some()
        {
            self.open_context_menu(MenuTarget::ThemeFile(dark, index), (x, y));
            return;
        }
        if !self.settings.open
            && self.overlays.form_dialog.is_none()
            && let Some(target) = self.recent_context_target(x, y)
        {
            self.open_context_menu(target, (x, y));
            return;
        }
        if self.settings.open
            || self.overlays.form_dialog.is_some()
            || self.overlays.picker.open
            || self.blocks_context_menu(x, y)
        {
            return;
        }

        // 正在输入名字时点击了右键：先提交名字，与点击其他位置时相同。
        if self.panels.name_input.is_some()
            && !self.name_input_rect().is_some_and(|r| r.contains(x, y))
        {
            self.submit_name_input();
        }

        // 应用绘制标题栏时，顶栏空白处的右键弹出系统的窗口菜单；窗口系统不支持时没有菜单。
        if self.window.controls && self.over_title_bar(x, y) {
            if let Some(window) = &self.window.handle {
                let zoom = f64::from(self.zoom());
                let at = winit::dpi::LogicalPosition::new(f64::from(x) * zoom, f64::from(y) * zoom);
                window.show_window_menu(at);
            }
            // 系统的窗口菜单可能收走这次按下的松开：它保持的布局到此结束；另一个键的保持不变。
            // 只有应用绘制标题栏时才到这里，macOS 上从不如此，因此这次按下是右键。
            self.end_pane_hold_of(winit::event::MouseButton::Right);
            return;
        }

        let tab = self
            .tab_at(x, y)
            .and_then(|(index, _)| self.editor.tabs().get(index));
        let target = if let Some(doc) = tab {
            MenuTarget::Tab(doc.id)
        } else if self.panels.sidebar.visible
            && self.panels.sidebar.view == SidebarView::Files
            && (self.layout.tree.contains(x, y) || self.in_tree_overflow(x, y))
            && self.editor.workspace.is_some()
        {
            let row = self.tree_row_at(y);
            let segment = row.and_then(|i| self.tree_segment_at(i, x));
            let Some(ws) = &mut self.editor.workspace else {
                return;
            };
            // 点在选区里的一行上时菜单作用于选中的各项，否则只选这一行。
            if !row.is_some_and(|i| ws.is_selected(i)) {
                ws.select(row);
            }
            // 点在合并显示的一行上时，菜单作用于点中的那一级目录。
            if let Some(i) = row.filter(|_| !ws.multi_selected()) {
                ws.select_segment(i, segment.as_deref());
            }
            self.focus = Focus::Tree;
            MenuTarget::Tree(row.map(|i| segment.unwrap_or_else(|| ws.rows()[i].path.clone())))
        } else if let Some((path, m)) = self.search_context_target(x, y) {
            MenuTarget::SearchResult(path, m)
        } else if let Some(tab) = self.aux_tab_context_target(x, y) {
            MenuTarget::AuxTab(tab)
        } else if self.outline_header_context_target(x, y) {
            MenuTarget::OutlineHeader
        } else if self.picture_context_target(x, y) {
            MenuTarget::Picture
        } else if self.markdown_context_target(x, y) {
            MenuTarget::Markdown(MarkdownMenuLink::at(self, x, y))
        } else if let Some(id) = self.editor_context_target(x, y) {
            MenuTarget::Editor(id)
        } else {
            return;
        };

        self.open_context_menu(target, (x, y));
    }

    /// 为 `target` 生成菜单项，并在窗口坐标 `at`（逻辑像素）处弹出系统菜单。
    ///
    /// 目标文档已不存在时不弹出。
    pub(in crate::app) fn open_context_menu(&mut self, target: MenuTarget, at: (f32, f32)) {
        let entries = match &target {
            &MenuTarget::AddLanguage(task) => {
                let listed = match task {
                    Task::Format => &self.settings.listed.format,
                    Task::Fix => &self.settings.listed.fix,
                };
                language_menu(task, listed)
            }
            MenuTarget::ImportTheme => {
                let mut entries = vec![MenuEntry::Item(MenuCommand::ImportThemeFile, true)];
                let mut offset = 0;
                for group in self
                    .settings
                    .theme_sources
                    .chunk_by(|a, b| a.extension == b.extension)
                {
                    let items = (offset..offset + group.len())
                        .map(|i| MenuEntry::Item(MenuCommand::ImportTheme(i), true))
                        .collect();
                    entries.push(MenuEntry::Submenu(group[0].extension.clone(), items));
                    offset += group.len();
                }
                entries
            }
            MenuTarget::SkipOnSave => skip_menu(&self.settings.listed.format),
            MenuTarget::Locale => locale_menu(),
            MenuTarget::NamedTheme(dark) => (0..self.themes.list(*dark).len())
                .map(|i| MenuEntry::Item(MenuCommand::NamedTheme(*dark, i), true))
                .collect(),
            MenuTarget::Whitespace => whitespace_menu(),
            MenuTarget::BracketGuides(setting) => bracket_guides_menu(*setting),
            MenuTarget::VimClipboard => vim_clipboard_menu(),
            MenuTarget::VimKey(_) => [true, false]
                .map(|vim| MenuEntry::Item(MenuCommand::VimKeyOwner(vim), true))
                .to_vec(),
            MenuTarget::StartupView => (noto_config::StartupView::ALL.iter().enumerate())
                .map(|(i, _)| MenuEntry::Item(MenuCommand::StartupView(i), true))
                .collect(),
            MenuTarget::SearchStyle => (0..noto_config::SearchStyle::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::SearchStyle(i), true))
                .collect(),
            MenuTarget::DropFolder => (0..noto_config::FolderDrop::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::DropFolder(i), true))
                .collect(),
            MenuTarget::TreeSortOrder => (0..noto_config::TreeSortOrder::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::TreeSortOrder(i), true))
                .collect(),
            MenuTarget::AutoSave => (0..noto_config::AutoSave::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::AutoSave(i), true))
                .collect(),
            MenuTarget::CursorStyle(_) => (0..noto_config::CursorStyle::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::CursorStyle(i), true))
                .collect(),
            MenuTarget::SmoothCaret => (0..noto_config::SmoothCaret::ALL.len())
                .map(|i| MenuEntry::Item(MenuCommand::SmoothCaret(i), true))
                .collect(),
            MenuTarget::Proxy => ProxyMode::LISTED
                .iter()
                .map(|&mode| MenuEntry::Item(MenuCommand::ProxyMode(mode), true))
                .collect(),
            MenuTarget::Zoom => zoom_menu(),
            MenuTarget::BackgroundImage => background_menu(),
            MenuTarget::BackgroundFit => background_fit_menu(),
            MenuTarget::TextWidth => text_width_menu(),
            MenuTarget::SplitPreviewPosition => (noto_config::SplitPosition::ALL.into_iter())
                .map(|position| MenuEntry::Item(MenuCommand::SplitPreviewPosition(position), true))
                .collect(),
            MenuTarget::OutlinePosition => (noto_config::OutlinePosition::ALL.into_iter())
                .map(|position| MenuEntry::Item(MenuCommand::OutlinePosition(position), true))
                .collect(),
            MenuTarget::DefaultLanguage => document_language_menu(false, &[]),
            &MenuTarget::Font(setting) => font_menu(setting, self.font_value(setting).as_deref()),
            &MenuTarget::Tool(task, id) => {
                let row = self.settings.tool_row(tool_setting(task, id));
                let install = row.is_some_and(|r| !r.install.is_empty());
                let removal = row.and_then(|r| r.removal);
                tool_menu(task, id, true, install, removal)
            }
            MenuTarget::Project => {
                let root = self.session_path();
                let current = root.and_then(|r| self.state.recent.iter().position(|p| p == r));
                let mut menu: Vec<MenuEntry> = Vec::new();
                menu.extend(project_menu(
                    self.state.recent.len(),
                    current,
                    root.is_some(),
                    crate::system::wsl_distributions().len(),
                ));
                self.add_folder_entries(&mut menu);
                menu
            }
            MenuTarget::Recent(_, folder) => {
                use MenuCommand::*;
                let mut entries = vec![
                    MenuEntry::Item(OpenRecentEntry(false), true),
                    MenuEntry::Item(OpenRecentEntry(true), true),
                    MenuEntry::Separator,
                ];
                if *folder {
                    entries.push(MenuEntry::Item(RenameRecent, true));
                }
                entries.push(MenuEntry::Item(Reveal, true));
                entries.push(MenuEntry::Item(CopyPath, true));
                entries.push(MenuEntry::Separator);
                entries.push(MenuEntry::Item(RemoveRecentEntry, true));
                entries
            }
            MenuTarget::Tree(Some(_))
                if self
                    .editor
                    .workspace
                    .as_ref()
                    .is_some_and(|w| w.multi_selected()) =>
            {
                tree_selection_menu(self.tree_selected_files().len())
            }
            MenuTarget::Tree(path) => {
                // 目录自己的一行和空白处一样：不能改名、剪切、删除。
                let folder = path.as_deref().filter(|p| {
                    (self.editor.workspace.as_ref()).is_some_and(|ws| ws.is_folder_row(p))
                });
                let kind = path.as_ref().filter(|_| folder.is_none()).and_then(|p| {
                    let ws = self.editor.workspace.as_ref()?;
                    ws.row_of(p).map(|i| ws.rows()[i].kind)
                });
                let can_paste = self.can_paste_into_tree();
                let image = path.as_deref().is_some_and(is_picture_file);
                let mut menu = tree_menu(kind, can_paste, image);
                if kind.is_none() {
                    menu.extend(self.folder_items(folder));
                }
                menu
            }
            MenuTarget::Picture => vec![MenuEntry::Item(MenuCommand::CopyImage, true)],
            MenuTarget::Editor(id) => 'editor: {
                let Some(doc) = self.editor.document(*id) else {
                    return;
                };
                if let Some(view) = doc.hex.as_deref() {
                    break 'editor hex_menu(view.size() > 0);
                }
                let bookmarked = doc
                    .bookmarks()
                    .lines()
                    .contains(&doc.text().line_of(doc.selection.head));
                let markdown = doc.preview_kind() == Some(noto_editor::PreviewKind::Markdown);
                let mut menu = editor_menu(
                    doc.readonly_reason().is_none(),
                    !doc.selection.is_empty(),
                    bookmarked,
                    markdown,
                );
                // 光标在链接上时第一项是「打开链接」。
                if self.link_at_caret().is_some() {
                    menu.insert(0, MenuEntry::Item(MenuCommand::OpenLink, true));
                }
                menu
            }
            // 可编辑的预览：选区即文档的选区，剪切、复制、粘贴按编辑区的方式处理。
            MenuTarget::Markdown(link) if self.markdown_live() => {
                let selected = self
                    .editor
                    .active()
                    .is_some_and(|d| !d.selection.is_empty());
                let mut menu = markdown_link_menu(link.as_ref());
                menu.extend([
                    MenuEntry::Item(MenuCommand::Cut, selected),
                    MenuEntry::Item(MenuCommand::Copy, selected),
                    MenuEntry::Item(MenuCommand::Paste, true),
                    MenuEntry::Item(MenuCommand::PastePlain, true),
                    MenuEntry::Separator,
                    MenuEntry::Item(MenuCommand::SelectAll, true),
                ]);
                // 右键点击图片时提供「在新标签中打开图片」和「图片大小」，两项同在一组。
                let (picture, image) = (
                    self.preview.markdown.menu_picture.is_some(),
                    self.preview.markdown.menu_image.is_some(),
                );
                if picture || image {
                    menu.push(MenuEntry::Separator);
                }
                if picture {
                    menu.push(MenuEntry::Item(MenuCommand::OpenImage, true));
                    menu.push(MenuEntry::Item(MenuCommand::CopyImage, true));
                }
                if image {
                    use crate::app::preview::markdown::resize::PRESETS;
                    let sizes = PRESETS.map(|p| MenuEntry::Item(MenuCommand::ImageWidth(p), true));
                    menu.push(MenuEntry::Submenu(
                        t!("menu-image-size").into(),
                        sizes.into(),
                    ));
                }
                // 光标位于表格中时提供「表格」子菜单，集中列出行、列的编辑操作。
                if let Some(table) = self.live_table_menu() {
                    menu.extend([
                        MenuEntry::Separator,
                        MenuEntry::Submenu(t!("menu-table").into(), table),
                    ]);
                }
                menu.extend([
                    MenuEntry::Separator,
                    MenuEntry::Submenu(t!("menu-text-width").into(), text_width_menu()),
                    MenuEntry::Item(MenuCommand::MarkdownLineNumbers, true),
                    MenuEntry::Separator,
                    MenuEntry::Item(
                        MenuCommand::RevealSource,
                        self.preview.markdown.menu_source.is_some(),
                    ),
                ]);
                menu
            }
            MenuTarget::Markdown(link) => {
                let mut menu = markdown_link_menu(link.as_ref());
                menu.extend([
                    MenuEntry::Item(MenuCommand::Copy, self.markdown_selected_text().is_some()),
                    MenuEntry::Item(MenuCommand::SelectAll, true),
                ]);
                if self.preview.markdown.menu_picture.is_some() {
                    menu.extend([
                        MenuEntry::Separator,
                        MenuEntry::Item(MenuCommand::OpenImage, true),
                        MenuEntry::Item(MenuCommand::CopyImage, true),
                    ]);
                }
                // docx、EPUB 的阅读视图由转换得到，阅读标签只有排版后的内容：都没有可以显示的
                // 源代码。
                let has_source = self
                    .editor
                    .active()
                    .is_some_and(|d| d.unsupported.is_none() && d.reading.is_none());
                menu.extend([
                    MenuEntry::Separator,
                    MenuEntry::Submenu(t!("menu-text-width").into(), text_width_menu()),
                    MenuEntry::Item(MenuCommand::MarkdownLineNumbers, true),
                ]);
                if has_source {
                    menu.extend([
                        MenuEntry::Separator,
                        MenuEntry::Item(
                            MenuCommand::RevealSource,
                            self.preview.markdown.menu_source.is_some(),
                        ),
                    ]);
                }
                menu
            }
            MenuTarget::AuxTab(tab) => {
                let mut menu = vec![MenuEntry::Item(
                    MenuCommand::MoveAuxTabs(!self.aux_tab_right(*tab)),
                    true,
                )];
                if *tab == crate::app::AuxTab::Outline {
                    let sidebar = noto_config::OutlinePosition::Sidebar;
                    menu.push(MenuEntry::Item(MenuCommand::MoveOutline(sidebar), true));
                }
                menu
            }
            MenuTarget::OutlineHeader => [
                noto_config::OutlinePosition::Bottom,
                noto_config::OutlinePosition::Right,
            ]
            .into_iter()
            .map(|position| MenuEntry::Item(MenuCommand::MoveOutline(position), true))
            .collect(),
            // 块把手菜单：作用在被点击把手的那个单元上。
            MenuTarget::MarkdownBlock(element, _) => block_menu(self, *element),
            MenuTarget::Tab(id) => {
                let Some(index) = self
                    .editor
                    .index_of(*id)
                    .filter(|&i| i < self.editor.tab_count())
                else {
                    return;
                };
                let docs = self.editor.tabs();
                let doc = &docs[index];
                let path = doc.path.as_deref();
                let span = self.tab_span(*id, index);
                let selection = self.tab_selection();
                let targets = if selection.contains(id) {
                    selection
                } else {
                    vec![*id]
                };
                let movable = (targets.iter().filter_map(|&t| self.editor.document(t)))
                    .all(crate::app::workspace::tab_windows::movable);
                let savable = |doc: &noto_editor::Document| {
                    self.reading_stdin(doc.id)
                        || (doc.title.is_none() && doc.unwritable_reason().is_none())
                };
                let save = (targets.iter().filter_map(|&t| self.editor.document(t))).any(savable);
                // 差异标签没有自己的路径，复制和定位的是它所比较的文件。
                let file = self.document_file_target(*id);
                let mut menu = tab_menu(
                    span,
                    targets.len(),
                    docs.len(),
                    TabFileActions {
                        save,
                        save_as: savable(doc),
                        opened: path.is_some(),
                        copy: file.is_some(),
                        relative: file.is_some_and(|p| self.relative_path(p).is_some()),
                        reveal: self.document_reveal_path(*id).is_some(),
                    },
                    docs.iter().any(|d| !d.is_dirty()),
                    movable,
                );
                if doc.can_lock() && doc.shows_text() {
                    let command = MenuCommand::ReadOnly(!doc.is_locked());
                    menu.extend([MenuEntry::Separator, MenuEntry::Item(command, true)]);
                }
                menu
            }
            MenuTarget::Indent(id) => {
                let Some(doc) = self.editor.document(*id) else {
                    return;
                };
                let editable = doc.readonly_reason().is_none() && !doc.is_large();
                indent_menu(indent_size_title(doc.indent()), editable)
            }
            MenuTarget::LineEnding(id) => {
                let Some(doc) = self.editor.document(*id) else {
                    return;
                };
                let editable = doc.readonly_reason().is_none() && !doc.is_large();
                line_ending_menu(doc.line_ending, editable)
            }
            MenuTarget::Encoding(id) => {
                let Some(doc) = self.editor.document(*id) else {
                    return;
                };
                // 十六进制视图没有文本，按文件的大小判断是不是大文件。
                let large = doc.is_large()
                    || (doc.hex.as_deref()).is_some_and(|v| v.size() > noto_editor::LARGE_FILE);
                // 「Unicode 转义」只用于 `.properties` 文件。
                let properties = (doc.path.as_deref())
                    .and_then(std::path::Path::extension)
                    .is_some_and(|e| e.eq_ignore_ascii_case("properties"));
                let reopen = |encoding| {
                    doc.path.is_some()
                        && (!large || noto_editor::encoding::large_reopen_encoding(encoding))
                };
                let hex = doc.path.is_some() && doc.hex.is_none();
                encoding_menu(properties, reopen, hex, |encoding| {
                    doc.hex.is_none() && doc.encoding.writable() && doc.can_save_with(encoding)
                })
            }
            MenuTarget::Language(id) => {
                let Some(doc) = self.editor.document(*id) else {
                    return;
                };
                document_language_menu(doc.path.is_some(), &self.state.recent_languages)
            }
            MenuTarget::ReadOnly(id) => {
                let own = self.editor.document(*id).is_some_and(|doc| doc.is_locked());
                read_only_menu(own, self.editor.all_locked())
            }
            MenuTarget::Keymap => {
                let customized = !self.config.shortcuts.is_empty();
                keymap_menu(self.settings.import_sources.len(), customized)
            }
            MenuTarget::ThemeFile(..) => vec![
                MenuEntry::Item(MenuCommand::EditTheme, true),
                MenuEntry::Item(MenuCommand::Reveal, true),
                MenuEntry::Item(MenuCommand::DeleteTheme, true),
            ],
            &MenuTarget::Shortcut(action) => {
                let has_keys = !self.current_keys(action).is_empty();
                shortcut_menu(has_keys, self.shortcut_customized(action))
            }
            MenuTarget::SearchResult(path, m) => {
                let g = &self.panels.global;
                let dir = m.is_none() && !g.engine.results.iter().any(|f| &f.path == path);
                let named = noto_editor::untitled_id(path).is_none();
                let inside = self.relative_path(path).is_some();
                search_result_menu((m.is_none(), dir, named, inside), g.replace_open)
            }
            MenuTarget::TreeTools => self.tree_tools_menu(),
            MenuTarget::TabList => (0..self.editor.tab_count())
                .map(|i| MenuEntry::Item(MenuCommand::ShowTab(i), true))
                .collect(),
            MenuTarget::LatexProblems => {
                let rc = [
                    MenuEntry::Separator,
                    MenuEntry::Item(MenuCommand::LatexRunRc, true),
                ];
                (0..self.latex_problem_count())
                    .map(|i| MenuEntry::Item(MenuCommand::LatexProblem(i), true))
                    .chain(rc.into_iter().filter(|_| self.latex_rc_skipped()))
                    .collect()
            }
            // 目录菜单不经过这里（`App::open_crumb_menu`）。
            MenuTarget::Folder => return,
        };

        // 菜单上显示的快捷键按菜单弹出的位置取：文件树中取文件树的键位，编辑区中取编辑区的键位，
        // 编辑 Markdown 时取 Markdown 的键位（「粘贴为纯文本」只在这里有键）。
        let context = match &target {
            MenuTarget::Tree(_) => Context::Tree,
            // 块把手菜单在可编辑的预览里弹出，键位按 Markdown 的算，写作命令的快捷键被关掉时
            // （分栏模式下 `markdown.shortcuts = false`）这些键不生效，菜单右侧也就不显示它们。
            MenuTarget::MarkdownBlock(..) if self.markdown_keys() => Context::Markdown,
            MenuTarget::Editor(_) | MenuTarget::Markdown(_) if self.markdown_keys() => {
                Context::Markdown
            }
            MenuTarget::Editor(_)
            | MenuTarget::Markdown(_)
            | MenuTarget::MarkdownBlock(..) => Context::Editor,
            MenuTarget::SearchResult(..) => Context::Panel,
            _ => Context::Other,
        };
        // 状态栏的菜单行为类似弹出式按钮：系统菜单把当前选中的项显示在被点击的位置上（可以超出
        // 窗口）；窗口内的菜单附在状态栏上方（见 `App::open_status_menu`）。
        #[cfg(target_os = "macos")]
        let at_checked = matches!(target, MenuTarget::Indent(_) | MenuTarget::LineEnding(_));
        // 拆分按钮的菜单：`at` 是菜单的右上角，菜单往左展开。
        let right_aligned = matches!(
            target,
            MenuTarget::TabList
                | MenuTarget::LatexProblems
                | MenuTarget::Locale
                | MenuTarget::NamedTheme(_)
                | MenuTarget::Whitespace
                | MenuTarget::BracketGuides(_)
                | MenuTarget::VimClipboard
                | MenuTarget::VimKey(_)
                | MenuTarget::StartupView
                | MenuTarget::Proxy
                | MenuTarget::DropFolder
                | MenuTarget::TreeSortOrder
                | MenuTarget::SearchStyle
                | MenuTarget::AutoSave
                | MenuTarget::CursorStyle(_)
                | MenuTarget::SmoothCaret
                | MenuTarget::Zoom
                | MenuTarget::BackgroundImage
                | MenuTarget::BackgroundFit
                | MenuTarget::TextWidth
                | MenuTarget::SplitPreviewPosition
                | MenuTarget::OutlinePosition
                | MenuTarget::DefaultLanguage
                | MenuTarget::Font(_)
                | MenuTarget::Tool(..)
        );
        // 设置中语言、字体等选项的菜单不窄于弹出它的控件。
        let control = match target {
            MenuTarget::Locale => Some(Setting::Language),
            MenuTarget::Whitespace => Some(Setting::RenderWhitespace),
            MenuTarget::BracketGuides(setting) => Some(setting),
            MenuTarget::VimClipboard => Some(Setting::VimClipboard),
            MenuTarget::VimKey(c) => Some(Setting::VimKey(c)),
            MenuTarget::StartupView => Some(Setting::StartupView),
            MenuTarget::Proxy => Some(Setting::Proxy),
            MenuTarget::DropFolder => Some(Setting::DropFolder),
            MenuTarget::TreeSortOrder => Some(Setting::TreeSortOrder),
            MenuTarget::SearchStyle => Some(Setting::FindInFiles),
            MenuTarget::AutoSave => Some(Setting::AutoSave),
            MenuTarget::CursorStyle(setting) => Some(setting),
            MenuTarget::SmoothCaret => Some(Setting::SmoothCaret),
            MenuTarget::Zoom => Some(Setting::Zoom),
            MenuTarget::BackgroundImage => Some(Setting::BackgroundImage),
            MenuTarget::BackgroundFit => Some(Setting::BackgroundFit),
            MenuTarget::TextWidth => Some(Setting::TextWidth),
            MenuTarget::SplitPreviewPosition => Some(Setting::SplitPreviewPosition),
            MenuTarget::OutlinePosition => Some(Setting::OutlinePosition),
            MenuTarget::DefaultLanguage => Some(Setting::DefaultLanguage),
            MenuTarget::Font(setting) => Some(setting),
            _ => None,
        };
        let min_width = control
            .and_then(|setting| self.settings_layout().row(setting).map(|row| row.control.w))
            .unwrap_or(0.0);

        // 菜单项是否打勾、显示什么取决于目标，因此先记录目标，再准备菜单项。
        let recent = if target == MenuTarget::Project {
            self.state
                .recent
                .iter()
                .take(noto_config::RECENT_IN_MENU)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        self.overlays.context_menu = Some(ContextMenu {
            target,
            entries: entries.clone(),
            recent,
            popup: None,
        });
        self.set_hover(Hover::None);

        // 没有系统菜单（macOS 以外的平台，以及没有窗口的测试中），或者需要顶部横排图标网格的
        // 块把手菜单：统一在窗口里自绘，由应用自己处理悬停、点击和按键。
        let use_popup = !cfg!(target_os = "macos")
            || self.window.handle.is_none()
            || matches!(
                self.overlays.context_menu.as_ref().map(|m| &m.target),
                Some(MenuTarget::MarkdownBlock(..))
            );
        if use_popup {
            let rows = self.popup_rows(&entries, context, &mut 0);
            if let Some(menu) = &mut self.overlays.context_menu {
                let mut popup = PopupMenu::new(rows, at, right_aligned);
                popup.min_width = min_width;
                menu.popup = Some(popup);
            }
            self.update_cursor_icon();
            self.request_redraw();
            return;
        }

        #[cfg(target_os = "macos")]
        let prepared = self.prepare_menu(&entries, context, &mut 0);

        // 菜单打开期间系统在跟踪菜单事件，窗口不会重绘，因此先把选中的行同步绘制一次，
        // 再弹出菜单。
        self.paint_now();

        #[cfg(target_os = "macos")]
        if let Some(window) = self.window.handle.clone() {
            let items: Vec<_> = prepared
                .iter()
                .map(|p| p.as_ref().map(Prepared::item))
                .collect();
            // 界面的逻辑像素乘以界面缩放倍数得到 `AppKit` 的点。
            let zoom = f64::from(self.zoom());
            let at = (f64::from(at.0) * zoom, f64::from(at.1) * zoom);
            let place = crate::macos::MenuPlace {
                at,
                at_checked,
                right_aligned,
                min_width: f64::from(min_width) * zoom,
            };
            crate::macos::popup_menu(&window, &items, place);
            // 菜单关闭后才返回，系统跟踪菜单时收走了这次按下的松开：它保持的布局到此结束。
            self.end_pane_hold_after_press();
        }
    }

    /// 文件树工具栏「⋯」的菜单：列出收起的各个工具，按工具栏中的顺序排列。
    pub(super) fn tree_tools_menu(&self) -> Vec<MenuEntry> {
        crate::layout::folded_tools(self.hits.tree_tools.len())
            .iter()
            .map(|&tool| {
                let command = match tool {
                    TreeTool::NewFile => MenuCommand::NewFile,
                    TreeTool::NewFolder => MenuCommand::NewFolder,
                    TreeTool::Refresh => MenuCommand::TreeRefresh,
                    TreeTool::CollapseAll => MenuCommand::TreeCollapseAll,
                    TreeTool::Locate => MenuCommand::TreeLocate,
                };
                MenuEntry::Item(command, true)
            })
            .collect()
    }

    /// 处理对项目名的点击：在项目名下方弹出最近项目菜单。
    pub(in crate::app) fn open_project_menu(&mut self) {
        let hit = self.hits.project;
        self.open_button_menu(MenuButton::Project, MenuTarget::Project, menu_below(hit));
    }

    /// 从按钮 `button` 上弹出 `target` 的菜单（在 `at` 处，见 [`App::open_context_menu`]）：系统
    /// 菜单开着期间按钮画成按下的样子，菜单关掉以后还原。
    pub(in crate::app) fn open_button_menu(
        &mut self,
        button: MenuButton,
        target: MenuTarget,
        at: (f32, f32),
    ) {
        self.overlays.menu_button = Some(button);
        self.open_context_menu(target, at);
        // 系统菜单关掉以后才返回；窗口内的菜单还开着，关掉时再放开按钮。
        if self.popup().is_none() {
            self.overlays.menu_button = None;
        }
        self.request_redraw();
    }

    /// 立即同步绘制一帧，不等待下一轮事件循环；画法与平常的一帧相同（见 `App::prepare_frame`）。
    pub(in crate::app) fn paint_now(&mut self) {
        self.prepare_frame();
        if let Some(mut renderer) = self.frame.renderer.take() {
            self.declare_base(&mut renderer);
            self.draw_scrolled(&mut renderer);
            self.frame.renderer = Some(renderer);
        }
    }
}
