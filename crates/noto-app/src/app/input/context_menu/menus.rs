//! 各个菜单有哪些项：状态栏、文件树、标签、编辑区、差异、日志、提交视图、项目、格式化工具。

use noto_editor::Encoding;
use noto_i18n::t;

use super::BlockOp;
use super::*;
use crate::app::App;
use crate::app::preview::markdown::drag::{
    Element, InsertSide, MoveDir, can_insert, can_move_markdown_block,
};
use crate::app::preview::markdown::{BlockTarget, CALLOUT_ALERTS};

/// 返回块把手菜单的菜单项：
/// 顶部横排快捷转换网格 ｜ 转换为提示块子菜单 ｜ 剪切、复制、粘贴、删除 ｜ 上移、下移 ｜
/// 在上方 / 下方插入块。
///
/// 转换按钮的显示与隐藏按块的类型决定（见 `block_menu::turn_options`）。
/// 「粘贴」在剪贴板为空时置灰，上移、下移与插入块在不可操作时置灰。
pub fn block_menu(app: &mut App, element: Element) -> Vec<MenuEntry> {
    use MenuCommand::MarkdownBlock;
    use MenuEntry::{Grid, Item, Separator, Submenu};

    let item = |op, enabled| Item(MarkdownBlock(op), enabled);
    let mut menu = Vec::new();
    let (quick, callout) = app.markdown_block_turn_options(element);
    if !quick.is_empty() {
        let cells = quick
            .into_iter()
            .map(|target| MarkdownBlock(BlockOp::Convert(target)))
            .collect();
        menu.push(Grid(cells));
        menu.push(Separator);
    }
    if callout {
        let items = CALLOUT_ALERTS
            .into_iter()
            .map(|alert| item(BlockOp::Convert(BlockTarget::Callout(alert)), true))
            .collect();
        menu.push(Submenu(t!("menu-md-block-callout").to_owned(), items));
        menu.push(Separator);
    }
    menu.extend([
        item(BlockOp::Cut, true),
        item(BlockOp::Copy, true),
        item(
            BlockOp::Paste,
            app.clipboard_text()
                .is_some_and(|text| !text.trim().is_empty()),
        ),
        item(BlockOp::Delete, true),
        Separator,
        item(
            BlockOp::MoveUp,
            can_move_markdown_block(app, element, MoveDir::Up),
        ),
        item(
            BlockOp::MoveDown,
            can_move_markdown_block(app, element, MoveDir::Down),
        ),
        Separator,
        item(
            BlockOp::InsertAbove,
            can_insert(app, element, InsertSide::Above),
        ),
        item(
            BlockOp::InsertBelow,
            can_insert(app, element, InsertSide::Below),
        ),
    ]);
    menu
}

/// 返回预览菜单顶部的链接复制项及分隔线。
pub(super) fn markdown_link_menu(link: Option<&MarkdownMenuLink>) -> Vec<MenuEntry> {
    use MenuCommand::{CopyLinkText, CopyLinkUrl};
    use MenuEntry::{Item, Separator};

    let Some(link) = link else {
        return Vec::new();
    };
    let mut entries = vec![Item(CopyLinkText, !link.text.trim().is_empty())];
    if link.url.is_some() {
        entries.push(Item(CopyLinkUrl, true));
    }
    entries.push(Separator);
    entries
}

/// 返回状态栏缩进菜单的菜单项：使用空格还是 Tab、宽度（子菜单，`size_title` 为其标题）、
/// 转换已有的缩进、从内容中重新检测。
///
/// `editable` 为 `false`（只读的文件）时不能转换。
pub fn indent_menu(size_title: &str, editable: bool) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator, Submenu};

    let sizes = INDENT_SIZES.map(|n| Item(IndentSize(n), true)).collect();
    vec![
        Item(IndentUsingSpaces, true),
        Item(IndentUsingTabs, true),
        Separator,
        Submenu(size_title.to_owned(), sizes),
        Separator,
        Item(ConvertToSpaces, editable),
        Item(ConvertToTabs, editable),
        Separator,
        Item(DetectIndentation, true),
    ]
}

/// 返回状态栏编码菜单的菜单项：两个子菜单「通过编码重新打开」「通过编码保存」，内容是各种编码；
/// 「Unicode 转义」只在 `properties` 为真（`.properties` 文件）时列出。
///
/// `reopen` 返回能否按某种编码重新打开，`hex` 表示能否改按十六进制查看，`save` 返回能否改用
/// 某种编码保存。
pub fn encoding_menu(
    properties: bool,
    reopen: impl Fn(Encoding) -> bool,
    hex: bool,
    save: impl Fn(Encoding) -> bool,
) -> Vec<MenuEntry> {
    use MenuCommand::{ReopenEncoding, ReopenHex, SaveEncoding};
    use MenuEntry::{Item, Separator, Submenu};

    let listed = || {
        (CHOICES.iter().enumerate()).filter(move |(_, (encoding, _))| {
            properties || !matches!(encoding, Encoding::UnicodeEscapes { .. })
        })
    };
    let reopen = listed()
        .map(|(i, &(encoding, _))| Item(ReopenEncoding(i), reopen(encoding)))
        .chain([Separator, Item(ReopenHex, hex)]);
    let save = listed().map(|(i, &(encoding, _))| Item(SaveEncoding(i), save(encoding)));
    vec![
        Submenu(t!("menu-reopen-with-encoding").to_owned(), reopen.collect()),
        Submenu(t!("menu-save-with-encoding").to_owned(), save.collect()),
    ]
}

/// 返回状态栏行尾菜单的菜单项：LF、CRLF（文件当前是 CR 时还有 CR）。
///
/// `editable` 为 `false`（只读的文件）时不能更换。
pub fn line_ending_menu(current: LineEnding, editable: bool) -> Vec<MenuEntry> {
    LINE_ENDINGS
        .into_iter()
        .filter(|&eol| eol != LineEnding::Cr || current == LineEnding::Cr)
        .map(|eol| MenuEntry::Item(MenuCommand::LineEnding(eol), editable))
        .collect()
}

/// 返回状态栏只读菜单的菜单项。
///
/// `own` 表示文档自身已设为只读；`all` 表示窗口的全部文档已设为只读，此时文档自身的一项禁用。
pub fn read_only_menu(own: bool, all: bool) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item(MenuCommand::ReadOnly(!own), !all),
        MenuEntry::Item(MenuCommand::ReadOnlyAll(!all), true),
    ]
}

/// 返回「快捷键」页中一行的菜单项：`has_keys` 表示命令现在有快捷键，`customized` 表示改过。
pub fn shortcut_menu(has_keys: bool, customized: bool) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item(MenuCommand::ShortcutChange, true),
        MenuEntry::Item(MenuCommand::ShortcutAdd, has_keys),
        MenuEntry::Item(MenuCommand::ShortcutRemove, has_keys),
        MenuEntry::Separator,
        MenuEntry::Item(MenuCommand::ShortcutReset, customized),
    ]
}

/// 返回「键位方案」菜单的菜单项：各方案，从本机找到的 `sources` 处编辑器导入，以及恢复全部
/// 默认（`customized` 表示改过快捷键，否则不可选）。
pub fn keymap_menu(sources: usize, customized: bool) -> Vec<MenuEntry> {
    let mut entries: Vec<MenuEntry> = (crate::keymap::Preset::ALL.into_iter())
        .map(|preset| MenuEntry::Item(MenuCommand::KeymapPreset(preset), true))
        .collect();
    if sources > 0 {
        entries.push(MenuEntry::Separator);
        entries.extend((0..sources).map(|i| MenuEntry::Item(MenuCommand::ImportKeymap(i), true)));
    }
    entries.push(MenuEntry::Separator);
    entries.push(MenuEntry::Item(MenuCommand::ResetAllShortcuts, customized));
    entries
}

/// 返回状态栏语言菜单的菜单项：有文件名（`named`）时第一项是按文件名识别，然后是纯文本和
/// 最近选择的语言 `recent`（语言的标识，最近的在前），其余语言按名字排序，不重复列出。
pub fn document_language_menu(named: bool, recent: &[String]) -> Vec<MenuEntry> {
    use MenuEntry::{Item, Separator};

    let mut languages: Vec<_> = noto_syntax::languages().iter().enumerate().collect();
    languages.sort_by_key(|(_, l)| l.name.to_lowercase());
    let mut menu = Vec::new();
    if named {
        menu.extend([Item(MenuCommand::DetectLanguage, true), Separator]);
    }
    menu.push(Item(MenuCommand::UsePlainText, true));
    let leading = menu.len();
    for id in recent {
        if let Some(at) = languages.iter().position(|(_, l)| l.id == id.as_str()) {
            menu.push(Item(MenuCommand::UseLanguage(languages.remove(at).0), true));
        }
    }
    if menu.len() > leading {
        menu.push(Separator);
    }
    menu.extend((languages.into_iter()).map(|(i, _)| Item(MenuCommand::UseLanguage(i), true)));
    menu
}

/// 返回文件树菜单的菜单项。
///
/// `kind` 是右键点中的那一项的类型，`None` 表示空白处（根目录）：根目录不能改名、删除，
/// 也没有相对路径。「在目录中查找」只对目录和根目录出现。`image` 表示这一项是图片文件，此时
/// 可以复制图片。
pub fn tree_menu(kind: Option<EntryKind>, can_paste: bool, image: bool) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};

    let mut menu = vec![Item(NewFile, true), Item(NewFolder, true), Separator];
    if kind.is_some() {
        menu.push(Item(OpenInNewWindow, true));
    }
    menu.extend([Item(OpenWithDefaultApp, true), Item(Reveal, true)]);
    if kind != Some(EntryKind::File) {
        menu.push(Item(FindInFolder, true));
    }
    // 空白处的菜单针对整棵树。
    if kind.is_none() {
        menu.push(Item(TreeFilter, true));
    }
    menu.push(Separator);
    if kind.is_some() {
        menu.extend([Item(Cut, true), Item(Copy, true)]);
    }
    if image && kind == Some(EntryKind::File) {
        menu.push(Item(CopyImage, true));
    }
    menu.push(Item(Paste, can_paste));
    menu.push(Separator);
    menu.push(Item(CopyPath, true));
    if kind.is_some() {
        menu.extend([Item(CopyRelativePath, true), Item(CopyFileName, true)]);
        menu.push(Item(CopyAsPrompt, true));
        menu.extend([Separator, Item(Rename, true), Item(Delete, true)]);
    }
    menu
}

/// 返回文件树里选中了多项、右键点在其中一项上时的菜单项：打开（`files`：选中的文件数，没有
/// 文件时灰显）、比较所选文件（正好两个文件时才有）、剪切、复制、复制路径、复制相对路径和删除，
/// 都作用于选中的各项。
///
/// 新建、改名等在多项选择下没有意义的项不出现。
pub fn tree_selection_menu(files: usize) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};

    let mut menu = vec![Item(OpenFiles, files > 0)];
    menu.extend([Separator, Item(Cut, true), Item(Copy, true)]);
    menu.extend([
        Separator,
        Item(CopyPath, true),
        Item(CopyRelativePath, true),
        Item(CopyFileName, true),
    ]);
    menu.push(Item(CopyAsPrompt, true));
    menu.extend([Separator, Item(Delete, true)]);
    menu
}

/// 标签栏菜单中与文件有关的各项是否可用。
#[derive(Clone, Copy, Default)]
pub struct TabFileActions {
    /// 菜单作用的标签中有可以保存的文档。
    pub save: bool,
    /// 右键点击的文档可以选择新的保存路径。
    pub save_as: bool,
    /// 标签就是磁盘上的文件：可以用默认应用打开、在文件树中显示。
    pub opened: bool,
    /// 有可复制的路径：文件本身，或差异所比较的文件。
    pub copy: bool,
    /// 可复制的路径在打开的目录里。
    pub relative: bool,
    /// 系统文件管理器能显示它。
    pub reveal: bool,
}

/// 返回标签栏菜单的菜单项：右键点的是第 `first` 到第 `last` 个标签（从 0 起，只点击了一个标签时
/// 两者相同；多选时是选中的最左、最右一个），其中 `selected` 个是菜单作用的（多选时选中的
/// 个数，否则是 1），共 `count` 个。
///
/// `any_saved` 表示是否有不含未保存修改的标签，`movable` 表示作用的标签都可以移到新窗口。
pub fn tab_menu(
    (first, last): (usize, usize),
    selected: usize,
    count: usize,
    file: TabFileActions,
    any_saved: bool,
    movable: bool,
) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};

    vec![
        Item(Close, true),
        Item(CloseOthers, selected < count),
        Item(CloseLeft, first > 0),
        Item(CloseRight, last + 1 < count),
        Item(CloseSaved, any_saved),
        Item(CloseAll, true),
        Separator,
        Item(Save, file.save),
        Item(SaveAs, file.save_as),
        Separator,
        Item(SplitRight, true),
        Item(SplitDown, true),
        Item(MoveToSplitRight, count > 1),
        Item(MoveToSplitDown, count > 1),
        Item(MoveToNewWindow, movable),
        Separator,
        Item(CopyPath, file.copy),
        Item(CopyRelativePath, file.relative),
        Item(CopyFileName, file.copy),
        Separator,
        Item(OpenWithDefaultApp, file.opened),
        Item(Reveal, file.reveal),
        Item(RevealInTree, file.opened && file.relative),
    ]
}

/// 返回全局搜索结果里一行的菜单项：打开（目录行没有）；目录、文件行是复制路径、相对路径、文件名和
/// 在文件树中显示，匹配行是复制这一行的文字；最后是替换（`replace`：替换输入展开着）和从结果中
/// 移除。
///
/// `row` 是（`file`，`dir`，`named`，`inside`）：`file` 表示右键点着的是目录或文件行，`dir` 表示
/// 是目录行（以树形显示时），`named` 表示这一行有路径（未命名文档的文件行没有，不列出与路径有关
/// 的项），`inside` 表示路径在打开的目录中；不在时相对路径、在文件树中显示不可用。
pub fn search_result_menu(row: (bool, bool, bool, bool), replace: bool) -> Vec<MenuEntry> {
    let (file, dir, named, inside) = row;
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};

    let mut menu = Vec::new();
    if !dir {
        menu.extend([Item(OpenFiles, true), Separator]);
    }
    match (file, named) {
        (true, true) => menu.extend([
            Item(CopyPath, true),
            Item(CopyRelativePath, inside),
            Item(CopyFileName, true),
            Separator,
            Item(RevealInTree, inside),
            Separator,
        ]),
        (true, false) => {}
        (false, _) => menu.extend([Item(Copy, true), Separator]),
    }
    if replace {
        menu.push(Item(ReplaceResult(file), true));
    }
    menu.push(Item(DismissResult, true));
    menu
}

/// 返回十六进制视图的右键菜单：复制（写成十六进制）、按文字复制、全选、转到偏移。
///
/// `selected` 为 `false`（空文件）时不能复制。
pub fn hex_menu(selected: bool) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};
    vec![
        Item(Copy, selected),
        Item(HexCopyText, selected),
        Separator,
        Item(SelectAll, true),
        Item(HexGoTo, true),
    ]
}

/// 返回编辑区菜单的菜单项：转到定义与引用、书签、格式化与修复、「比较」子菜单、剪切复制粘贴。
///
/// `bookmarked` 决定添加、删除书签哪个可用；只读时不能格式化、剪切、粘贴；`saved` 为假时不能与
/// 已保存的版本比较；`in_repo` 为真时可与分支比较。无法格式化、修复时点击后说明原因；没有选区时
/// 剪切、复制作用于整行。「粘贴」「与剪贴板比较」不检查剪贴板：弹出菜单不应读取其他应用的内容。
pub fn editor_menu(
    editable: bool,
    selected: bool,
    bookmarked: bool,
    markdown: bool,
) -> Vec<MenuEntry> {
    use MenuCommand::*;
    use MenuEntry::{Item, Separator};

    let mut menu = vec![
        Item(GoToDefinition, true),
        Item(FindReferences, true),
        Separator,
        Item(AddBookmark, !bookmarked),
        Item(RemoveBookmark, bookmarked),
        Item(ListBookmarks, true),
        Separator,
        Item(Format, editable),
    ];
    if selected {
        menu.push(Item(FormatSelection, editable));
    }
    menu.push(Item(Fix, editable));
    menu.extend([
        Separator,
        Item(Cut, editable),
        Item(Copy, true),
        Item(Paste, editable),
    ]);
    if markdown {
        menu.push(Item(PastePlain, editable));
    }
    menu.push(Item(CopyReference, true));
    menu
}

/// 返回项目名菜单的菜单项：最近的目录（不含当前目录；按住 `⌥` 时是「在新窗口中打开」），未列全
/// 时末尾是「更多…」，之后是「新建窗口」「打开目录…」「关闭目录」；有 WSL 发行版时另有「打开
/// WSL 目录」子菜单。
///
/// `recent`、`current` 为最近列表的长度和当前目录的位置，`opened` 表示是否已打开目录。
pub fn project_menu(recent: usize, current: Option<usize>, opened: bool, distros: usize) -> Vec<MenuEntry> {
    use MenuEntry::{Alternate, Item, Separator, Submenu};

    let listed = recent.min(noto_config::RECENT_IN_MENU);
    let mut menu: Vec<MenuEntry> = (0..listed)
        .filter(|&i| Some(i) != current)
        .flat_map(|i| {
            [
                Item(MenuCommand::OpenRecent(i), true),
                Alternate(MenuCommand::OpenRecentInNewWindow(i), true),
            ]
        })
        .collect();
    if recent > listed {
        menu.push(Item(MenuCommand::MoreRecent, true));
    }
    if !menu.is_empty() {
        menu.push(Separator);
    }
    menu.push(Item(MenuCommand::NewWindow, true));
    menu.push(Item(MenuCommand::OpenFolder, true));
    if distros > 0 {
        let items = (0..distros).map(|i| Item(MenuCommand::OpenWslFolder(i), true));
        menu.push(Submenu(
            t!("cmd-open-wsl-folder").to_owned(),
            items.collect(),
        ));
    }
    menu.push(Item(MenuCommand::CloseFolder, opened));
    menu
}

/// 返回 `task`（格式化或修复）那一组「添加语言…」菜单的菜单项：这一组尚未列出的语言，有这类
/// 预设工具的排在前面，与其余语言之间用分隔线隔开。
///
/// `listed` 为这一组已列出的语言 ID。
pub fn language_menu(task: Task, listed: &[&str]) -> Vec<MenuEntry> {
    add_language_menu(listed, |id| {
        noto_editor::format::presets(task, id).next().is_some()
    })
}

/// 返回「添加语言…」菜单的菜单项：`listed` 以外的语言，`preferred` 为真的（有预设工具的）排在
/// 前面，与其余语言之间用分隔线隔开。
pub fn add_language_menu(listed: &[&str], preferred: impl Fn(&str) -> bool) -> Vec<MenuEntry> {
    use MenuEntry::{Item, Separator};

    let (first, others): (Vec<_>, Vec<_>) = noto_syntax::languages()
        .iter()
        .enumerate()
        .filter(|(_, l)| !listed.contains(&l.id))
        .partition(|(_, l)| preferred(l.id));
    let item = |(i, _)| Item(MenuCommand::Language(i), true);

    let mut menu: Vec<MenuEntry> = first.into_iter().map(item).collect();
    if !menu.is_empty() && !others.is_empty() {
        menu.push(Separator);
    }
    menu.extend(others.into_iter().map(item));
    menu
}

/// 返回设置中 `id` 语言的 `task`（格式化或修复）工具所在的设置项。
pub(in crate::app) fn tool_setting(task: Task, id: &'static str) -> Setting {
    match task {
        Task::Format => Setting::FormatCommand(id),
        Task::Fix => Setting::FixCommand(id),
    }
}

/// 系统菜单在第一项上方留出的空白（逻辑像素）。
///
/// 弹出位置是第一项的左上角，因此菜单外框比内容高出此值。5 为 macOS 26 上的实测值。
const MENU_TOP_PADDING: f32 = 5.0;

/// 按钮下方弹出的菜单与按钮的间距（逻辑像素，取自调参），所有按钮菜单（包括「⋯」）共用。
const MENU_GAP: f32 = 4.0;

/// 返回在按钮下方弹出菜单时传给系统的位置：菜单外框的上沿与按钮相距 [`MENU_GAP`]，左边与按钮对齐。
pub(in crate::app) fn menu_below(button: Rect) -> (f32, f32) {
    (button.x, button.bottom() + MENU_GAP + MENU_TOP_PADDING)
}

/// 返回「语言」菜单的菜单项：跟随系统和各种语言，当前的选择打勾。
pub fn locale_menu() -> Vec<MenuEntry> {
    (0..noto_i18n::LocaleChoice::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::Locale(i), true))
        .collect()
}

/// 返回「Vim 剪贴板」菜单的菜单项，当前的选择打勾。
pub fn vim_clipboard_menu() -> Vec<MenuEntry> {
    (0..noto_config::VimClipboard::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::VimClipboard(i), true))
        .collect()
}

/// 返回「空白符」菜单的菜单项，当前的选择打勾。
pub fn whitespace_menu() -> Vec<MenuEntry> {
    (0..noto_config::RenderWhitespace::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::Whitespace(i), true))
        .collect()
}

/// 返回括号对引导线设置 `setting` 的菜单项，当前的选择打勾。
pub fn bracket_guides_menu(setting: Setting) -> Vec<MenuEntry> {
    (0..noto_config::BracketGuides::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::BracketGuides(setting, i), true))
        .collect()
}

/// 返回「界面缩放」菜单的菜单项：各个档位，当前的选择打勾。
pub fn zoom_menu() -> Vec<MenuEntry> {
    (0..crate::app::settings::ZOOM_STEPS.len())
        .map(|i| MenuEntry::Item(MenuCommand::Zoom(i), true))
        .collect()
}

/// 返回「正文宽度」菜单的菜单项，当前的选择打勾。
pub fn text_width_menu() -> Vec<MenuEntry> {
    (0..noto_config::TextWidth::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::TextWidth(i), true))
        .collect()
}

/// 返回「背景显示方式」菜单的菜单项，当前的选择打勾。
pub fn background_fit_menu() -> Vec<MenuEntry> {
    (0..noto_config::BackgroundFit::ALL.len())
        .map(|i| MenuEntry::Item(MenuCommand::BackgroundFit(i), true))
        .collect()
}

/// 返回「背景图片」菜单的菜单项：选择图片、无，没有背景图片时「无」打勾。
pub fn background_menu() -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item(MenuCommand::BackgroundChoose, true),
        MenuEntry::Item(MenuCommand::BackgroundNone, true),
    ]
}

/// 字体菜单中直接列出的常用编程字体：各平台自带的等宽字体和常见的开源编程字体，按字母顺序。
///
/// 系统声明等宽的字体还包括泰文、日文字体和符号字体，全部直接列出时难以找到编程字体，因此只
/// 直接列出这些，其余的等宽字体排在「其他字体」的最前面。
pub(crate) const COMMON_FONTS: &[&str] = &[
    "Cascadia Code",
    "Cascadia Mono",
    "Consolas",
    "Courier New",
    "DejaVu Sans Mono",
    "Fira Code",
    "Hack",
    "IBM Plex Mono",
    "Iosevka",
    "JetBrains Mono",
    "Liberation Mono",
    "Menlo",
    "Monaco",
    "Roboto Mono",
    "SF Mono",
    "Source Code Pro",
    "Ubuntu Mono",
];

/// 界面字体菜单中直接列出的常用界面字体：各平台的系统界面字体及其中文字体和常见的开源界面
/// 字体，按字母顺序。
pub(crate) const COMMON_UI_FONTS: &[&str] = &[
    "Cantarell",
    "DejaVu Sans",
    "Helvetica Neue",
    "Hiragino Sans GB",
    "Inter",
    "Microsoft YaHei",
    "Noto Sans",
    "Noto Sans SC",
    "PingFang SC",
    "Roboto",
    "SF Pro",
    "Segoe UI",
    "Source Han Sans SC",
    "Ubuntu",
];

/// 返回字体菜单的菜单项：第一项是「系统默认」，其后是已安装的
/// 字族，当前的选择打勾；最后一组是子菜单「其他字体」和「后备字体」（见 [`fallback_font_menu`]）。
///
/// 直接列出已安装的常用字体（编辑器为 [`COMMON_FONTS`]，界面和预览正文为
/// [`COMMON_UI_FONTS`]）和当前的字体（`current` 中的第一个）。编辑器的「其他字体」中先列
/// 其余的等宽字体，再列非等宽字体。
pub fn font_menu(setting: Setting, current: Option<&str>) -> Vec<MenuEntry> {
    use MenuEntry::{Item, Separator, Submenu};

    let item = |(i, _)| Item(MenuCommand::Font(i), true);
    let fonts = cpui_render::installed_fonts().iter().enumerate();
    let primary = noto_config::font_list(current).first().copied();
    let ui = matches!(setting, Setting::UiFont | Setting::MarkdownFont);
    let common = if ui { COMMON_UI_FONTS } else { COMMON_FONTS };
    let (first, rest): (Vec<_>, Vec<_>) = fonts.partition(|(_, family)| {
        common.contains(&family.name.as_str()) || primary == Some(family.name.as_str())
    });
    let (mono, other): (Vec<_>, Vec<_>) = rest.into_iter().partition(|(_, f)| !ui && f.monospaced);
    let mut menu = vec![Item(MenuCommand::FontDefault, true)];
    if !first.is_empty() {
        menu.push(Separator);
        menu.extend(first.into_iter().map(item));
    }
    menu.push(Separator);
    if !mono.is_empty() || !other.is_empty() {
        let mut others: Vec<MenuEntry> = mono.into_iter().map(item).collect();
        if !others.is_empty() && !other.is_empty() {
            others.push(Separator);
        }
        others.extend(other.into_iter().map(item));
        menu.push(Submenu(t!("settings-font-others").to_owned(), others));
    }
    menu.push(Submenu(
        t!("settings-font-fallbacks").to_owned(),
        fallback_font_menu(current),
    ));
    menu
}

/// 返回「后备字体」子菜单的菜单项：第一个字体缺字时依次使用的字体，点击一项即加入或移出字体
/// 列表。
///
/// 已在列表中的字体按列表的顺序排在前面并打勾，其后是其余已安装的字族；第一个字体本身不列出。
/// 没有设置字体时各项不可用：此时用的是平台默认字体，后备字体由系统决定，要先选择字体。
pub fn fallback_font_menu(current: Option<&str>) -> Vec<MenuEntry> {
    use MenuEntry::{Item, Separator};

    let list = noto_config::font_list(current);
    let (first, listed) = list
        .split_first()
        .map_or((None, &[][..]), |(f, l)| (Some(*f), l));
    let fonts = cpui_render::installed_fonts();
    let index = |name: &str| fonts.iter().position(|family| family.name == name);
    let chosen: Vec<usize> = listed.iter().filter_map(|&name| index(name)).collect();
    let item = |i| Item(MenuCommand::FallbackFont(i), first.is_some());
    let mut menu: Vec<MenuEntry> = chosen.iter().map(|&i| item(i)).collect();
    let primary = first.and_then(index);
    let rest = (0..fonts.len()).filter(|&i| !chosen.contains(&i) && Some(i) != primary);
    if !menu.is_empty() {
        menu.push(Separator);
    }
    menu.extend(rest.map(item));
    menu
}

/// 返回「排除的语言」菜单的菜单项：格式化页列出的语言，被排除的打勾。
///
/// 点击一项即切换该语言是否被排除，菜单随即关闭。
pub fn skip_menu(listed: &[&str]) -> Vec<MenuEntry> {
    noto_syntax::languages()
        .iter()
        .enumerate()
        .filter(|(_, l)| listed.contains(&l.id))
        .map(|(i, _)| MenuEntry::Item(MenuCommand::SkipOnSave(i), true))
        .collect()
}

/// 返回一种语言的格式化（修复）工具菜单的菜单项：自动、该语言的预设、自定义命令。
///
/// 没有可自动使用的预设（没有预设，或预设都不自动使用）或 `auto` 为 `false` 时不列出「自动」，
/// 选了也不会生效。`global` 为 `true`（打开的目录所在主机写了这种语言的命令）时有「使用全局
/// 设置」。`install` 为 `true`（工具没装且知道安装方法）时有「安装方法…」。`removal` 是最后一项
/// （见 `FormatRow::removal`）。
pub fn tool_menu(
    task: Task,
    language: &str,
    auto: bool,
    install: bool,
    removal: Option<MenuCommand>,
) -> Vec<MenuEntry> {
    use MenuEntry::{Item, Separator};

    // 各组之间用分隔线隔开。
    fn group(menu: &mut Vec<MenuEntry>, items: Vec<MenuEntry>) {
        if items.is_empty() {
            return;
        }
        if !menu.is_empty() {
            menu.push(Separator);
        }
        menu.extend(items);
    }

    let mut menu = Vec::new();
    let presets = || {
        PRESETS
            .iter()
            .enumerate()
            .filter(|(_, p)| p.task == task && p.languages.contains(&language))
    };
    if auto && presets().any(|(_, p)| !matches!(p.auto, Auto::Never)) {
        group(&mut menu, vec![Item(MenuCommand::ToolAuto, true)]);
    }
    let items = presets()
        .map(|(i, _)| Item(MenuCommand::ToolPreset(i), true))
        .collect();
    group(&mut menu, items);
    group(&mut menu, vec![Item(MenuCommand::ToolCustom, true)]);
    if install {
        group(&mut menu, vec![Item(MenuCommand::ToolInstall, true)]);
    }
    if let Some(removal) = removal {
        group(&mut menu, vec![Item(removal, true)]);
    }
    menu
}

/// 返回缩进宽度子菜单的标题：空格缩进时为「缩进大小」（宽度是空格数），制表符缩进时为「制表符长度」
/// （宽度是一个制表符占的列数）。
pub fn indent_size_title(indent: Indent) -> &'static str {
    match indent {
        Indent::Spaces(_) => t!("menu-indent-size"),
        Indent::Tabs => t!("menu-tab-size"),
    }
}

/// 菜单中的一行：一条命令（带是否可用），分隔线，图标网格，或悬停时展开的子菜单。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    /// 一条命令，布尔值表示是否可用。
    Item(MenuCommand, bool),
    /// 按住 `⌥` 时代替前一项显示的命令（系统菜单的备选项），布尔值表示是否可用。
    Alternate(MenuCommand, bool),
    /// 分隔线。
    Separator,
    /// 子菜单，参数为标题和子项。
    Submenu(String, Vec<MenuEntry>),
    /// 顶部横排图标网格，每项为一条可用命令。
    Grid(Vec<MenuCommand>),
}

impl MenuEntry {
    /// 菜单 `entries` 里第 `tag` 个命令：按显示顺序从 1 起数，子菜单与网格里的也数进去，分隔线和
    /// 子菜单的标题不算，0 和超出的编号是「没有」。
    ///
    /// 系统菜单上每一项的编号（`NSMenuItem` 的 tag）就是该序号（`App::prepare_menu` 按同样
    /// 的顺序编）。选中以后按弹出时记下的这份菜单（[`ContextMenu`]）找回命令，编号只在这一个
    /// 菜单里有意义。
    pub fn command_at(entries: &[MenuEntry], tag: isize) -> Option<MenuCommand> {
        fn walk(entries: &[MenuEntry], seen: &mut isize, tag: isize) -> Option<MenuCommand> {
            for entry in entries {
                match entry {
                    MenuEntry::Item(command, _) | MenuEntry::Alternate(command, _) => {
                        *seen += 1;
                        if *seen == tag {
                            return Some(*command);
                        }
                    }
                    MenuEntry::Submenu(_, items) => {
                        if let Some(command) = walk(items, seen, tag) {
                            return Some(command);
                        }
                    }
                    MenuEntry::Grid(commands) => {
                        for command in commands {
                            *seen += 1;
                            if *seen == tag {
                                return Some(*command);
                            }
                        }
                    }
                    MenuEntry::Separator => {}
                }
            }
            None
        }
        walk(entries, &mut 0, tag)
    }

    /// `entries`（含子菜单与图标网格）中是否包含可用的 `command`。
    pub(super) fn offers(entries: &[MenuEntry], command: MenuCommand) -> bool {
        entries.iter().any(|entry| match entry {
            MenuEntry::Item(c, enabled) | MenuEntry::Alternate(c, enabled) => {
                *c == command && *enabled
            }
            MenuEntry::Submenu(_, items) => MenuEntry::offers(items, command),
            MenuEntry::Grid(commands) => commands.contains(&command),
            MenuEntry::Separator => false,
        })
    }
}
