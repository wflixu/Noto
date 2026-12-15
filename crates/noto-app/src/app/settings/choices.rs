//! 菜单、步进器和快捷键改变的设置：字号、缩放、主题、语言、程序路径和各项选择，改动立刻
//! 生效并写回配置。

use super::*;

impl App {
    /// 放大或缩小字号（`⌘+` `⌘−`），`⌘0` 还原（`up` 为 `None`）。
    ///
    /// 当前标签是 PDF 或图片时缩放预览，否则调整编辑区字号。改动写回配置，界面字号不变。
    pub(in crate::app) fn step_font_size(&mut self, up: Option<bool>) {
        // 当前标签是 PDF 或图片时缩放预览。
        if self.zoom_pdf(up, None) || self.zoom_picture(up, None) {
            return;
        }
        let current = ViewFonts::of(&self.config).code;
        let next = up.map(|up| step(current, up, Config::EDITOR_SIZE_RANGE));
        if next == Some(current) {
            self.flash(t!("settings-font-size-limit", size = current.to_string()));
            return;
        }
        self.config.editor_size = next;
        self.apply_font_sizes();
        self.save_config();
        self.flash(t!(
            "settings-font-size",
            size = ViewFonts::of(&self.config).code.to_string()
        ));
    }

    /// 按档位（[`ZOOM_STEPS`]）放大或缩小界面（`up` 为 `true` 时放大），`up` 为 `None` 时还原为
    /// 100%。
    ///
    /// 配置文件中写了档位以外的值时，移到该方向上最近的档位。改动写回配置。
    pub(in crate::app) fn step_zoom(&mut self, up: Option<bool>) {
        let current = self.config.ui_zoom.unwrap_or(100);
        let next = match up {
            Some(true) => ZOOM_STEPS.into_iter().find(|&zoom| zoom > current),
            Some(false) => ZOOM_STEPS.into_iter().rev().find(|&zoom| zoom < current),
            None => Some(100),
        };
        let Some(next) = next else {
            self.flash(t!("settings-zoom-limit", zoom = current.to_string()));
            return;
        };
        self.set_zoom(next);
        self.flash(t!("settings-zoom", zoom = next.to_string()));
    }

    /// 把界面缩放设为 `zoom`（百分比）并写回配置；100% 时从配置中去掉该项。
    pub(in crate::app) fn set_zoom(&mut self, zoom: u16) {
        self.config.ui_zoom = (zoom != 100).then_some(zoom);
        self.apply_zoom();
        self.save_config();
    }

    /// 切换主题并记住选择。
    pub(in crate::app) fn set_theme_choice(&mut self, choice: ThemeChoice) {
        if choice != self.theme_choice {
            self.settings.mode_slide = self
                .clock(super::animation::VIEW_SLIDE)
                .map(|clock| (self.theme_choice, clock));
        }
        self.config.theme = Some(choice);
        self.apply_theme(choice);
        self.save_config();
        self.request_redraw();
    }

    /// 切换界面语言并记住选择。
    ///
    /// 界面语言对整个进程生效，各窗口在下一帧使用新语言的文案；菜单栏在下次启动时更新。
    pub(in crate::app) fn set_locale_choice(&mut self, choice: noto_i18n::LocaleChoice) {
        let changed = self.config.language != Some(choice);
        self.config.language = Some(choice);
        if crate::set_locale(choice.resolve()) {
            // 汉字改按新的语言选字形，字体要重新加载；新字体总能加载，失败时留着原来的字体。
            let _ = self.apply_fonts();
        }
        if changed {
            self.settings_locale_changed();
        }
        self.save_config();
        self.request_redraw();
    }

    /// 设置编译 LaTeX 的程序，`None` 表示自动查找。
    pub(in crate::app) fn set_latex_path(&mut self, path: Option<String>) {
        if self.config.latex_path == path {
            return;
        }
        self.config.latex_path = path;
        self.save_config();
        self.preview.latex.forget_tool();
        self.find_latex_tool();
        self.request_redraw();
    }

    /// 设置启动且无可恢复的内容时打开的页面。
    pub(in crate::app) fn set_startup_view(&mut self, choice: noto_config::StartupView) {
        self.config.startup_view = Some(choice);
        self.save_config();
        self.request_redraw();
    }

    /// 设置 Vim 模式下无名寄存器与系统剪贴板的同步方式。
    pub(in crate::app) fn set_vim_clipboard(&mut self, choice: noto_config::VimClipboard) {
        self.config.vim_clipboard = Some(choice);
        self.vim_apply_config();
        self.save_config();
        self.request_redraw();
    }

    /// 设置何时显示空格和制表符。
    pub(in crate::app) fn set_render_whitespace(&mut self, choice: noto_config::RenderWhitespace) {
        self.vim_forget_option(Setting::RenderWhitespace);
        self.config.render_whitespace = Some(choice);
        self.save_config();
        self.request_redraw();
    }

    /// 设置文件树的排序方式（`tree.sortOrder`），立即重排当前文件树并写入配置文件。
    pub(in crate::app) fn set_tree_sort_order(&mut self, choice: noto_config::TreeSortOrder) {
        self.config.tree_sort_order = Some(choice);
        self.apply_tree_sort_order();
        self.save_config();
        self.request_redraw();
    }

    /// 设置分栏时预览所在的位置，并更新布局及配置文件。
    pub(in crate::app) fn set_split_preview_position(
        &mut self,
        position: noto_config::SplitPosition,
    ) {
        self.config.split_preview_position = Some(position);
        self.relayout();
        self.save_config();
        self.request_redraw();
    }

    /// 设置竖向或横向括号对引导线的显示方式。
    pub(in crate::app) fn set_bracket_guides(
        &mut self,
        setting: Setting,
        choice: noto_config::BracketGuides,
    ) {
        match setting {
            Setting::BracketGuides => self.config.bracket_pair_guides = Some(choice),
            Setting::BracketGuidesHorizontal => {
                self.config.bracket_pair_guides_horizontal = Some(choice)
            }
            _ => return,
        }
        // 大文件不解析括号对：在此文档中打开引导线时说明原因。
        if self.bracket_pair_guides() != noto_config::BracketGuides::Off
            && self.editor.active().is_some_and(|doc| doc.is_large())
        {
            self.flash(t!("editor-bracket-guides-large"));
        }
        self.save_config();
        self.request_redraw();
    }

    /// 设置光标移动的动画方式，并写回配置。
    pub(in crate::app) fn set_smooth_caret(&mut self, style: noto_config::SmoothCaret) {
        self.config.smooth_caret_movement = Some(style);
        self.motion.caret_motion = None;
        self.save_config();
        self.request_redraw();
    }
}
