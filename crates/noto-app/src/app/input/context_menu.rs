//! 右键菜单（文件树、标签栏和编辑区）、点击项目名弹出的最近项目菜单，以及状态栏和设置中的
//! 菜单。
//!
//! 每个菜单先用 [`MenuEntry`] 描述各项（文字、快捷键、图标、子菜单），再交给平台显示；
//! 选中后返回 [`MenuCommand`]，由 [`App::run_menu_command`] 统一执行。

use std::path::{Path, PathBuf};
use noto_editor::encoding::CHOICES;

#[cfg(any(target_os = "macos", test))]
use cpui_render::Snapshot;
use noto_core::{Indent, LineEnding};
use noto_editor::format::{Auto, PRESETS, Task};
use noto_editor::{DocumentId, EntryKind};

use super::*;
use crate::app::preview::markdown::drag::{DocStamp, Element};
use crate::app::settings::ProxyMode;
use crate::icons;
use crate::keymap::{self, Action, Context, Stroke};
use crate::layout::hit;

mod block;
mod checks;
mod command_label;
mod labels;
mod menu_icon;
mod menus;
mod paths;
mod popup;
mod prepare;
mod present;
mod run;
mod targets;
#[cfg(test)]
mod tests;

pub(crate) use block::BlockOp;
use command_label::command_label;
pub(crate) use menu_icon::MenuIcon;
pub use menus::*;
pub(crate) use popup::{
    CHECK_COLUMN, GRID_COLS, ICON_COLUMN, POPUP_PAD, PopupCell, PopupLevel, PopupMenu, PopupRow,
    folder_level, grid_below, grid_from_below,
};

/// 菜单项上显示的文字：标题、标题下方的一行小字，以及悬停提示。
#[derive(Debug, Clone, PartialEq)]
pub struct MenuLabel {
    /// 标题。
    pub title: String,
    /// 标题下方的小字。
    pub subtitle: Option<String>,
    /// 悬停提示。
    pub tooltip: Option<String>,
}

impl MenuLabel {
    /// 只有标题的文字。
    pub(crate) fn plain(title: &str) -> MenuLabel {
        MenuLabel {
            title: title.to_owned(),
            subtitle: None,
            tooltip: None,
        }
    }
}

/// 菜单项左边图标的宽和高（逻辑像素），等于 `icons::folder` 绘制的目录图标的尺寸 15×12。
const MENU_ICON: (f32, f32) = (15.0, 12.0);

/// 弹出系统菜单的按钮。
///
/// 菜单打开期间，按钮绘制为按下的样子。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuButton {
    /// 侧栏顶部的项目名。
    Project,
    /// 文件树工具栏收起按钮以后的「⋯」。
    TreeMore,
    /// 标签栏无法容纳全部标签时显示在最右端的「⌄」。
    TabList,
    /// 状态栏路径中的第几段（从 0 起）。
    Crumb(usize),
    /// 状态栏右侧的缩进、行尾等项。
    Status(StatusItem),
}

/// 菜单中的一条命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    NewFile,
    NewFolder,
    /// 把一个目录加为窗口的附加目录。
    AddFolder,
    /// 从窗口中移除附加的目录，不改动磁盘上的内容。
    RemoveFolder,
    /// 给窗口中的这组目录起名。
    RenameGroup,
    /// 为最近目录设置别名。
    RenameRecent,
    /// 打开右键点击的最近条目。
    OpenRecentEntry(bool),
    /// 移除右键点击的最近条目。
    RemoveRecentEntry,
    /// 把窗口中的目录另存为项目文件。
    SaveProjectAs,
    /// 选择项目文件并打开。
    OpenProject,
    /// 保存尚无项目文件的项目。
    SaveProject,
    /// 关闭项目，窗口中是项目时代替「关闭目录」。
    CloseProject,
    /// 最近列表第几项是一组目录时，其子菜单的第一项：打开这一组。
    OpenGroup(usize),
    /// 最近列表第几项这一组中的第几个目录（0 为打开的目录）：单独打开它。
    GroupFolder(usize, usize),
    /// 用系统为该类文件设置的默认应用打开；目录在系统文件管理器中打开。
    OpenWithDefaultApp,
    /// 在系统文件管理器中显示。
    Reveal,
    /// 只在该目录中做全局搜索。
    FindInFolder,
    CopyPath,
    CopyRelativePath,
    CopyFileName,
    /// 将文件树中选中的文件复制为 Markdown 提示词。
    CopyAsPrompt,
    /// 编辑区：复制 `路径:行`。
    CopyReference,
    Rename,
    Delete,
    /// 文件树里多选时：在编辑区打开选中的各个文件（目录跳过）；搜索结果里：打开这一行所在的
    /// 文件，匹配行还选中这一处。
    OpenFiles,
    /// 保存右键点击的标签。
    Save,
    /// 为右键点击的标签选择新的保存路径。
    SaveAs,
    Close,
    CloseOthers,
    CloseRight,
    CloseLeft,
    /// 关闭所有没有未保存修改的标签。
    CloseSaved,
    CloseAll,
    /// 在右边、下边拆出新窗格打开这个标签。
    SplitRight,
    SplitDown,
    /// 把这个标签移到右边、下边新拆出的窗格。
    MoveToSplitRight,
    MoveToSplitDown,
    /// 把标签设为只读（`true`）或恢复为可以编辑。
    ReadOnly(bool),
    /// 把窗口里的全部标签设为只读（`true`）或恢复。
    ReadOnlyAll(bool),
    /// 「快捷键」页：按新键取代命令原有的快捷键。
    ShortcutChange,
    /// 「快捷键」页：给命令再加一个快捷键。
    ShortcutAdd,
    /// 「快捷键」页：移除命令的全部快捷键。
    ShortcutRemove,
    /// 「快捷键」页：恢复命令在键位方案中的快捷键。
    ShortcutReset,
    /// 「快捷键」页：改用一个键位方案。
    KeymapPreset(crate::keymap::Preset),
    /// 「快捷键」页：从第几处来源（`SettingsState::import_sources` 的下标）导入快捷键。
    ImportKeymap(usize),
    /// 「快捷键」页：恢复全部命令的默认快捷键。
    ResetAllShortcuts,
    /// 「外观」页：在编辑区打开用户主题的文件。
    EditTheme,
    /// 「外观」页：确认后将用户主题文件移到回收站。
    DeleteTheme,
    /// 选择本地 VS Code 配色文件。
    ImportThemeFile,
    /// 扩展清单列出的第几个配色主题。
    ImportTheme(usize),
    /// 在文件树中显示并选中该文件。
    RevealInTree,
    /// 标签列表：切换到指定标签，参数为 `documents` 的下标。
    ShowTab(usize),
    /// LaTeX 编译的错误列表：打开出错的文件并跳到那一行，参数为第几个错误。
    LatexProblem(usize),
    /// LaTeX 编译的错误列表：询问要不要运行项目中没有运行的 `latexmkrc`。
    LatexRunRc,
    /// 项目名菜单：最近列表中的目录，参数为列表下标（从 0 起）。
    OpenRecent(usize),
    /// 移除菜单弹出时该位置显示的目录。
    RemoveRecentFolder(usize),
    /// 询问是否清空最近列表。
    ClearRecent,
    /// 项目名菜单：最近列表未列全时的「更多…」，在「打开最近的项目」面板中查找其余各项。
    MoreRecent,
    /// 项目名菜单（按住 `⌥`）：在新窗口中打开最近列表中的目录。
    OpenRecentInNewWindow(usize),
    /// 项目菜单：新建窗口。
    NewWindow,
    /// 文件树菜单：在新窗口中打开所选目录或文件。
    OpenInNewWindow,
    /// 标签菜单：把标签连同未保存的修改移到新窗口。
    MoveToNewWindow,
    OpenFolder,
    /// 项目菜单：打开 WSL 发行版中的目录。
    OpenWslFolder(usize),
    CloseFolder,
    Cut,
    Copy,
    Paste,
    GoToDefinition,
    /// 打开光标处的链接。
    OpenLink,
    FindReferences,
    /// 在当前行添加书签。
    AddBookmark,
    /// 删除当前行的书签。
    RemoveBookmark,
    /// 列出当前文档的全部书签。
    ListBookmarks,
    Format,
    FormatSelection,
    Fix,
    /// 设置中「添加语言…」菜单的一项，参数为语言在 `noto_syntax::languages()` 中的序号（从 0 起）。
    Language(usize),
    /// 设置中「排除的语言」菜单的一项：切换某种语言保存时是否跳过格式化和修复，
    /// 参数为语言序号（从 0 起）。
    SkipOnSave(usize),
    /// 设置中「语言」菜单的一项，参数为 [`LocaleChoice::ALL`](noto_i18n::LocaleChoice::ALL)
    /// 中的序号（从 0 起）。
    Locale(usize),
    /// 「首次设置」中「主题」菜单的一项：深色（`true`）或浅色主题列表中的序号（从 0 起）。
    NamedTheme(bool, usize),
    /// 设置中「空白符」菜单的一项，参数为
    /// [`RenderWhitespace::ALL`](noto_config::RenderWhitespace::ALL) 中的序号（从 0 起）。
    Whitespace(usize),
    /// 括号对引导线的设置项，以及 [`BracketGuides::ALL`](noto_config::BracketGuides::ALL) 中的
    /// 序号（从 0 起）。
    BracketGuides(Setting, usize),
    /// 设置中「Vim 剪贴板」菜单的一项，参数为
    /// [`VimClipboard::ALL`](noto_config::VimClipboard::ALL) 中的序号（从 0 起）。
    VimClipboard(usize),
    /// 设置中「快捷键冲突」一行的菜单项：交给 Vim（`true`）或编辑器。
    VimKeyOwner(bool),
    /// 设置中「启动页面」菜单的一项，参数为
    /// [`StartupView::ALL`](noto_config::StartupView::ALL) 中的序号（从 0 起）。
    StartupView(usize),
    /// 设置中「拖入目录」菜单的一项，参数为
    /// [`FolderDrop::ALL`](noto_config::FolderDrop::ALL) 中的序号（从 0 起）。
    DropFolder(usize),
    /// 设置中文件树「排序方式」菜单的一项，参数为
    /// [`TreeSortOrder::ALL`](noto_config::TreeSortOrder::ALL) 中的序号（从 0 起）。
    TreeSortOrder(usize),
    /// 「在文件中查找」设置的选项：[`SearchStyle::ALL`](noto_config::SearchStyle::ALL) 中的序号。
    SearchStyle(usize),
    /// 设置中「自动保存」菜单的一项，参数为
    /// [`AutoSave::ALL`](noto_config::AutoSave::ALL) 中的序号（从 0 起）。
    AutoSave(usize),
    /// 设置中「光标样式」菜单的一项，参数为
    /// [`CursorStyle::ALL`](noto_config::CursorStyle::ALL) 中的序号（从 0 起）。
    CursorStyle(usize),
    /// 设置中「光标移动」菜单的一项，参数为
    /// [`SmoothCaret::ALL`](noto_config::SmoothCaret::ALL) 中的序号（从 0 起）。
    SmoothCaret(usize),
    /// 设置中「默认 Shell」菜单的一项：`None` 为系统默认，`Some(i)` 为检测到的第 `i` 个 shell
    /// （从 0 起）。
    /// 设置中「默认 Shell」菜单的「自定义命令…」，进入输入框。
    /// 代理菜单的一项。
    ProxyMode(ProxyMode),
    /// 设置中「界面缩放」菜单的一项，参数为 [`ZOOM_STEPS`](crate::app::settings::ZOOM_STEPS)
    /// 中的序号（从 0 起）。
    Zoom(usize),
    /// 背景图片菜单：选择一张图片。
    BackgroundChoose,
    /// 背景图片菜单：不使用背景图片。
    BackgroundNone,
    /// 设置中「背景显示方式」菜单的一项，参数为
    /// [`BackgroundFit::ALL`](noto_config::BackgroundFit::ALL) 中的序号（从 0 起）。
    BackgroundFit(usize),
    /// [`TextWidth::ALL`](noto_config::TextWidth::ALL) 中的序号（从 0 起）。
    TextWidth(usize),
    /// 分栏时预览所在的位置。
    SplitPreviewPosition(noto_config::SplitPosition),
    /// 设置中「大纲位置」菜单的一项。
    OutlinePosition(noto_config::OutlinePosition),
    /// 大纲标题行、大纲标签菜单中的一项：把大纲移到文件树下方或某个辅助栏。
    MoveOutline(noto_config::OutlinePosition),
    /// 辅助标签菜单中的一项：把这个辅助标签移到右侧（`true`）或下方的辅助栏。
    MoveAuxTabs(bool),
    /// 设置中字体菜单的「系统默认」。
    FontDefault,
    /// 设置中字体菜单的一项，参数为 [`cpui_render::installed_fonts`] 中的序号（从 0 起）。
    Font(usize),
    /// 设置中字体菜单「后备字体」中的一项，参数同 [`MenuCommand::Font`]：加入或移出字体列表。
    FallbackFont(usize),
    /// 设置中某种语言的格式化（修复）工具：自动选择。
    ToolAuto,
    /// 设置中某种语言的格式化（修复）工具：预设，参数为 `PRESETS` 中的序号（从 0 起）。
    ToolPreset(usize),
    /// 设置中某种语言的格式化（修复）工具：自定义命令，进入输入框。
    ToolCustom,
    /// 设置中某种语言的格式化（修复）工具：显示安装方法。
    ToolInstall,
    /// 设置中某种语言的格式化工具：把这种语言从列表中移除。
    ToolRemove,
    /// 停用这种语言的工具。
    ToolDisable,
    IndentUsingSpaces,
    IndentUsingTabs,
    /// 缩进宽度：空格缩进时为空格数，制表符缩进时为一个 Tab 占的列数。
    IndentSize(usize),
    /// 把已有的缩进转换为空格。
    ConvertToSpaces,
    /// 把已有的缩进转换为制表符。
    ConvertToTabs,
    /// 从内容中重新检测缩进方式。
    DetectIndentation,
    /// 更换行尾。
    LineEnding(LineEnding),
    /// 通过编码重新打开，参数为编码在 `encoding::CHOICES` 中的序号（从 0 起）。
    ReopenEncoding(usize),
    /// 改按十六进制查看文件的字节。
    ReopenHex,
    /// 十六进制视图：把选中的字节按文字复制。
    HexCopyText,
    /// 十六进制视图：转到偏移。
    HexGoTo,
    /// 通过编码保存，参数为编码在 `encoding::CHOICES` 中的序号（从 0 起）。
    SaveEncoding(usize),
    /// 状态栏语言菜单：改用这种语言，参数为语言在 `noto_syntax::languages()` 中的序号（从 0 起）。
    UseLanguage(usize),
    /// 状态栏语言菜单：改为纯文本。
    UsePlainText,
    /// 状态栏语言菜单：按文件名重新识别。
    DetectLanguage,
    /// 文件树工具栏的「⋯」：刷新目录。
    TreeRefresh,
    /// 文件树工具栏的「⋯」：折叠所有目录。
    TreeCollapseAll,
    /// 文件树工具栏的「⋯」：定位当前文件。
    TreeLocate,
    /// 打开文件树的过滤框。
    TreeFilter,
    SelectAll,
    /// Markdown 预览：把光标放到右键点中的字在原文中的位置，切回文字（只看预览时改为分栏）。
    RevealSource,
    /// Markdown 预览：显示行号（显示时打勾）。
    MarkdownLineNumbers,
    /// 搜索结果：替换这一行，`true` 是文件行（替换这个文件里剩下的全部匹配），`false` 是匹配行
    /// （只替换这一处）。
    ///
    /// 替换输入展开时才有。
    ReplaceResult(bool),
    /// 搜索结果：把这一行从结果中移除，不改文件。
    DismissResult,
    /// 可编辑的预览中光标位于表格内时的表格操作：增删行和列、修改对齐、删除整张表。
    ///
    /// 操作名与表格工具栏共用，见 `view::preview::markdown` 的 `table_tools`。
    Table(&'static str),
    /// 把右键点击的图片的宽度改为正文宽度的百分比，0 表示去掉写明的大小。
    ImageWidth(u32),
    /// 可编辑的预览：粘贴为纯文本。
    PastePlain,
    /// 在新标签中打开右键点击的本地图片。
    OpenImage,
    /// 把图片的像素复制到剪贴板：图片预览、Markdown 预览中的图片、文件树中的图片文件。
    CopyImage,
    /// 复制预览链接的显示文字。
    CopyLinkText,
    /// 复制预览链接的地址。
    CopyLinkUrl,
    /// 块把手菜单里的一项操作：复制、剪切、粘贴、删除、插入块、转换为。
    MarkdownBlock(BlockOp),
}

/// 行尾菜单中可列出的行尾；CR 只在文件原本就是 CR 时才列出。
const LINE_ENDINGS: [LineEnding; 3] = [LineEnding::Lf, LineEnding::CrLf, LineEnding::Cr];

/// 缩进宽度菜单中列出的宽度范围，1 到 8（空格数，或一个 Tab 占的列数）。
pub const INDENT_SIZES: std::ops::RangeInclusive<usize> = 1..=8;

impl MenuCommand {
    /// 返回菜单项的标题；带数据的项（最近的目录、工作树）由调用方给出标题，这里返回空串。
    pub fn label(self) -> &'static str {
        command_label(self)
    }

    /// 返回键位表中对应的命令，菜单右侧据此显示该命令的快捷键；没有对应命令时返回 `None`。
    pub fn action(self) -> Option<Action> {
        Some(match self {
            MenuCommand::Reveal => Action::RevealInFinder,
            MenuCommand::FindInFolder => Action::FindInFolder,
            MenuCommand::CopyPath => Action::CopyPath,
            MenuCommand::CopyRelativePath => Action::CopyRelativePath,
            MenuCommand::CopyAsPrompt => Action::CopyAsPrompt,
            MenuCommand::CopyReference => Action::CopyReference,
            MenuCommand::Rename => Action::RenameFile,
            MenuCommand::Delete => Action::DeleteFile,
            MenuCommand::Save => Action::Save,
            MenuCommand::SaveAs => Action::SaveAs,
            MenuCommand::Close => Action::CloseTab,
            MenuCommand::CloseOthers => Action::CloseOtherTabs,
            MenuCommand::SplitRight => Action::SplitRight,
            MenuCommand::SplitDown => Action::SplitDown,
            MenuCommand::MoveToSplitRight => Action::MoveToSplitRight,
            MenuCommand::MoveToSplitDown => Action::MoveToSplitDown,
            MenuCommand::MoveToNewWindow => Action::MoveToNewWindow,
            MenuCommand::ReadOnly(_) => Action::ToggleReadOnly,
            MenuCommand::ReadOnlyAll(_) => Action::ToggleReadOnlyAll,
            MenuCommand::CloseAll => Action::CloseAllTabs,
            MenuCommand::NewWindow => Action::NewWindow,
            MenuCommand::MoreRecent => Action::OpenRecent,
            MenuCommand::OpenFolder => Action::OpenFolder,
            MenuCommand::CloseFolder | MenuCommand::CloseProject => Action::CloseFolder,
            MenuCommand::Cut => Action::Cut,
            MenuCommand::Copy => Action::Copy,
            MenuCommand::Paste => Action::Paste,
            MenuCommand::PastePlain => Action::MarkdownPastePlain,
            MenuCommand::SelectAll => Action::SelectAll,
            MenuCommand::GoToDefinition => Action::GoToDefinition,
            MenuCommand::OpenLink => Action::OpenLink,
            MenuCommand::FindReferences => Action::FindReferences,
            MenuCommand::AddBookmark | MenuCommand::RemoveBookmark => Action::ToggleBookmark,
            MenuCommand::ListBookmarks => Action::ListBookmarks,
            MenuCommand::Format => Action::Format,
            MenuCommand::FormatSelection => Action::FormatSelection,
            MenuCommand::Fix => Action::Fix,
            MenuCommand::NewFile => Action::NewFile,
            MenuCommand::IndentUsingSpaces => Action::IndentUsingSpaces,
            MenuCommand::IndentUsingTabs => Action::IndentUsingTabs,
            MenuCommand::ConvertToSpaces => Action::ConvertIndentationToSpaces,
            MenuCommand::ConvertToTabs => Action::ConvertIndentationToTabs,
            MenuCommand::DetectIndentation => Action::DetectIndentation,
            // 块把手菜单不显示快捷键。
            MenuCommand::MarkdownBlock(_) => return None,
            _ => return None,
        })
    }

    /// 返回菜单右侧显示的快捷键：在此菜单弹出位置可用的单个按键。
    ///
    /// 两步组合键无法写入系统菜单，因此不返回。同一个键在这里先给了别的命令时也不返回：
    /// 搜索面板里 `⌥⌘C` 是「区分大小写」开关，写在「复制路径」旁边时按下它不会生效。
    pub fn shortcut(self, context: Context) -> Option<Stroke> {
        // 右键菜单中的「新建文件…」是在点中的目录里新建，与 `⌘N` 新建未命名文档不同，
        // 因此不显示快捷键。
        if self == MenuCommand::NewFile {
            return None;
        }
        let action = self.action()?;
        let stroke = keymap::single_stroke(action, context)?;
        match keymap::lookup(&keymap::current(), stroke, None, context) {
            keymap::Lookup::Run(actions) if actions.first() == Some(&action) => Some(stroke),
            _ => None,
        }
    }
}

/// 右键点击时记录的预览链接文字和可复制的地址。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownMenuLink {
    text: std::sync::Arc<str>,
    url: Option<String>,
}

impl MarkdownMenuLink {
    fn at(app: &App, x: f32, y: f32) -> Option<Self> {
        let index = app.markdown_link_at(x, y)?;
        let (_, url, text) = app.hits.markdown_links.get(index)?;
        let text = text.clone()?;
        // 脚注的地址和 EPUB 的书内锚点由预览生成，只复制显示的文字。
        let footnote = url
            .strip_prefix("#fn-")
            .or_else(|| url.strip_prefix("#fnref-"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let book_anchor = url.starts_with('#')
            && app
                .editor
                .active()
                .is_some_and(|doc| doc.unsupported == Some(noto_editor::Unsupported::Epub));
        let url = url
            .strip_prefix(noto_preview::markdown::syntax::WIKI)
            .unwrap_or(url);
        Some(Self {
            text,
            url: (!footnote && !book_anchor).then(|| url.to_owned()),
        })
    }
}

/// 菜单所作用的目标：右键点击的位置，或弹出菜单的按钮。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuTarget {
    /// 辅助栏标签栏上的一个辅助标签。
    AuxTab(crate::app::AuxTab),
    /// 文件树下方大纲的标题行。
    OutlineHeader,
    /// 文件树中的一项；`None` 表示空白处，即根目录。
    Tree(Option<PathBuf>),
    /// 标签栏中的一个标签。
    Tab(DocumentId),
    /// 编辑区中当前标签的文字。
    Editor(DocumentId),
    /// 当前标签显示的图片（图片、SVG 的预览，含分栏预览右侧的 SVG）。
    Picture,
    /// Markdown 预览（分栏右边，或只看预览时整个编辑区），可带有点中的链接。
    Markdown(Option<MarkdownMenuLink>),
    /// Markdown 预览中块把手上的单元：一个顶层块，或顶层列表中的一项。带着弹出菜单时的文档
    /// 标识与版本号：菜单打开期间文档变了（外部重新读入、后台改动）时，块序号可能已经指向别的
    /// 块，菜单里的命令不再执行。
    MarkdownBlock(Element, DocStamp),
    /// 侧栏顶部的项目名。
    Project,
    /// 最近目录或文件的一行。
    Recent(PathBuf, bool),
    /// 设置的格式化页中格式化工具（修复工具）一组下面的「添加语言…」。
    AddLanguage(Task),
    /// 设置的格式化页中的「排除的语言」。
    SkipOnSave,
    /// 设置的外观页中的「语言」。
    Locale,
    /// 「首次设置」中的「主题」：深色（`true`）或浅色主题的列表。
    NamedTheme(bool),
    /// 设置的编辑器页中的「空白符」。
    Whitespace,
    /// 设置中的括号对引导线，`Setting::BracketGuides` 为竖向、`BracketGuidesHorizontal` 为横向。
    BracketGuides(Setting),
    /// 设置的编辑器页中的「Vim 剪贴板」。
    VimClipboard,
    /// 设置的编辑器页中「快捷键冲突」的一行：`Ctrl` 与这个字符的组合。
    VimKey(char),
    /// 设置的「通用」页中的「启动页面」。
    StartupView,
    /// 设置的编辑器页中的「拖入目录」。
    DropFolder,
    /// 设置的文件页中的文件树「排序方式」。
    TreeSortOrder,
    /// 「在文件中查找」设置的选项菜单。
    SearchStyle,
    /// 设置的编辑器页中的「自动保存」。
    AutoSave,
    /// 设置中「光标样式」一行的选项菜单，由所属的设置项区分。
    CursorStyle(Setting),
    /// 设置的编辑器页中的「光标移动」。
    SmoothCaret,
    /// 设置的外观页中的「界面缩放」。
    Zoom,
    /// 设置的外观页中的「背景图片」。
    BackgroundImage,
    /// 设置的外观页中的「背景显示方式」。
    BackgroundFit,
    /// 设置中「Markdown 预览正文宽度」的选项菜单。
    TextWidth,
    /// 选择分栏时预览所在的一侧。
    SplitPreviewPosition,
    /// 设置中「大纲位置」的选项菜单。
    OutlinePosition,
    /// 设置中「新建文件的默认语言」的选项菜单：纯文本和全部语言。
    DefaultLanguage,
    /// 设置中的「代理」菜单。
    Proxy,
    /// 设置中字体一行的下拉按钮。
    Font(Setting),
    /// 设置的格式化页中一种语言的格式化（修复）工具。
    Tool(Task, &'static str),
    /// 状态栏中一个文档的缩进。
    Indent(DocumentId),
    /// 状态栏中一个文档的行尾。
    LineEnding(DocumentId),
    /// 状态栏中一个文档的编码。
    Encoding(DocumentId),
    /// 状态栏中一个文档的只读标记。
    ReadOnly(DocumentId),
    /// 「快捷键」页中一个命令的一行。
    Shortcut(Action),
    /// 「外观」页中深色（`true`）或浅色主题列表里第几个用户主题的缩略图。
    ThemeFile(bool, usize),
    /// 外观设置中的 VS Code 配色来源菜单。
    ImportTheme,
    /// 「快捷键」页「键位方案」一行的值。
    Keymap,
    /// 状态栏中一个文档的语言。
    Language(DocumentId),
    /// 文件树工具栏的「⋯」：收起的各个工具。
    TreeTools,
    /// 标签栏最右端「⌄」弹出的标签列表。
    TabList,
    /// LaTeX 预览右上角的错误数弹出的错误列表。
    LatexProblems,
    /// 全局搜索结果里的一行：文件的路径和该文件中第几处匹配（`None` 是文件行），和
    /// `GlobalSearch::selected` 的记法相同。
    SearchResult(PathBuf, Option<usize>),
    /// 状态栏路径一段的目录菜单（没有系统菜单时，各行是文件和目录，见 `PopupRow::Entry`）。
    Folder,
}

/// 当前弹出的菜单：作用的目标和菜单项。
///
/// 菜单项是否打勾、显示什么文字都根据该目标计算。
#[derive(Debug, Clone)]
pub struct ContextMenu {
    /// 菜单作用的目标。
    pub target: MenuTarget,
    /// 菜单项。
    pub entries: Vec<MenuEntry>,
    /// 项目菜单弹出时的最近目录。
    pub recent: Vec<PathBuf>,
    /// 没有系统菜单时在窗口里画出来的菜单；用系统菜单时为 `None`。
    pub popup: Option<PopupMenu>,
}
