//! 菜单命令的标题：按命令给出界面上显示的文字。

use noto_i18n::t;

use super::*;

/// 返回菜单项的标题；带数据的项（最近的目录、工作树）由调用方给出标题，这里返回空串。
pub(super) fn command_label(command: MenuCommand) -> &'static str {
    match command {
        MenuCommand::NewFile => t!("menu-new-file"),
        MenuCommand::NewFolder => t!("menu-new-folder"),
        MenuCommand::AddFolder => t!("cmd-add-folder"),
        MenuCommand::RemoveFolder => t!("menu-remove-folder"),
        MenuCommand::RenameGroup => t!("menu-rename-group"),
        MenuCommand::RenameRecent => t!("menu-recent-rename"),
        MenuCommand::OpenRecentEntry(false) => t!("common-open"),
        MenuCommand::OpenRecentEntry(true) => t!("menu-open-in-new-window"),
        MenuCommand::RemoveRecentEntry => t!("menu-remove-from-recent"),
        MenuCommand::SaveProjectAs => t!("cmd-save-project-as"),
        MenuCommand::OpenProject => t!("cmd-open-project"),
        MenuCommand::SaveProject => t!("menu-save-project"),
        MenuCommand::OpenGroup(_) => t!("menu-open-group"),
        MenuCommand::GroupFolder(..) => "",
        MenuCommand::OpenWithDefaultApp => t!("common-open-with-default-app"),
        MenuCommand::Reveal => crate::system::reveal_label(),
        MenuCommand::OpenInNewWindow => t!("menu-open-in-new-window"),
        MenuCommand::FindInFolder => t!("cmd-find-in-folder"),
        MenuCommand::CopyPath => t!("cmd-copy-path"),
        MenuCommand::CopyRelativePath => t!("cmd-copy-relative-path"),
        MenuCommand::CopyFileName => t!("cmd-copy-file-name"),
        MenuCommand::CopyAsPrompt => t!("menu-copy-as-prompt"),
        MenuCommand::CopyReference => t!("cmd-copy-reference"),
        MenuCommand::Rename => t!("cmd-rename-file"),
        MenuCommand::Delete => t!("cmd-delete-file"),
        MenuCommand::Save => t!("cmd-save"),
        MenuCommand::SaveAs => t!("cmd-save-as"),
        MenuCommand::Close => t!("common-close"),
        MenuCommand::CloseOthers => t!("cmd-close-other-tabs"),
        MenuCommand::SplitRight => t!("cmd-split-right"),
        MenuCommand::SplitDown => t!("cmd-split-down"),
        MenuCommand::MoveToSplitRight => t!("cmd-move-to-split-right"),
        MenuCommand::MoveToSplitDown => t!("cmd-move-to-split-down"),
        MenuCommand::MoveToNewWindow => t!("cmd-move-to-new-window"),
        MenuCommand::CloseRight => t!("menu-close-tabs-right"),
        MenuCommand::CloseLeft => t!("menu-close-tabs-left"),
        MenuCommand::OpenFiles => t!("cmd-open-selected"),
        MenuCommand::CloseSaved => t!("menu-close-saved-tabs"),
        MenuCommand::ReadOnly(true) => t!("menu-set-read-only"),
        MenuCommand::ReadOnly(false) => t!("menu-clear-read-only"),
        MenuCommand::ReadOnlyAll(true) => t!("menu-set-read-only-all"),
        MenuCommand::ReadOnlyAll(false) => t!("menu-clear-read-only-all"),
        MenuCommand::ShortcutChange => t!("menu-shortcut-change"),
        MenuCommand::ShortcutAdd => t!("menu-shortcut-add"),
        MenuCommand::ShortcutRemove => t!("menu-shortcut-remove"),
        MenuCommand::ShortcutReset => t!("menu-shortcut-reset"),
        MenuCommand::KeymapPreset(preset) => preset.title(),
        MenuCommand::ResetAllShortcuts => t!("menu-shortcuts-reset-all"),
        MenuCommand::ImportThemeFile => t!("theme-import-file"),
        MenuCommand::ImportTheme(_) => "",
        MenuCommand::EditTheme => t!("menu-edit-theme"),
        MenuCommand::DeleteTheme => t!("menu-delete-theme"),
        MenuCommand::CloseAll => t!("cmd-close-all-tabs"),
        MenuCommand::RevealInTree => t!("menu-reveal-in-tree"),
        MenuCommand::LatexRunRc => t!("latex-rc-run"),
        MenuCommand::ClearRecent => t!("menu-clear-recent"),
        MenuCommand::RemoveRecentFolder(_)
        | MenuCommand::OpenRecent(_)
        | MenuCommand::ImportKeymap(_)
        | MenuCommand::ShowTab(_)
        | MenuCommand::LatexProblem(_)
        | MenuCommand::Zoom(_)
        | MenuCommand::OpenRecentInNewWindow(_)
        | MenuCommand::NamedTheme(..) => "",
        MenuCommand::ProxyMode(ProxyMode::System) => t!("settings-proxy-system"),
        MenuCommand::ProxyMode(ProxyMode::Environment) => t!("settings-proxy-environment"),
        MenuCommand::ProxyMode(ProxyMode::Custom) => t!("settings-proxy-custom"),
        MenuCommand::SplitPreviewPosition(position) => {
            crate::layout::split_preview_position_label(position)
        }
        MenuCommand::OutlinePosition(position) => crate::layout::outline_position_label(position),
        MenuCommand::MoveOutline(position) => crate::layout::outline_move_label(position),
        MenuCommand::MoveAuxTabs(true) => t!("workspace-aux-move-right"),
        MenuCommand::MoveAuxTabs(false) => t!("workspace-aux-move-bottom"),
        // 文字来自当时的分支和位置（`App::menu_label`）。
        MenuCommand::TreeRefresh => t!("workspace-tree-tool-refresh"),
        MenuCommand::TreeCollapseAll => t!("menu-tree-collapse-all"),
        MenuCommand::TreeLocate => t!("menu-tree-locate"),
        MenuCommand::TreeFilter => t!("menu-tree-filter"),
        MenuCommand::SelectAll => t!("cmd-select-all"),
        MenuCommand::RevealSource => t!("menu-reveal-source"),
        MenuCommand::MarkdownLineNumbers => t!("menu-markdown-line-numbers"),
        MenuCommand::ReplaceResult(true) => t!("cmd-replace-all"),
        MenuCommand::ReplaceResult(false) => t!("cmd-replace"),
        MenuCommand::DismissResult => t!("menu-search-dismiss"),
        MenuCommand::Table(op) => match op {
            "row-above" => t!("menu-table-insert-row-above"),
            "row" => t!("menu-table-insert-row-below"),
            "column-left" => t!("menu-table-insert-column-left"),
            "column" => t!("menu-table-insert-column-right"),
            "delete-row" => t!("preview-table-delete-row"),
            "delete-column" => t!("preview-table-delete-column"),
            "left" => t!("menu-table-align-left"),
            "center" => t!("menu-table-align-center"),
            "right" => t!("menu-table-align-right"),
            "delete" => t!("preview-table-delete"),
            _ => "",
        },
        MenuCommand::Language(i) | MenuCommand::SkipOnSave(i) => {
            noto_syntax::languages().get(i).map_or("", |l| l.name)
        }
        MenuCommand::BracketGuides(_, i) => noto_config::BracketGuides::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::bracket_guides_label(choice)),
        MenuCommand::Whitespace(i) => noto_config::RenderWhitespace::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::whitespace_label(choice)),
        MenuCommand::VimClipboard(i) => noto_config::VimClipboard::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::vim_clipboard_label(choice)),
        MenuCommand::VimKeyOwner(vim) => crate::layout::vim_key_owner_label(vim),
        MenuCommand::StartupView(i) => noto_config::StartupView::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::startup_view_label(choice)),
        MenuCommand::SearchStyle(i) => noto_config::SearchStyle::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::search_style_label(choice)),
        MenuCommand::DropFolder(i) => noto_config::FolderDrop::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::drop_folder_label(choice)),
        MenuCommand::TreeSortOrder(i) => noto_config::TreeSortOrder::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::tree_sort_order_label(choice)),
        MenuCommand::AutoSave(i) => noto_config::AutoSave::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::auto_save_label(choice)),
        MenuCommand::CursorStyle(i) => noto_config::CursorStyle::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::cursor_style_label(choice)),
        MenuCommand::SmoothCaret(i) => noto_config::SmoothCaret::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::smooth_caret_label(choice)),
        MenuCommand::Locale(i) => noto_i18n::LocaleChoice::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::locale_label(choice)),
        MenuCommand::FontDefault => t!("settings-font-default"),
        MenuCommand::Font(i) | MenuCommand::FallbackFont(i) => cpui_render::installed_fonts()
            .get(i)
            .map_or("", |family| family.name.as_str()),
        MenuCommand::NewWindow => t!("cmd-new-window"),
        MenuCommand::MoreRecent => t!("workspace-recent-more"),
        MenuCommand::BackgroundChoose => t!("settings-background-choose"),
        MenuCommand::BackgroundNone => t!("settings-background-none"),
        MenuCommand::PastePlain => t!("menu-paste-plain"),
        MenuCommand::OpenImage => t!("menu-open-image"),
        MenuCommand::CopyImage => t!("menu-copy-image"),
        MenuCommand::CopyLinkText => t!("menu-copy-link-text"),
        MenuCommand::CopyLinkUrl => t!("menu-copy-link-url"),
        MenuCommand::ImageWidth(percent) => match percent {
            25 => "25%",
            50 => "50%",
            75 => "75%",
            100 => "100%",
            _ => t!("menu-image-original-size"),
        },
        MenuCommand::TextWidth(i) => noto_config::TextWidth::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::text_width_label(choice)),
        MenuCommand::BackgroundFit(i) => noto_config::BackgroundFit::ALL
            .get(i)
            .map_or("", |&choice| crate::layout::background_fit_label(choice)),
        MenuCommand::OpenFolder => t!("cmd-open-folder"),
        MenuCommand::OpenWslFolder(i) => crate::system::wsl_distributions()
            .get(i)
            .map_or("", String::as_str),
        MenuCommand::CloseFolder => t!("cmd-close-folder"),
        MenuCommand::CloseProject => t!("menu-close-project"),
        MenuCommand::Cut => t!("cmd-cut"),
        MenuCommand::Copy => t!("cmd-copy"),
        MenuCommand::Paste => t!("cmd-paste"),
        MenuCommand::GoToDefinition => t!("cmd-go-to-definition"),
        MenuCommand::OpenLink => t!("cmd-open-link"),
        MenuCommand::FindReferences => t!("cmd-find-references"),
        MenuCommand::AddBookmark => t!("menu-add-bookmark"),
        MenuCommand::RemoveBookmark => t!("menu-remove-bookmark"),
        MenuCommand::ListBookmarks => t!("cmd-list-bookmarks"),
        MenuCommand::Format => t!("cmd-format"),
        MenuCommand::FormatSelection => t!("cmd-format-selection"),
        MenuCommand::Fix => t!("cmd-fix"),
        MenuCommand::ToolAuto => t!("format-tool-auto"),
        MenuCommand::ToolPreset(i) => PRESETS.get(i).map_or("", |p| p.name),
        MenuCommand::ToolCustom => t!("format-tool-custom-command"),
        MenuCommand::ToolInstall => t!("format-install-link"),
        MenuCommand::ToolRemove => t!("format-tool-remove"),
        MenuCommand::ToolDisable => t!("format-tool-disable"),
        MenuCommand::IndentUsingSpaces => t!("cmd-indent-using-spaces"),
        MenuCommand::IndentUsingTabs => t!("cmd-indent-using-tabs"),
        MenuCommand::IndentSize(n) => ["1", "2", "3", "4", "5", "6", "7", "8"]
            .get(n.wrapping_sub(1))
            .copied()
            .unwrap_or(""),
        MenuCommand::ConvertToSpaces => t!("cmd-convert-indentation-to-spaces"),
        MenuCommand::ConvertToTabs => t!("cmd-convert-indentation-to-tabs"),
        MenuCommand::DetectIndentation => t!("cmd-detect-indentation"),
        MenuCommand::LineEnding(eol) => eol.label(),
        MenuCommand::ReopenEncoding(i) | MenuCommand::SaveEncoding(i) => {
            CHOICES.get(i).map_or("", |(_, label)| label)
        }
        MenuCommand::ReopenHex => t!("editor-encoding-hex"),
        MenuCommand::HexCopyText => t!("menu-hex-copy-text"),
        MenuCommand::HexGoTo => t!("menu-hex-go-to"),
        MenuCommand::UseLanguage(i) => noto_syntax::languages().get(i).map_or("", |l| l.name),
        MenuCommand::UsePlainText => noto_syntax::detect("").name,
        MenuCommand::DetectLanguage => t!("menu-detect-language"),
        // 块菜单的各项：标题随目标类型而定。
        MenuCommand::MarkdownBlock(op) => op.label(),
    }
}
