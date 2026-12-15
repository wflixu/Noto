//! 命令：显示名、英文名、分组、所属模块，以及是否在命令面板中列出。

use super::*;

mod english;
mod group;
mod list;
mod title;

pub use list::ACTIONS;

/// 可以用快捷键或命令面板执行的命令。
///
/// 变体按所属分组（[`Group`]）依次排列；各命令的显示名见 [`Action::title`] 和 [`Action::english`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    ShowCommands,
    QuickOpen,
    GoToSymbol,
    GoToLine,
    GoToDefinition,
    OpenLink,
    FindReferences,
    GoBack,
    GoForward,
    Settings,
    ExportSettings,
    ImportSettings,
    RecentNotices,
    KeyboardShortcuts,
    RecordKeys,

    NewFile,
    NewWindow,
    /// 从磁盘重新加载：重新扫描打开的目录，按磁盘核对已打开的文档，重启中断的监视。
    ReloadFromDisk,
    OpenFile,
    OpenFolder,
    /// 把一个目录加为窗口的附加目录。
    AddFolder,
    /// 把窗口中的目录另存为项目文件。
    SaveProjectAs,
    /// 选择项目文件并打开。
    OpenProject,
    OpenRecent,
    /// 清空最近列表。
    ClearRecent,
    /// 列出本窗口在当前目录中最近打开过的文件。
    OpenRecentFile,
    Save,
    /// 保存当前文档，这一次不做保存时的格式化、修复和整理。
    SaveWithoutFormatting,
    SaveAs,
    /// 依次保存所有有未保存修改的文档，未命名的逐个选择保存位置。
    SaveAll,
    CloseTab,
    CloseOtherTabs,
    CloseAllTabs,
    ReopenClosed,
    NextTab,
    PreviousTab,
    FocusTab1,
    FocusTab2,
    FocusTab3,
    FocusTab4,
    FocusTab5,
    FocusTab6,
    FocusTab7,
    FocusTab8,
    FocusTab9,
    /// 按最近使用的顺序切换标签页（见 `App::switch_tab`）。
    SwitchTab,
    /// 按最近使用的顺序反向切换标签页。
    SwitchTabBack,
    SplitRight,
    SplitDown,
    MoveToSplitRight,
    MoveToSplitDown,
    /// 把当前标签（多选时为选中的各个）连同未保存的修改移到新窗口。
    MoveToNewWindow,
    Unsplit,
    NextPane,
    PreviousPane,
    /// 切换是否展开前台窗格（见 `App::toggle_expanded_pane`）。
    ToggleExpandedPane,
    CloseFolder,
    CloseWindow,
    CopyPath,
    CopyRelativePath,
    /// 复制当前文件（焦点在文件树、搜索结果时为选中的那一项）的文件名。
    CopyFileName,
    /// 将文件树中选中的文件或目录复制为提示词。
    CopyAsPrompt,
    CopyReference,
    CopyAbsoluteReference,
    RevealInFinder,
    CopyActivePath,
    CopyKeyPath,
    RevealActiveFile,
    RevealActiveInTree,
    /// 退出后再次启动，恢复上次的目录、标签和未保存的内容。
    Restart,
    Quit,

    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    ToggleComment,
    ToggleBlockComment,
    /// Markdown 中切换粗体（`**`）。
    MarkdownBold,
    /// Markdown 中切换斜体（`*`）。
    MarkdownItalic,
    /// Markdown 中切换行内代码（`` ` ``）。
    MarkdownCode,
    /// Markdown 中切换删除线（`~~`）。
    MarkdownStrikethrough,
    /// Markdown 中切换高亮（`==`）。
    MarkdownHighlight,
    /// Markdown 中设为一级标题；已经是时改回正文。
    MarkdownHeading1,
    /// Markdown 中设为二级标题。
    MarkdownHeading2,
    /// Markdown 中设为三级标题。
    MarkdownHeading3,
    /// Markdown 中设为四级标题。
    MarkdownHeading4,
    /// Markdown 中设为五级标题。
    MarkdownHeading5,
    /// Markdown 中设为六级标题。
    MarkdownHeading6,
    /// Markdown 中标题改回正文。
    MarkdownParagraph,
    /// Markdown 中选中的各行加上或去掉一层引用。
    MarkdownQuote,
    /// Markdown 中选中的各行改为有序列表，或去掉列表记号。
    MarkdownOrderedList,
    /// Markdown 中选中的各行改为无序列表，或去掉列表记号。
    MarkdownBulletList,
    /// Markdown 中切换当前行或选中各行的任务勾选框，没有勾选框的行加上未勾选的勾选框。
    MarkdownToggleTask,
    /// Markdown 中把选中的各行放进代码块，或插入一个空的代码块。
    MarkdownCodeBlock,
    /// Markdown 中把选中的各行放进公式块，或插入一个空的公式块。
    MarkdownMathBlock,
    /// Markdown 中插入两列的表格。
    MarkdownTable,
    /// Markdown 中把选中的文字做成链接；剪贴板里是网址时作为地址。
    MarkdownLink,
    /// Markdown 中插入图片；选中的文字作为替代文字。
    MarkdownImage,
    /// Markdown 中切换专注模式。
    MarkdownFocusMode,
    /// LaTeX 中切换专注模式。
    LatexFocusMode,
    /// Markdown 中切换打字机模式。
    MarkdownTypewriterMode,
    /// Markdown 中粘贴为纯文本。
    MarkdownPastePlain,
    DeleteLine,
    DeleteAllLeft,
    /// 与方向键、`Home` `End`、`⌫` `⌦` 相同的命令：macOS 上两套方案按各自编辑器的默认键位绑定
    /// `⌃` 字母键（见 [`App::press_editor_key`](crate::app::App)）。
    CursorLeft,
    CursorRight,
    CursorUp,
    CursorDown,
    CursorHome,
    CursorEnd,
    /// 光标移到这一行的第 0 列、末尾：不按折行分段，也不停在首个非空白字符处。
    CursorLineStart,
    CursorLineEnd,
    /// 光标移到上一个、下一个段落边界（空行或只含空白的行），以及扩展选区的两个方向。
    CursorParagraphUp,
    CursorParagraphDown,
    SelectParagraphUp,
    SelectParagraphDown,
    DeleteLeft,
    DeleteRight,
    DeleteAllRight,
    /// 剪切光标到行尾的文字；光标在行尾时剪切换行符。
    CutToLineEnd,
    TransposeLetters,
    /// 在光标处换行，光标留在原处。
    InsertLineBreak,
    InsertLineBelow,
    InsertLineAbove,
    /// 把光标所在行滚到编辑区中间。
    ScrollToCenter,
    IndentLines,
    OutdentLines,
    MoveLinesUp,
    MoveLinesDown,
    CopyLinesUp,
    CopyLinesDown,
    JoinLines,
    ExpandSelection,
    ShrinkSelection,
    AddCursorAbove,
    AddCursorBelow,
    AddNextOccurrence,
    SkipToNextOccurrence,
    SelectAllOccurrences,
    RemoveSecondaryCursors,
    AddCursorsToLineEnds,
    CursorUndo,
    CursorRedo,
    ColumnSelectUp,
    ColumnSelectDown,
    ColumnSelectLeft,
    ColumnSelectRight,
    JumpToBracket,
    TransformToUppercase,
    TransformToLowercase,
    TransformToTitlecase,
    SortLinesAscending,
    SortLinesDescending,
    TrimTrailingWhitespace,
    /// 把 `\uXXXX` 转义换成字符，或把 ASCII 以外的字符写成转义；没有选区时转换整个文件。
    UnescapeUnicode,
    EscapeUnicode,
    /// 美化 JSON：转换选区；没有选区时转换整个文件（文件是一个 JSON 值时），
    /// 或光标所在行中包住光标的 JSON。
    PrettyPrintJson,
    /// 压缩 JSON，转换的范围同 [`Action::PrettyPrintJson`]。
    MinifyJson,
    IndentUsingSpaces,
    IndentUsingTabs,
    ConvertIndentationToSpaces,
    ConvertIndentationToTabs,
    DetectIndentation,
    ChangeEndOfLine,
    ChangeLanguageMode,
    Fold,
    Unfold,
    ToggleFold,
    FoldRecursively,
    UnfoldRecursively,
    FoldAll,
    UnfoldAll,
    FoldLevel1,
    FoldLevel2,
    FoldLevel3,
    FoldLevel4,
    FoldLevel5,
    FoldLevel6,
    FoldLevel7,
    ToggleBookmark,
    NextBookmark,
    PreviousBookmark,
    ListBookmarks,
    Backlinks,
    RoamNote,
    TodayNote,
    YesterdayNote,
    TomorrowNote,
    ShowGraph,
    ShowTags,
    ShowCalendar,
    ClearBookmarks,
    Format,
    FormatSelection,
    Fix,

    Find,
    Replace,
    FindNext,
    FindPrevious,
    HighlightWord,
    ClearWordHighlights,
    ReplaceOne,
    ReplaceAll,
    SelectAllMatches,
    ToggleCase,
    ToggleWord,
    ToggleRegex,
    FilterLines,
    FindInFiles,
    OpenSearchDialog,
    ReplaceInFiles,
    ReplaceAllInFiles,
    NextResult,
    PreviousResult,

    RenameFile,
    DeleteFile,
    DeleteFilePermanently,
    OpenSelected,
    PreviewSelected,
    FindInFolder,

    ToggleSidebar,
    FocusSidebar,
    ShowFiles,
    ShowOutline,
    IncreaseFontSize,
    DecreaseFontSize,
    ResetFontSize,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    /// 进入或退出窗口全屏。
    ToggleFullScreen,
    /// 切换当前窗口是否置顶。
    ToggleAlwaysOnTop,
    ThemeAuto,
    ThemeLight,
    ThemeDark,
    ToggleStickyScroll,
    /// 开启或关闭 Vim 模式。
    ToggleVimMode,
    ToggleWordWrap,
    /// 显示或隐藏编辑区右侧的缩略图。
    ToggleMinimap,
    /// 显示或隐藏行号。
    ToggleLineNumbers,
    /// 显示或隐藏状态栏。
    ToggleStatusBar,
    /// 全部显示或不显示空白符。
    ToggleWhitespace,
    TogglePreview,
    ShowPreviewSource,
    ShowPreviewSplit,
    ShowPreviewOnly,
    /// 把当前标签设为只读或恢复为可以编辑。
    ToggleReadOnly,
    /// 把窗口里的全部标签设为只读或恢复。
    ToggleReadOnlyAll,
    /// 发送 `.http` 文件中光标所在的请求（见 `App::send_http_request`）。
    SendHttpRequest,
    InstallShellCommand,
    UninstallShellCommand,
}

impl Action {
    /// 按顺序切到编辑区第 1 至第 9 个标签页的命令，供数字键绑定和编号查询共用。
    pub const TAB_FOCUS: [Self; 9] = [
        Self::FocusTab1,
        Self::FocusTab2,
        Self::FocusTab3,
        Self::FocusTab4,
        Self::FocusTab5,
        Self::FocusTab6,
        Self::FocusTab7,
        Self::FocusTab8,
        Self::FocusTab9,
    ];

    /// 返回切换标签页命令的标签下标（从 0 起），其他命令返回 `None`。
    pub fn tab_index(self) -> Option<usize> {
        Self::TAB_FOCUS.iter().position(|action| *action == self)
    }

    /// 返回命令在配置文件中的名字：变体名，首字母小写（如 `quickOpen`）。
    pub fn id(self) -> String {
        let name = format!("{self:?}");
        let mut chars = name.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_ascii_lowercase().to_string() + chars.as_str()
        })
    }

    /// 按配置文件中的名字 `id` 返回命令；不认识时返回 `None`。
    pub fn from_id(id: &str) -> Option<Action> {
        ACTIONS.iter().copied().find(|action| action.id() == id)
    }

    /// 返回没有预设快捷键时，自定义绑定的生效范围。
    pub(crate) fn unbound_scope(self) -> super::When {
        match self {
            Self::CopyAsPrompt => super::When::Tree,
            _ => super::When::Global,
        }
    }

    /// 是否为只在编辑 Markdown 时可用的命令：行内格式、段落类型、插入块和链接，以及专注、
    /// 打字机模式。
    pub fn markdown_only(self) -> bool {
        use Action::*;
        matches!(
            self,
            MarkdownBold
                | MarkdownItalic
                | MarkdownCode
                | MarkdownStrikethrough
                | MarkdownHighlight
                | MarkdownHeading1
                | MarkdownHeading2
                | MarkdownHeading3
                | MarkdownHeading4
                | MarkdownHeading5
                | MarkdownHeading6
                | MarkdownParagraph
                | MarkdownQuote
                | MarkdownOrderedList
                | MarkdownBulletList
                | MarkdownToggleTask
                | MarkdownCodeBlock
                | MarkdownMathBlock
                | MarkdownTable
                | MarkdownLink
                | MarkdownImage
                | MarkdownFocusMode
                | MarkdownTypewriterMode
                | MarkdownPastePlain
        )
    }

    /// 是否在命令面板中列出。
    ///
    /// 不列出的命令：命令面板自身（`ShowCommands`）、`RecordKeys`、剪贴板命令、`Quit`、等同于
    /// 方向键和删除键的命令，以及
    /// 只在特定位置有意义、离开该位置就无法执行的命令（文件树中选中的项、查找条和搜索面板的
    /// 开关与翻页）。
    pub fn in_palette(self) -> bool {
        use Action::*;
        !matches!(
            self,
            ShowCommands
                | RecordKeys
                | Cut
                | Copy
                | Paste
                | FindNext
                | FindPrevious
                | ReplaceOne
                | ReplaceAll
                | SelectAllMatches
                | ColumnSelectUp
                | ColumnSelectDown
                | ColumnSelectLeft
                | ColumnSelectRight
                | CursorLeft
                | CursorRight
                | CursorUp
                | CursorDown
                | CursorHome
                | CursorEnd
                | CursorLineStart
                | CursorLineEnd
                | DeleteLeft
                | DeleteRight
                | ToggleCase
                | ToggleWord
                | ToggleRegex
                | ReplaceAllInFiles
                | NextResult
                | PreviousResult
                | CopyAsPrompt
                | RenameFile
                | DeleteFile
                | DeleteFilePermanently
                | OpenSelected
                | PreviewSelected
                | FindInFolder
                | Quit
        )
    }
}
