//! 鼠标悬停的目标，用于绘制悬停效果；以及哪些目标悬停片刻后显示提示。

use super::*;

/// 鼠标悬停的目标，用于绘制悬停效果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hover {
    None,
    /// 文件视图底部大纲里的一处（符号行、行首箭头、标题行及其右端的按钮）。
    Outline(OutlineTarget),
    /// 编辑区右侧的缩略图。
    Minimap,
    /// 文件树工具栏左侧的功能按钮（今日笔记、漫游）。
    SidebarAction(crate::keymap::Action),
    /// 应用绘制的标题栏上的窗口按钮。
    WindowControl(WindowControl),
    /// 可以拖动改变窗口大小的边缘，参数是方向。
    ResizeEdge(winit::window::ResizeDirection),
    /// 快速打开面板或位置浮窗中的一行，参数为结果的序号（从 0 起）。
    PickerRow(usize),
    /// 在文件中查找的对话框中的部位。
    SearchDialog(workspace::search_dialog::DialogPart),
    /// 辅助栏的「搜索」标签中的部位。
    SearchDock(workspace::search_dialog::DialogPart),
    /// 选择面板里的一个按钮。
    PickerPart(PickerPart),
    ProjectName,
    SidebarButton,
    NewTab,
    /// 标签栏无法容纳全部标签时显示在最右端的「⌄」，用于列出全部标签。
    TabList,
    /// 标签栏右端「源代码 / 分栏 / 预览」三段切换中的一段。
    Preview(noto_editor::PreviewMode),
    /// 标签栏右端「在浏览器中打开」。
    Browser,
    /// Markdown 预览里的链接（`MarkdownPreview::links` 的序号）。
    MarkdownLink(usize),
    /// 链接地址补全列表的第几行。
    Suggest(usize),
    /// 格式工具栏中的按钮。
    SelectionTool(crate::app::preview::markdown::toolbar::Tool),
    /// 可编辑的 Markdown 预览中鼠标下的链接（单击放置光标，`⌘` 单击才打开）。
    MarkdownLinkText(usize),
    /// 可编辑的 Markdown 预览中图片的把手。
    ImageHandle,
    /// Markdown 预览中拖动把手上方或下方的插入块按钮。
    MarkdownInsert(
        preview::markdown::drag::Element,
        preview::markdown::drag::InsertSide,
    ),
    /// Markdown 预览左侧的标题指示条或展开的标题列表。
    MarkdownToc(crate::app::preview::markdown::TocTarget),
    /// PDF 预览右下角工具栏上的按钮。
    PdfTool(crate::app::preview::pdf::PdfTool),
    /// LaTeX 预览右上角的编译状态（有错误时）。
    LatexStatus,
    /// 行号栏里 LaTeX 编译出错的红点，参数是行（从 0 起）。
    LatexProblem(usize),
    Search(SearchButton),
    TreeRow(usize),
    /// 标签序号，以及是否悬停在该标签的关闭按钮上。
    Tab(usize, bool),
    Splitter,
    /// 编辑区和辅助栏之间的间距（拖动可调整面板大小）。
    DockDivider(dock::Dock),
    /// 文件视图中大纲标题行的上沿（上下拖动可调整大纲的高度）。
    OutlineDivider,
    /// 分栏预览中间的分隔线（左右拖动可调整两侧的宽度）。
    SplitDivider,
    /// 编辑区窗格之间的第几道分隔线（拖动可调整两侧的大小）。
    PaneDivider(usize),
    /// 辅助栏标签栏上的标签、关闭按钮和位置按钮。
    PanelHeader(dock::PanelHit),
    Placeholder(PlaceholderAction),
    /// 开始页上的一个可点击项。
    Start(StartAction),
    /// 文件树工具栏上的按钮。
    TreeTool(TreeTool),
    /// 文件树工具栏收起后的「⋯」按钮。
    TreeMore,
    /// 侧栏顶部的「文件」「搜索」切换按钮。
    ViewTab(SidebarView),
    /// 搜索面板中的按钮。
    Panel(PanelButton),
    /// 搜索结果的行序号。
    Result(usize),
    /// 悬停某一行搜索结果时出现的按钮，参数依次为行序号和按钮。
    RowAction(usize, RowAction),
    /// 状态栏路径中的一段，参数是段序号。
    Crumb(usize),
    /// 状态栏右侧可点击的一项（缩进、行尾）。
    Status(StatusItem),
    /// 状态栏中被截短的消息。
    StatusMessage,
    /// 编辑区顶部钉住的一层，参数是层级。
    Sticky(usize),
    /// 编辑区行号栏：显示可折叠行的箭头。
    Gutter,
    /// 已折叠行末尾的 `⋯`，参数是行号（从 0 起）。
    Folded(usize),
    /// `.http` 文件行号栏中发送请求的按钮，参数是请求行的行号（从 0 起）。
    HttpRun(usize),
    /// 超长行截断说明中的「显示整行」，参数是行号（从 0 起）。
    LongLine(usize),
    /// 滚动条的可点击区域。
    Scrollbar(Scrollbar),
    /// 提示条，参数是提示的编号。
    Notice(u64),
    /// 提示条上的按钮，参数是提示的编号。
    NoticeButton(u64),
    /// 提示条上的关闭按钮，参数是提示的编号。
    NoticeClose(u64),
    /// 冲突卡片上的按钮。
    ConflictButton(ConflictAction),
}

impl Hover {
    /// 是否为悬停足够久后会显示提示文字的按钮。
    pub fn has_tooltip(self) -> bool {
        matches!(
            self,
            Hover::TreeTool(_)
                | Hover::PanelHeader(
                    dock::PanelHit::Position
                        | dock::PanelHit::SearchDialog
                        | dock::PanelHit::Maximize
                        | dock::PanelHit::Hide
                )
                | Hover::Status(
                    StatusItem::Position | StatusItem::Notices | StatusItem::Settings
                )
                | Hover::StatusMessage
                | Hover::Start(StartAction::Recent(_) | StartAction::RecentFile(_))
                | Hover::TreeMore
                // 文件树和搜索结果的行：文件详情，或放不下的完整路径。
                | Hover::TreeRow(_)
                | Hover::Result(_)
                | Hover::SidebarButton
                | Hover::SidebarAction(_)
                | Hover::Tab(..)
                | Hover::TabList
                | Hover::Preview(_)
                | Hover::Browser
                | Hover::ViewTab(_)
                | Hover::Outline(OutlineTarget::FoldAll)
                | Hover::MarkdownToc(preview::markdown::TocTarget::Pin)
                | Hover::MarkdownInsert(..)
                | Hover::MarkdownLink(_)
                | Hover::MarkdownLinkText(_)
                | Hover::Search(_)
                | Hover::Panel(
                    PanelButton::OpenFolder
                        | PanelButton::Tool(_)
                        | PanelButton::Details
                        | PanelButton::Expand
                        | PanelButton::Case
                        | PanelButton::Word
                        | PanelButton::Regex
                        | PanelButton::Ignored
                        | PanelButton::OpenOnly
                        | PanelButton::ReplaceAll
                )
                | Hover::RowAction(..)
                | Hover::SearchDialog(
                    workspace::search_dialog::DialogPart::Option(_)
                        | workspace::search_dialog::DialogPart::MaskToggle
                        | workspace::search_dialog::DialogPart::Dock
                        | workspace::search_dialog::DialogPart::Close
                        | workspace::search_dialog::DialogPart::Scope(1)
                )
                | Hover::SearchDock(workspace::search_dialog::DialogPart::Option(_))
                | Hover::PickerPart(PickerPart::DockPlaces)
                | Hover::LatexStatus
                | Hover::LatexProblem(_)
        )
    }
}
