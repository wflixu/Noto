//! 菜单项的文字：标题、标题下方的小字和悬停提示。

use noto_i18n::t;

use super::*;

impl App {
    /// 返回命令 `command` 的菜单项文字。
    pub(crate) fn menu_label(&self, command: MenuCommand) -> MenuLabel {
        match command {
            MenuCommand::OpenRecent(i) | MenuCommand::RemoveRecentFolder(i) => self.recent_label(i),
            // 块把手菜单里的各项：标题随操作而定。
            MenuCommand::MarkdownBlock(op) => MenuLabel::plain(op.label()),
            MenuCommand::GroupFolder(i, j) => self.group_folder_label(i, j),
            MenuCommand::ShowTab(i) => self.tab_list_label(i),
            MenuCommand::LatexProblem(i) => self.latex_problem_label(i),
            MenuCommand::ImportTheme(i) => MenuLabel::plain(
                self.settings
                    .theme_sources
                    .get(i)
                    .map_or("", |source| &source.name),
            ),
            MenuCommand::NamedTheme(dark, i) => {
                MenuLabel::plain(self.themes.list(dark).get(i).map_or("", ThemeEntry::name))
            }
            MenuCommand::ImportKeymap(i) => {
                let source = self.settings.import_sources.get(i);
                let name = source.map_or("", |s| s.name.as_str());
                MenuLabel {
                    title: t!("settings-keys-import-from", name = name),
                    subtitle: None,
                    tooltip: source.map(|s| noto_editor::display_path(&s.dir, None)),
                }
            }
            MenuCommand::Zoom(i) => MenuLabel {
                title: (crate::app::settings::ZOOM_STEPS.get(i))
                    .map(|zoom| format!("{zoom}%"))
                    .unwrap_or_default(),
                subtitle: None,
                tooltip: None,
            },
            MenuCommand::FontDefault
                if matches!(
                    &self.overlays.context_menu,
                    Some(ContextMenu {
                        target: MenuTarget::Font(Setting::MarkdownFont),
                        ..
                    })
                ) =>
            {
                MenuLabel {
                    title: t!("settings-markdown-font-default").to_owned(),
                    subtitle: None,
                    tooltip: None,
                }
            }
            MenuCommand::OpenRecentInNewWindow(i) => {
                let label = self.recent_label(i);
                MenuLabel {
                    title: t!("menu-open-recent-in-new-window", name = &label.title),
                    ..label
                }
            }
            MenuCommand::ToolAuto | MenuCommand::ToolPreset(_) => self.tool_label(command),
            _ => MenuLabel::plain(command.label()),
        }
    }

    /// 返回格式化（修复）工具菜单中一项的文字：「自动」下方显示当前自动选中的工具；
    /// 预设下方显示该预设的命令，没装的在名字后面注明「（未安装）」。
    fn tool_label(&self, command: MenuCommand) -> MenuLabel {
        let preset = match command {
            MenuCommand::ToolPreset(i) => PRESETS.get(i),
            _ => None,
        };
        let Some(preset) = preset else {
            let (task, auto) = match &self.overlays.context_menu {
                Some(ContextMenu {
                    target: MenuTarget::Tool(task, id),
                    ..
                }) => {
                    let row = self.settings.tool_row(tool_setting(*task, id));
                    (*task, row.and_then(|r| r.auto.clone()))
                }
                _ => (Task::Format, None),
            };
            let subtitle = auto.unwrap_or_else(|| {
                match task {
                    Task::Format => t!("menu-tool-auto-format-desc"),
                    Task::Fix => t!("menu-tool-auto-fix-desc"),
                }
                .to_owned()
            });
            return MenuLabel {
                title: command.label().to_owned(),
                subtitle: Some(subtitle),
                tooltip: None,
            };
        };
        let title = match self.program_installed(preset.program()) {
            Some(false) => t!("menu-tool-not-installed", name = preset.name),
            None if self.tool_lookup_ended() => t!("menu-tool-status-unknown", name = preset.name),
            _ => preset.name.to_owned(),
        };
        MenuLabel {
            title,
            subtitle: Some(preset.command.to_owned()),
            tooltip: None,
        }
    }

    /// 返回标签列表第 `i` 项的菜单文字。
    ///
    /// 标题为标签上的名字；存在同名标签时，标题下方以小字显示标签栏所标的上级目录，
    /// 用于区分同名文件。完整路径显示在悬停提示中（主目录显示为 `~`）。
    fn tab_list_label(&self, i: usize) -> MenuLabel {
        let docs = self.editor.tabs();
        let Some(doc) = docs.get(i) else {
            return MenuLabel::plain("");
        };
        MenuLabel {
            title: doc.name().into_owned(),
            subtitle: crate::app::workspace::tab_names::tab_folder(docs, i),
            tooltip: doc
                .path
                .as_deref()
                .map(|p| noto_editor::display_path(p, None)),
        }
    }
}
