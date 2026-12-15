//! 执行键位表中的命令。
//!
//! 快捷键和命令面板都经由 [`App::run_action`] 执行，每个命令只有一处实现。

use noto_core::transform::{Case, JsonLayout};
use noto_editor::panes::Axis;
use noto_editor::{Command, EntryKind, FoldCommand};
use noto_preview::markdown::paragraph::Kind;
use winit::keyboard::NamedKey;

use super::*;
use crate::keymap::{Action, Context};
use crate::layout::{PanelButton, SearchButton, SettingsPage, SidebarView};

impl App {
    /// 执行 `action`，返回是否已处理。
    ///
    /// 当前上下文无法执行时（例如查找条未打开时的「替换这一处」）返回 `false`，
    /// 按键事件交还给焦点所在的控件继续处理。
    pub(in crate::app) fn run_action(&mut self, action: Action) -> bool {
        use Action::*;

        if !self.action_available(action) {
            return false;
        }
        if self.run_field_action(action) {
            return true;
        }
        let editing = |app: &mut App, command: Command| {
            if app.editor.active.is_some() {
                app.focus = Focus::Editor;
                app.run(command);
            }
        };
        let panel = self.key_context() == Context::Panel;
        // Vim 的普通与可视模式下，撤销、重做、复制、剪切、粘贴由 Vim 层按对应的命令执行。
        let vim_keys = if self.vim.is_some() && self.focus == Focus::Editor
        {
            self.vim_equivalent(action)
        } else {
            None
        };

        match action {
            ShowCommands => self.toggle_palette(),
            QuickOpen => {
                if self.overlays.picker.open
                    && self.picker_in_text_mode()
                    && !self.picker_lists_commands()
                    && !self.picker_lists_symbols()
                {
                    self.close_picker();
                } else {
                    self.open_picker();
                }
            }
            // 和 `⌘P` 一样，已经在列符号时再按一次关掉。
            GoToSymbol if self.overlays.picker.open && self.picker_lists_symbols() => {
                self.close_picker()
            }
            GoToSymbol => self.open_symbols(),
            GoToLine => self.open_goto(),
            GoToDefinition => self.go_to_definition(),
            OpenLink => self.open_caret_link(),
            FindReferences => self.find_references(),
            GoBack => self.navigate_history(false),
            GoForward => self.navigate_history(true),
            Settings => self.open_settings(),
            ExportSettings => self.pick(Pick::ExportSettings),
            ImportSettings => self.pick(Pick::ImportSettings),
            RecentNotices => self.open_notice_history(),
            KeyboardShortcuts => {
                self.open_settings();
                self.settings_show_page(SettingsPage::Keys);
            }
            RecordKeys if self.settings.open => self.toggle_recording(),
            RecordKeys => return false,

            NewFile => self.new_file(),
            NewWindow => self.new_window(None),
            ReloadFromDisk => self.reload_from_disk(),
            OpenFile => self.pick(Pick::Open),
            OpenFolder => self.choose_folder_to_open(),
            AddFolder => self.ask_add_folder(),
            SaveProjectAs => self.ask_save_project(),
            OpenProject => self.pick(Pick::OpenProject),
            OpenRecent => self.open_recent_folders(),
            ClearRecent => self.ask_clear_recent(),
            OpenRecentFile => self.open_recent_files(),
            Save => self.save_active(),
            SaveWithoutFormatting => self.save_active_as_is(),
            SaveAll => self.save_all(),
            SaveAs => {
                if let Some(id) = self.editor.active().map(|doc| doc.id) {
                    self.pick(Pick::SaveAs(id));
                }
            }
            CloseTab => {
                if let Some(index) = self.editor.active {
                    self.close_tab(index);
                }
            }
            CloseOtherTabs => {
                if let Some(id) = self.editor.active().map(|d| d.id) {
                    let others = self.editor.tabs().iter().map(|d| d.id);
                    self.close_tabs(others.filter(|&other| other != id).collect());
                }
            }
            CloseAllTabs => {
                let all = self.editor.tabs().iter().map(|d| d.id).collect();
                self.close_tabs(all);
            }
            ReopenClosed => self.reopen_closed(),
            SplitRight => self.split_editor(Axis::Row),
            SplitDown => self.split_editor(Axis::Column),
            MoveToSplitRight => self.move_to_split(Axis::Row),
            MoveToSplitDown => self.move_to_split(Axis::Column),
            MoveToNewWindow => self.move_tabs_to_new_window(&self.tab_selection()),
            Unsplit => self.unsplit_editor(),
            NextPane => self.cycle_pane(true),
            PreviousPane => self.cycle_pane(false),
            ToggleExpandedPane => self.toggle_expanded_pane(),
            NextTab => self.cycle_tab(true),
            PreviousTab => self.cycle_tab(false),
            FocusTab1 | FocusTab2 | FocusTab3 | FocusTab4 | FocusTab5 | FocusTab6 | FocusTab7
            | FocusTab8 | FocusTab9 => {
                if let Some(index) = action.tab_index() {
                    self.focus_tab_number(index);
                }
            }
            SwitchTab => self.switch_tab(true),
            SwitchTabBack => self.switch_tab(false),
            CloseFolder => self.close_folder(),
            // 只有一个窗口，关闭窗口就是退出，未保存的内容按退出的流程备份或询问。
            CloseWindow => self.request_close_window(),
            CopyPath | CopyRelativePath | CopyActivePath | CopyFileName => {
                self.copy_path_action(action)
            }
            RevealInFinder | RevealActiveFile => match self.reveal_action_path(action) {
                Ok(path) => self.reveal_in_file_manager(&path),
                Err(message) => self.flash(message),
            },
            CopyAsPrompt => {
                let paths = self
                    .editor
                    .workspace
                    .as_ref()
                    .map_or_else(Vec::new, noto_editor::Workspace::selection);
                self.copy_as_prompt(paths);
            }
            CopyKeyPath => self.copy_key_path(),
            CopyReference => self.copy_reference(false),
            CopyAbsoluteReference => self.copy_reference(true),
            RevealActiveInTree => self.locate_active_in_tree(),
            Restart => self.restart(),
            Quit => self.ask_quit(),

            Undo | Redo | Cut | Copy | Paste if vim_keys.is_some() => {
                self.vim_feed(vim_keys.unwrap_or_default());
            }
            Undo => editing(self, Command::Undo),
            Redo => editing(self, Command::Redo),
            // 文件树中剪切选中的文件或目录：粘贴到文件树时移过去。
            Cut if self.focus == Focus::Tree => {
                let paths = self.tree_targets();
                if paths.is_empty() {
                    return false;
                }
                self.cut_entries(&paths);
            }
            Cut => self.copy(true),
            // 文件树中复制选中的文件或目录本身，可以粘贴到系统文件管理器、文件树或
            // Markdown 文档中。
            Copy if self.focus == Focus::Tree => {
                let paths = self.tree_targets();
                if paths.is_empty() {
                    return false;
                }
                self.copy_entries(&paths);
            }
            Copy => self.copy(false),
            Paste => self.paste(),
            SelectAll if self.focus == Focus::Results => {
                self.focus = Focus::GlobalQuery;
                self.run_field_action(SelectAll);
            }
            SelectAll if self.focus == Focus::SearchDock => {
                self.focus = Focus::SearchDialog;
                self.run_field_action(SelectAll);
            }
            SelectAll if matches!(self.focus, Focus::Outline | Focus::Settings) => {}
            SelectAll if self.markdown_focused() => self.markdown_select_all(),
            SelectAll if self.table_focused() => self.table_select_all(),
            SelectAll if self.focus == Focus::Tree => {
                if let Some(ws) = &mut self.editor.workspace {
                    ws.select_all();
                }
            }
            SelectAll if self.hex_active() => self.select_all_hex(),
            SelectAll => editing(self, Command::SelectAll),
            // 语言没有任何注释写法（纯文本、日志、CSV）：说明一声，不是没反应。
            ToggleComment
                if (self.editor.active()).is_some_and(|doc| {
                    let language = doc.highlighter.language();
                    language.line_comments.is_empty() && language.block_comments.is_empty()
                }) =>
            {
                let name = self.editor.active().map(|d| d.highlighter.language().name);
                self.flash(noto_i18n::t!(
                    "editor-no-comment",
                    language = name.unwrap_or_default()
                ));
            }
            ToggleComment => editing(self, Command::ToggleComment),
            ToggleBlockComment => editing(self, Command::ToggleBlockComment),
            MarkdownBold => self.live_format("**"),
            MarkdownItalic => self.live_format("*"),
            MarkdownCode => self.live_format("`"),
            MarkdownStrikethrough => self.live_format("~~"),
            MarkdownHighlight => self.live_format("=="),
            MarkdownHeading1 => self.markdown_paragraph(Kind::Heading(1)),
            MarkdownHeading2 => self.markdown_paragraph(Kind::Heading(2)),
            MarkdownHeading3 => self.markdown_paragraph(Kind::Heading(3)),
            MarkdownHeading4 => self.markdown_paragraph(Kind::Heading(4)),
            MarkdownHeading5 => self.markdown_paragraph(Kind::Heading(5)),
            MarkdownHeading6 => self.markdown_paragraph(Kind::Heading(6)),
            MarkdownParagraph => self.markdown_paragraph(Kind::Heading(0)),
            MarkdownQuote => self.markdown_paragraph(Kind::Quote),
            MarkdownOrderedList => self.markdown_paragraph(Kind::Ordered),
            MarkdownBulletList => self.markdown_paragraph(Kind::Bullet),
            MarkdownToggleTask => self.markdown_toggle_task(),
            MarkdownCodeBlock => self.markdown_fenced("```"),
            MarkdownMathBlock => self.markdown_fenced("$$"),
            MarkdownTable => self.markdown_table(),
            MarkdownLink => self.markdown_link(false),
            MarkdownImage => self.markdown_link(true),
            MarkdownFocusMode => self.settings_toggle(crate::layout::Setting::MarkdownFocus),
            LatexFocusMode => self.settings_toggle(crate::layout::Setting::LatexFocus),
            MarkdownPastePlain => self.paste_plain(),
            MarkdownTypewriterMode => {
                self.settings_toggle(crate::layout::Setting::MarkdownTypewriter);
            }
            DeleteLine => editing(self, Command::DeleteLine),
            DeleteAllLeft => editing(self, Command::DeleteToLineStart),
            CursorLeft => self.press_editor_key(NamedKey::ArrowLeft),
            CursorRight => self.press_editor_key(NamedKey::ArrowRight),
            CursorUp => self.press_editor_key(NamedKey::ArrowUp),
            CursorDown => self.press_editor_key(NamedKey::ArrowDown),
            CursorHome => self.press_editor_key(NamedKey::Home),
            CursorEnd => self.press_editor_key(NamedKey::End),
            CursorLineStart | CursorLineEnd => {
                let extend = self.pointer.modifiers.shift_key();
                self.run_key_command(if action == CursorLineStart {
                    Command::WholeLineStart { extend }
                } else {
                    Command::WholeLineEnd { extend }
                });
            }
            CursorParagraphUp => self.run_key_command(Command::ParagraphUp { extend: false }),
            CursorParagraphDown => self.run_key_command(Command::ParagraphDown { extend: false }),
            SelectParagraphUp => self.run_key_command(Command::ParagraphUp { extend: true }),
            SelectParagraphDown => self.run_key_command(Command::ParagraphDown { extend: true }),
            DeleteLeft => self.press_editor_key(NamedKey::Backspace),
            DeleteRight => self.press_editor_key(NamedKey::Delete),
            DeleteAllRight => editing(self, Command::DeleteToLineEnd),
            CutToLineEnd => self.cut_to_line_end(),
            TransposeLetters => editing(self, Command::TransposeChars),
            InsertLineBreak => editing(self, Command::LineBreakInsert),
            InsertLineBelow => editing(self, Command::OpenLine { below: true }),
            InsertLineAbove => editing(self, Command::OpenLine { below: false }),
            ScrollToCenter => self.recenter_caret(),
            IndentLines => editing(self, Command::IndentLines),
            OutdentLines => editing(self, Command::Outdent),
            MoveLinesUp => editing(self, Command::MoveLines { down: false }),
            MoveLinesDown => editing(self, Command::MoveLines { down: true }),
            CopyLinesUp => editing(self, Command::CopyLines { down: false }),
            CopyLinesDown => editing(self, Command::CopyLines { down: true }),
            JoinLines => editing(self, Command::JoinLines),
            ExpandSelection => editing(self, Command::ExpandSelection),
            ShrinkSelection => editing(self, Command::ShrinkSelection),
            AddCursorAbove => self.add_cursor_vertically(false),
            AddCursorBelow => self.add_cursor_vertically(true),
            AddNextOccurrence => self.add_next_occurrence(false),
            SkipToNextOccurrence => self.add_next_occurrence(true),
            SelectAllOccurrences => self.select_all_occurrences(),
            // 只有一个光标时不处理，`Esc` 交给编辑区（关闭查找条、收起选区）。
            // 表格上的 `Esc`：只留当前格。
            RemoveSecondaryCursors if self.table_focused() => {
                return self.table_key(
                    &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape),
                    false,
                );
            }
            RemoveSecondaryCursors => return self.remove_secondary_cursors(),
            AddCursorsToLineEnds => self.add_cursors_to_line_ends(),
            CursorUndo => self.step_cursors(false),
            CursorRedo => self.step_cursors(true),
            ColumnSelectUp => self.extend_columns(0, -1),
            ColumnSelectDown => self.extend_columns(0, 1),
            ColumnSelectLeft => self.extend_columns(-1, 0),
            ColumnSelectRight => self.extend_columns(1, 0),
            // 查找条没开着时不处理，`⌥↩` 交给编辑区（换行）。
            SelectAllMatches => return self.select_all_matches(),
            JumpToBracket => editing(self, Command::JumpToBracket),
            TransformToUppercase => editing(self, Command::ChangeCase(Case::Upper)),
            TransformToLowercase => editing(self, Command::ChangeCase(Case::Lower)),
            TransformToTitlecase => editing(self, Command::ChangeCase(Case::Title)),
            SortLinesAscending => editing(self, Command::SortLines { descending: false }),
            SortLinesDescending => editing(self, Command::SortLines { descending: true }),
            TrimTrailingWhitespace => editing(self, Command::TrimTrailingWhitespace),
            UnescapeUnicode | EscapeUnicode => {
                // 所有选区都是空的才转换整个文件，否则只转换选中的部分。
                let whole = (self.editor.active())
                    .is_some_and(|d| d.selections().0.iter().all(|s| s.is_empty()));
                editing(
                    self,
                    if action == UnescapeUnicode {
                        Command::UnescapeUnicode { whole }
                    } else {
                        Command::EscapeUnicode { whole }
                    },
                );
            }
            PrettyPrintJson => self.reformat_json(JsonLayout::Pretty),
            MinifyJson => self.reformat_json(JsonLayout::Compact),
            IndentUsingSpaces => self.use_indent(false),
            IndentUsingTabs => self.use_indent(true),
            ConvertIndentationToSpaces => self.convert_indentation(false),
            ConvertIndentationToTabs => self.convert_indentation(true),
            DetectIndentation => self.detect_indentation(),
            ChangeEndOfLine => self.open_line_ending_menu(),
            ChangeLanguageMode => self.open_language_menu(),
            Fold => self.run_fold(FoldCommand::Fold),
            Unfold => self.run_fold(FoldCommand::Unfold),
            ToggleFold => self.run_fold(FoldCommand::Toggle),
            FoldRecursively => self.run_fold(FoldCommand::FoldRecursively),
            UnfoldRecursively => self.run_fold(FoldCommand::UnfoldRecursively),
            FoldAll => self.run_fold(FoldCommand::FoldAll),
            UnfoldAll => self.run_fold(FoldCommand::UnfoldAll),
            FoldLevel1 => self.run_fold(FoldCommand::FoldLevel(1)),
            FoldLevel2 => self.run_fold(FoldCommand::FoldLevel(2)),
            FoldLevel3 => self.run_fold(FoldCommand::FoldLevel(3)),
            FoldLevel4 => self.run_fold(FoldCommand::FoldLevel(4)),
            FoldLevel5 => self.run_fold(FoldCommand::FoldLevel(5)),
            FoldLevel6 => self.run_fold(FoldCommand::FoldLevel(6)),
            FoldLevel7 => self.run_fold(FoldCommand::FoldLevel(7)),
            ToggleBookmark => self.toggle_bookmark(),
            NextBookmark => self.cycle_bookmark(true),
            PreviousBookmark => self.cycle_bookmark(false),
            ListBookmarks => self.list_bookmarks(),
            Backlinks => self.show_backlinks(),
            RoamNote => self.roam_note(),
            TodayNote => self.open_today_note(),
            YesterdayNote => self.open_daily_offset(-1),
            TomorrowNote => self.open_daily_offset(1),
            ShowGraph => self.show_graph(),
            ShowTags => self.show_tags(),
            ShowCalendar => self.show_calendar(),
            ClearBookmarks => self.clear_bookmarks(),
            Format => self.format_active(),
            FormatSelection => {
                if self.editor.active().is_some_and(|d| d.selection.is_empty()) {
                    self.flash(noto_i18n::t!("cmd-no-selection"));
                } else {
                    self.format_selection();
                }
            }
            Fix => self.fix_active(),
            // 文件树中 `⌘F` 是文件树的过滤框。
            Find if matches!(self.focus, Focus::Tree | Focus::TreeFilter) => {
                self.open_tree_filter()
            }
            Find => self.open_search(false),
            Replace => self.open_search(true),
            FindNext => self.find_again(false),
            FindPrevious => self.find_again(true),
            HighlightWord => return self.toggle_word_highlight(),
            // 没有高亮时不处理，`⇧Esc` 按 `Esc` 关闭查找条、收起选区。
            ClearWordHighlights if self.word_highlights.is_empty() => return false,
            ClearWordHighlights => {
                self.word_highlights.clear();
                self.request_redraw();
            }
            ReplaceOne if self.bars.find.open => self.replace_current(),
            ReplaceAll if self.bars.find.open => self.replace_all(),
            ReplaceOne | ReplaceAll => return false,
            ToggleCase | ToggleWord | ToggleRegex
                if matches!(self.focus, Focus::SearchDialog | Focus::SearchMask) =>
            {
                self.toggle_search_dialog_option(match action {
                    ToggleCase => PanelButton::Case,
                    ToggleWord => PanelButton::Word,
                    _ => PanelButton::Regex,
                })
            }
            ToggleCase | ToggleWord | ToggleRegex if panel => {
                self.press_panel_button(match action {
                    ToggleCase => PanelButton::Case,
                    ToggleWord => PanelButton::Word,
                    _ => PanelButton::Regex,
                })
            }
            ToggleCase | ToggleWord | ToggleRegex if self.bars.find.open => self
                .press_search_button(match action {
                    ToggleCase => SearchButton::Case,
                    ToggleWord => SearchButton::Word,
                    _ => SearchButton::Regex,
                }),
            ToggleCase | ToggleWord | ToggleRegex => return false,
            FilterLines => {
                if !self.bars.find.open {
                    self.open_search(false);
                }
                self.press_search_button(SearchButton::Filter);
            }
            FindInFiles if self.search_style() == noto_config::SearchStyle::Dialog => {
                self.open_search_dialog()
            }
            FindInFiles => self.open_global_search(false),
            OpenSearchDialog if self.focus.in_panel() => self.open_search_dialog_from_panel(),
            OpenSearchDialog => self.open_search_dialog(),
            ReplaceInFiles => self.open_global_search(true),
            ReplaceAllInFiles => self.ask_replace_all(),
            NextResult => self.next_result(false),
            PreviousResult => self.next_result(true),

            RenameFile | DeleteFile | DeleteFilePermanently | FindInFolder => {
                let Some(path) = self.shortcut_target() else {
                    return false;
                };
                match action {
                    RenameFile => self.start_rename(&path),
                    FindInFolder => self.find_in_folder(&path),
                    // 文件树里删除选中的各项。
                    _ if self.focus == Focus::Tree => {
                        let paths = self.tree_targets();
                        self.ask_delete_all(paths, action == DeleteFilePermanently);
                    }
                    _ => self.ask_delete_all(vec![path], action == DeleteFilePermanently),
                }
            }
            OpenSelected => self.open_selected(false),
            PreviewSelected => self.open_selected(true),

            ToggleSidebar => self.toggle_sidebar(),
            FocusSidebar => self.focus_sidebar(),
            ShowFiles => self.show_files(),
            IncreaseFontSize => self.step_font_size(Some(true)),
            DecreaseFontSize => self.step_font_size(Some(false)),
            ResetFontSize => self.step_font_size(None),
            ZoomIn => self.step_zoom(Some(true)),
            ZoomOut => self.step_zoom(Some(false)),
            ResetZoom => self.step_zoom(None),
            ToggleFullScreen => self.toggle_fullscreen(),
            ToggleAlwaysOnTop => self.toggle_always_on_top(),
            ThemeAuto => self.set_theme_choice(ThemeChoice::Auto),
            ThemeLight => self.set_theme_choice(ThemeChoice::Light),
            ThemeDark => self.set_theme_choice(ThemeChoice::Dark),
            ToggleStickyScroll => self.settings_toggle(crate::layout::Setting::StickyScroll),
            ToggleVimMode => self.settings_toggle(crate::layout::Setting::VimMode),
            TogglePreview => self.toggle_preview(),
            ShowPreviewSource => self.choose_preview_mode(noto_editor::PreviewMode::Source),
            ShowPreviewSplit => self.choose_preview_mode(noto_editor::PreviewMode::Split),
            ShowPreviewOnly => self.choose_preview_mode(noto_editor::PreviewMode::Preview),
            ToggleReadOnly => self.toggle_read_only(),
            ToggleReadOnlyAll => self.set_read_only_all(!self.editor.all_locked()),
            ToggleWordWrap => self.settings_toggle(crate::layout::Setting::WordWrap),
            ToggleLineNumbers => self.settings_toggle(crate::layout::Setting::LineNumbers),
            ToggleStatusBar => self.settings_toggle(crate::layout::Setting::StatusBar),
            // 其他选项都按「全部显示」切换；再次切换时不显示。
            ToggleWhitespace => {
                use noto_config::RenderWhitespace::{All, None};
                let all = self.config.render_whitespace == Some(All);
                self.set_render_whitespace(if all { None } else { All });
            }
            ToggleMinimap => self.settings_toggle(crate::layout::Setting::Minimap),
            ShowOutline => self.show_outline(),
            SendHttpRequest => return self.send_http_request(None),
            InstallShellCommand => self.install_shell_command(),
            UninstallShellCommand => self.uninstall_shell_command(),
        }
        self.request_redraw();
        true
    }

    /// 复制路径、相对路径或文件名：文件树和搜索结果有焦点时取其中选中的各项，
    /// 否则（以及「复制当前文件路径」）取当前标签所代表的文件。
    fn copy_path_action(&mut self, action: Action) {
        let active_only = action == Action::CopyActivePath;
        let from_editor =
            active_only || !matches!(self.focus, Focus::Tree | Focus::Results);
        let paths: Vec<PathBuf> = if from_editor {
            self.editor
                .active()
                .and_then(|doc| self.document_file_target(doc.id))
                .map(Path::to_owned)
                .into_iter()
                .collect()
        } else {
            self.shortcut_target().into_iter().collect()
        };
        match paths.as_slice() {
            [] if active_only => self.flash(noto_i18n::t!("cmd-no-file-for-tab")),
            [] => self.flash(noto_i18n::t!("cmd-no-selected-file")),
            paths if action == Action::CopyFileName => self.copy_file_names(paths),
            paths => self.copy_paths(paths, action == Action::CopyRelativePath),
        }
    }

    /// 「在文件管理器中显示」所指的文件：文件树和搜索结果有焦点时取其中选中的一项，
    /// 否则取当前标签所代表的文件；没有时返回提示文字。
    fn reveal_action_path(&self, action: Action) -> Result<PathBuf, &'static str> {
        match (action, self.focus) {
            (Action::RevealInFinder, Focus::Tree | Focus::Results) => self
                .shortcut_target()
                .ok_or(noto_i18n::t!("cmd-no-selected-file")),
            _ => {
                if let Some(path) = self
                    .editor
                    .active()
                    .and_then(|doc| self.document_reveal_path(doc.id))
                {
                    return Ok(path.to_path_buf());
                }
                if action == Action::RevealActiveFile {
                    Err(noto_i18n::t!("cmd-no-file-for-tab"))
                } else {
                    Err(noto_i18n::t!("cmd-no-selected-file"))
                }
            }
        }
    }

    /// 命令当前是否可用。
    pub(in crate::app) fn action_available(&self, action: Action) -> bool {
        match action {
            Action::ToggleAlwaysOnTop => return self.can_toggle_always_on_top(),
            // 焦点不在文件树或没有选中项时不可用：快捷键不被占用，交给其他控件处理。
            Action::CopyAsPrompt => {
                return self.focus == Focus::Tree
                    && self
                        .editor
                        .workspace
                        .as_ref()
                        .is_some_and(|ws| ws.current_path().is_some());
            }
            Action::ShowPreviewSource | Action::ShowPreviewSplit | Action::ShowPreviewOnly => {
                return self.editor.active().is_some_and(|doc| doc.can_preview());
            }
            // 可编辑的预览中 `⇧↩`、`⌘↩` 另有用途（段内换行、勾选任务项、表格加行），交给预览。
            Action::InsertLineBelow | Action::InsertLineAbove if self.markdown_live() => {
                return false;
            }
            // 写作命令只在编辑 Markdown 时可用；其余位置同一个键执行其他命令。专注、打字机模式
            // 不受 `markdown.shortcuts` 影响。
            Action::MarkdownFocusMode | Action::MarkdownTypewriterMode => {
                if !self.markdown_writing() {
                    return false;
                }
            }
            Action::LatexFocusMode if !self.writes_source(noto_editor::PreviewKind::Latex) => {
                return false;
            }
            action if action.markdown_only() && !self.markdown_keys() => return false,
            // 只在 `.http` 请求文件中可用；其余文件中同一个键执行其他命令。
            Action::SendHttpRequest if !self.active_is_http() => return false,
            // 窗格的命令只在有东西可拆、可换时可用，否则同一个键执行其他命令。
            Action::SplitRight | Action::SplitDown if self.editor.active.is_none() => {
                return false;
            }
            Action::MoveToSplitRight | Action::MoveToSplitDown
                if self.editor.active.is_none() || self.editor.tab_count() < 2 =>
            {
                return false;
            }
            Action::MoveToNewWindow
                if !self
                    .editor
                    .active()
                    .is_some_and(crate::app::workspace::tab_windows::movable) =>
            {
                return false;
            }
            Action::Unsplit
            | Action::NextPane
            | Action::PreviousPane
            | Action::ToggleExpandedPane
                if !self.editor.panes.is_split() =>
            {
                return false;
            }
            // Windows 安装包、deb 包已经把 `winc` 放进 `PATH`，没有要安装的。
            Action::InstallShellCommand | Action::UninstallShellCommand
                if crate::shell_command::placement().is_none() =>
            {
                return false;
            }
            _ => {}
        }
        true
    }

    /// 打开文件树中选中的条目：目录切换展开状态，文件在编辑区打开，选中了多项时打开其中的
    /// 各个文件。
    ///
    /// `keep_focus` 为真时焦点保留在文件树，便于继续用方向键选择下一项。
    fn open_selected(&mut self, keep_focus: bool) {
        let Some(ws) = &self.editor.workspace else {
            return;
        };
        if ws.multi_selected() {
            self.open_tree_selection();
            return;
        }
        let Some(index) = ws.selected else {
            return;
        };
        let entry = &ws.rows()[index];
        if entry.kind == EntryKind::Dir {
            self.set_dir_expanded(index, None);
            return;
        }
        let path = entry.path.clone();
        self.editor.choose_spelling(&path);
        self.open_path(&path);
        if keep_focus {
            self.focus = Focus::Tree;
        }
    }

    /// 将焦点移到侧栏（`⌘0`）：侧栏已收起时先展开，焦点落在当前显示的视图上。
    fn focus_sidebar(&mut self) {
        if !self.panels.sidebar.visible {
            self.set_sidebar(true);
        }
        self.focus = match self.panels.sidebar.view {
            SidebarView::Files => Focus::Tree,
            SidebarView::Search => Focus::GlobalQuery,
            SidebarView::Calendar => Focus::Tree,
        };
    }
}
