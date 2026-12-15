//! 按下鼠标：先按焦点和浮层分，再落到各区域；连击的判断。

use super::super::touch;
use super::*;

impl App {
    /// 处理鼠标按键 `button` 在当前鼠标位置按下。
    pub(in crate::app) fn on_mouse_down(&mut self, button: MouseButton) {
        self.mouse_pressed(button);
        self.settle_tree();
    }

    /// [`Self::on_mouse_down`] 中按下本身的处理。
    fn mouse_pressed(&mut self, button: MouseButton) {
        // 同一个键上一次按下没有收到松开：它保持的布局和待切换的展开在命中测试之前结束。
        if button == MouseButton::Left {
            self.pointer.expand_tab = None;
        }
        self.end_pane_hold_of(button);
        let pressed_tab = self.pointer.pressed_tab.take();
        self.dismiss_hover_card();
        self.scroll.keyed = false;
        let (x, y) = self.pointer.mouse;
        // 折叠动画期间绘制的是展开状态，而点击按的是折叠后的布局：先取消动画，使显示直接到位。
        self.motion.fold_motion = None;
        // 跳转过渡期间绘制的是插值位置，而命中测试按滚动位置换算：过渡停在屏幕上显示的位置。
        self.settle_glides();
        self.scroll.fling = None;
        self.dismiss_hint();

        // 窗口内的提示框、菜单打开时，这次按下只交给它们：点在菜单外面即关掉菜单。
        if (button == MouseButton::Left && self.alert_mouse_down())
            || self.overlays.alert.is_some()
            || self.popup_mouse_down(button)
            || self.tab_switch_mouse_down()
        {
            return;
        }

        let control_click = cfg!(target_os = "macos")
            && button == MouseButton::Left
            && self.pointer.modifiers.control_key();
        // 点在前台以外的窗格里：先把它换到前台，这次按下按它的位置处理。
        if let Some(pane) = self.background_pane_at(x, y)
            && self.pane_divider_at(x, y).is_none()
        {
            self.press_pane(pane, button);
        }
        let l = self.layout;

        // 中键和侧面的两个键可以绑定命令（侧键默认是后退、前进）；侧键没有别的用途。
        if self.mouse_shortcut(button, x, y)
            || matches!(button, MouseButton::Back | MouseButton::Forward)
        {
            return;
        }

        // 中键在编辑区的文字上拖动时进行列选择，效果等同于 `⇧⌥` 拖动。
        if button == MouseButton::Middle
            && !self.settings.open
            && self.overlays.form_dialog.is_none()
            && !self.overlays.picker.open
            && l.text.contains(x, y)
            && self.active_shows_text()
        {
            self.start_column_drag(x, y);
            return;
        }

        if button == MouseButton::Middle {
            // 标签栏的位置取自上一帧的绘制：其间可能用快捷键关闭了标签，序号可能已不存在，
            // 因此用 `get` 取文档。
            self.pointer.close_pressed = self
                .tab_at(x, y)
                .and_then(|(index, _)| self.editor.documents.get(index))
                .map(|d| d.id);
            return;
        }

        // 右键菜单。macOS 上 `⌃` 加单击也弹出这个菜单，这是系统约定。
        if button == MouseButton::Right || control_click {
            // 全屏查看的图上不提供右键菜单，被遮住的预览也不响应。
            if self
                .preview
                .markdown
                .diagram
                .as_ref()
                .is_some_and(|v| v.area.contains(x, y))
            {
                return;
            }
            self.context_click(x, y);
            return;
        }

        if button != MouseButton::Left {
            return;
        }

        self.reset_blink();
        self.request_redraw();

        // 设置浮层位于最上层，打开时所有点击都先交给它。
        if self.settings.open {
            self.click_settings(x, y);
            return;
        }
        if self.overlays.form_dialog.is_some() {
            self.click_form_dialog(x, y);
            return;
        }

        // 全屏查看的图位于编辑区上层，落在其范围内的点击只由查看器处理。
        if self.diagram_view_mouse_down(x, y) {
            return;
        }

        // 点在预览以外：预览的选区和焦点不要了（`click_markdown` 再拿回来）。拖预览的滚动条不算。
        let target = match self.target_at(x, y) {
            // 无文档时仅将编辑区的空白点击交给编辑区，以便移回键盘焦点。
            Target::None if self.editor.active.is_none() && l.editor.contains(x, y) => {
                Target::Editor
            }
            target => target,
        };
        let keeps_preview = matches!(
            target,
            Target::MarkdownText(_)
                | Target::MarkdownHandle(_)
                | Target::MarkdownInsert(..)
                | Target::Scrollbar(Scrollbar::Markdown | Scrollbar::MarkdownTable, _)
        );
        if !keeps_preview && self.preview.markdown.focused {
            self.preview.markdown.focused = false;
            self.preview.markdown.selection = None;
        }
        // 分栏的表格同理：点在表格（含其滚动条）以外时键盘焦点回到源代码。
        let keeps_table = matches!(
            target,
            Target::Table | Target::Scrollbar(Scrollbar::Table | Scrollbar::TableHorizontal, _)
        );
        if !keeps_table {
            self.preview.table_layout.focused = false;
        }

        // 点击的目标由 `target_at` 决定（与悬停同一个顺序）；只有点击才有的规则写成前面的
        // 分支：快速打开面板开着时点其他位置关掉快速打开面板，正在输入名字时点其他位置
        // 先提交名字。
        match target {
            Target::Blocked
            | Target::Notice(_)
            | Target::None => {}
            Target::NoticeButton(id) => self.run_notice_action(id),
            Target::NoticeClose(id) => self.close_notice(id),
            Target::Conflict(action) => self.resolve_conflict(action),
            Target::Picker => {
                self.click_picker(x, y);
            }
            Target::Scrollbar(bar @ (Scrollbar::Picker | Scrollbar::SearchResults), grab) => {
                self.grab_scrollbar(bar, grab);
            }
            Target::SearchDialog(part) => self.press_search_dialog(part, x, y),
            Target::SearchDock(part) => self.press_docked_search(part, x, y),
            _ if self.overlays.picker.open => self.close_picker(),
            Target::Scrollbar(bar, grab) => {
                self.grab_scrollbar(bar, grab);
            }
            Target::Panel(_) => {
                self.click_panel(x, y);
            }
            Target::Prompt => {
                self.focus = Focus::Prompt;
                self.click_field(x, y);
            }
            _ if self.panels.name_input.is_some() => self.submit_name_input(),
            Target::Search => self.click_search(x, y),
            // 双击分隔条恢复默认宽度。
            Target::Splitter if self.click_count(x, y) == 2 => {
                self.panels.sidebar.width = DEFAULT_PANEL_WIDTH;
                self.remember_panel_width();
                self.relayout();
                self.request_redraw();
            }
            // 从看到的宽度开始拖：记下的宽度可能比这个窗口放得下的大，否则开头一段拖了没有反应。
            Target::Splitter => {
                let least = self.min_panel_width();
                let most = (self.layout.window.w - 320.0).max(least);
                self.pointer.drag = Drag::Splitter {
                    start_x: x,
                    start_width: self.panels.sidebar.width.clamp(least, most),
                };
            }
            Target::TreeTool(tool) => self.run_tree_tool(tool),
            Target::TreeMore => self.open_tree_tools_menu(),
            Target::ProjectName => self.open_project_menu(),
            Target::SidebarButton => self.toggle_sidebar(),
            Target::NewTab => self.press_new_tab(),
            Target::TabList => self.open_tab_list_menu(),
            Target::Preview(mode) => self.choose_preview_mode(mode),
            Target::Browser => self.open_in_browser(),
            Target::MarkdownLink(link) => self.open_markdown_link(link),
            Target::MarkdownToc(target) => self.press_toc(target),
            Target::MarkdownText(_) => self.click_markdown(x, y),
            Target::MarkdownHandle(element) => self.press_markdown_handle(element, x, y),
            Target::MarkdownInsert(element, side) => {
                self.insert_markdown_block(element, side);
            }
            Target::ImageHandle => {
                if let Some(image) = self.image_handle_at(x, y) {
                    self.start_image_resize(image, x);
                }
            }
            Target::PdfThumb(to) => self.scroll_pdf_to(to),
            Target::PdfTool(tool) => self.press_pdf_tool(tool),
            Target::LatexStatus => self.open_latex_problems(),
            Target::LatexProblem(line) => self.go_to_latex_problem_line(line),
            Target::LatexSource => {
                self.latex_source_at(x, y);
            }
            Target::Tab(index, true) => {
                self.pointer.close_pressed = self.editor.documents.get(index).map(|d| d.id);
            }
            Target::Tab(index, false) => {
                // 两次按下之间标签栏可能滚动、窗格可能展开，同一位置已是另一个标签：只有两次都按在
                // 同一个标签上才算双击。设置为双击关闭时关闭该标签；否则双击预览标签使其成为普通
                // 标签，拆分时双击其他标签，松开时切换是否展开前台窗格（见 `App::finish_press`）。
                // 按着修饰键的双击用于多选，既不关闭标签，也不切换展开。
                let id = self.editor.documents.get(index).map(|d| d.id);
                let double = self.click_count(x, y) == 2 && id.is_some() && pressed_tab == id;
                if double && self.close_tab_on_double_click() && self.pointer.modifiers.is_empty() {
                    self.close_tab(index);
                } else {
                    let preview = self.preview_index() == Some(index);
                    self.pointer.pressed_tab = id;
                    self.press_tab(index, (x, y));
                    if double && preview {
                        self.keep_tab(index);
                    } else if double
                        && self.editor.panes.is_split()
                        && self.pointer.modifiers.is_empty()
                    {
                        let pane = self.editor.panes.focused;
                        self.pointer.expand_tab = id.map(|id| (pane, id));
                    }
                }
            }
            Target::Minimap => self.press_minimap(y),
            Target::Crumb(index) => self.open_crumb_menu(index),
            Target::StatusMessage => {}
            Target::Status(item) => self.open_status_menu(item),
            Target::TitleBar => self.click_title_bar(x, y),
            Target::WindowControl(control) => self.pointer.control_pressed = Some(control),
            Target::ResizeEdge(direction) => self.start_resize(direction),
            Target::Tree(_) => self.click_tree(x, y),
            Target::Placeholder(action) => self.run_placeholder_action(action),
            Target::Suggest(row) => self.accept_suggest(row),
            Target::SelectionTool(tool) => self.run_selection_tool(tool),
            // 按住 `⌥` 点击最近的目录时在新窗口中打开，与项目菜单中 `⌥` 的含义保持统一。
            Target::Start(crate::app::StartAction::Recent(i))
                if self.pointer.modifiers.alt_key() =>
            {
                self.open_recent_in_new_window(i);
            }
            Target::Start(action) => self.run_start_action(action),
            Target::Sticky(row) => self.click_sticky(row, x),
            Target::Folded(line) => self.click_folded(line),
            Target::HttpRun(line) => {
                self.send_http_request(Some(line));
            }
            Target::LongLine(line) => {
                self.focus = Focus::Editor;
                self.show_whole_line(line);
            }
            // 行号栏：点折叠箭头折叠或展开，点行号选中整行（由编辑区处理）。
            Target::Gutter => match self.fold_at(x, y) {
                Some(line) => self.click_fold(line),
                None => self.click_editor(x, y),
            },
            Target::Editor => self.click_editor(x, y),
            Target::Picture => self.click_picture(x, y),
            Target::Table => {
                self.focus = Focus::Editor;
                self.preview.table_layout.focused = true;
                self.click_table(x, y);
            }
            Target::PanelHeader(hit) => {
                use crate::app::dock::PanelHit;
                let dock = self.dock_at(x, y);
                match hit {
                    PanelHit::AuxTab(tab) => {
                        self.show_aux_tab(tab);
                        self.pointer.drag = Drag::AuxTab {
                            tab,
                            from: (x, y),
                            moving: false,
                        };
                    }
                    PanelHit::AuxClose(tab) => self.close_aux_tab(tab),
                    PanelHit::OutlineFold => self.fold_all_outline(),
                    PanelHit::SearchDialog => self.open_search_dialog_with(None),
                    PanelHit::Position => {
                        if let Some(dock) = dock
                            && let Some(tab) = self.shown_aux_tab_in(dock)
                        {
                            self.move_aux_tab(tab, !self.aux_tab_right(tab));
                        }
                    }
                    PanelHit::Maximize => {
                        if let Some(dock) = dock {
                            self.toggle_dock_maximized(dock);
                        }
                    }
                    PanelHit::Hide => {
                        if let Some(dock) = dock {
                            self.collapse_dock(dock);
                        }
                    }
                }
            }
            Target::PaneDivider(index) if self.click_count(x, y) >= 2 => {
                self.reset_pane_divider(index);
            }
            Target::PaneDivider(index) => {
                self.pointer.drag = Drag::PaneDivider { index };
            }
            // 双击分隔线恢复为两边各占一半，单击按住开始拖动。
            Target::SplitDivider if self.click_count(x, y) >= 2 => {
                self.preview.split_share = None;
                self.relayout();
                self.request_redraw();
            }
            Target::SplitDivider => {
                let position = self.split_position();
                let (l, vertical) = (&self.layout, position.vertical());
                let first = if position.preview_first() {
                    l.split
                } else {
                    l.editor
                };
                self.pointer.drag = Drag::SplitDivider {
                    start: if vertical { y } else { x },
                    first: if vertical { first.h } else { first.w },
                };
            }
            Target::OutlineDivider => {
                let (start, size) = self.outline_drag_start(y);
                self.pointer.drag = Drag::OutlineDivider { start, size };
            }
            Target::DockDivider(dock) => {
                // 最大化、还原途中按下时停在终点，从当前大小开始拖。
                self.docks.dock_mut(dock).grow = None;
                let l = self.dock_card(dock);
                let (start, size) = if self.dock_right(dock) {
                    (x, l.w)
                } else {
                    (y, l.h)
                };
                self.pointer.drag = Drag::DockDivider { dock, start, size };
            }
        }
    }

    /// 按下滚动条 `bar`，抓住滑块 `grab` 处开始拖；点在轨道上时滑块立即跳到鼠标处，
    /// 无需等待鼠标移动。
    pub(super) fn grab_scrollbar(&mut self, bar: Scrollbar, grab: f32) {
        self.settle_glides();
        self.pointer.drag = Drag::Scrollbar { bar, grab };
        let (x, y) = self.pointer.mouse;
        self.on_mouse_move(x, y);
    }

    /// 点在查找条上：点按钮时焦点留在原来的输入框里；点在第二行时编辑替换文字。
    fn click_search(&mut self, x: f32, y: f32) {
        let parts = self.layout.search_parts();
        match parts.button_at(x, y) {
            Some(button) => {
                if !matches!(self.focus, Focus::Search | Focus::Replace) {
                    self.focus = Focus::Search;
                }
                self.press_search_button(button);
            }
            None => {
                self.focus = if parts.replace_field.h > 0.0 && y >= parts.replace_field.y {
                    Focus::Replace
                } else {
                    Focus::Search
                };
                self.click_field(x, y);
            }
        }
    }

    /// 处理顶栏空白处的点击：拖动窗口；双击时按系统设置缩放或最小化窗口，全屏时都不做。开启
    /// 设置时双击标签区的空白处新建未命名文件（见 [`Self::title_bar_new_file`]）。
    fn click_title_bar(&mut self, x: f32, y: f32) {
        let double = self.title_bar_pressed(x, y);
        if double && self.title_bar_new_file(x, y) {
            return;
        }
        if self.window.fullscreen {
            return;
        }
        // 这次按下交给窗口管理器（拖动窗口可能收不到松开）：它在本程序里的部分到此结束。窗格
        // 因此移动时，普通点击的连击记录随之作废（见 `App::after_expanded_change`）；顶栏的记录
        // 保留，在同一处空白再按一下仍是双击顶栏。
        self.end_pane_hold();
        if double && self.title_bar_zooms_at(x) {
            self.title_bar_double_click();
        } else if let Some(window) = &self.window.handle {
            let _ = window.drag_window();
        }
    }

    /// 返回连击判断允许的位置偏差（逻辑像素）。
    ///
    /// 当前点击由触摸点按产生时取 [`touch::TAP_SLOP`]，容纳两次落指之间的位置偏差；
    /// 鼠标点击取 4 逻辑像素，容纳按下与松开之间指针的轻微移动。
    pub(super) fn repeat_slop(&self) -> f32 {
        if self.touch.tapping {
            touch::TAP_SLOP
        } else {
            4.0
        }
    }

    /// 双击顶栏空白处 (`x`, `y`) 时，开启了 `editor.newFileOnDoubleClick` 且落在当前窗格标签区的
    /// 空白处则新建未命名文件，返回是否新建。
    ///
    /// 设置关闭时（默认），以及标签区以外的顶栏（侧栏上方、窗口按钮旁），仍执行标题栏的双击动作。
    pub(in crate::app) fn title_bar_new_file(&mut self, x: f32, y: f32) -> bool {
        let inside =
            self.config.new_file_on_double_click == Some(true) && self.layout.tabs.contains(x, y);
        if inside {
            self.new_file();
        }
        inside
    }

    /// 是否在双击顶栏空白处横坐标 `x`（逻辑像素）的位置时执行标题栏的双击动作。
    ///
    /// macOS 上该动作由系统偏好决定，任何位置都执行；其他系统上见
    /// [`Self::title_bar_double_click_zooms`]。
    pub(in crate::app) fn title_bar_zooms_at(&self, x: f32) -> bool {
        cfg!(target_os = "macos") || self.title_bar_double_click_zooms(x)
    }

    /// 记录顶栏空白处按下的位置和时刻，返回本次按下是否构成双击。
    ///
    /// 构成双击时清除记录，下一次按下重新计数。鼠标点击与触摸点按共用该判断。
    pub(in crate::app) fn title_bar_pressed(&mut self, x: f32, y: f32) -> bool {
        let slop = self.repeat_slop();
        let double = self.pointer.title_click.take().is_some_and(|c| {
            c.at.elapsed() < DOUBLE_CLICK && (c.x - x).abs() < slop && (c.y - y).abs() < slop
        });

        if double {
            return true;
        }

        self.pointer.title_click = Some(Click {
            at: Instant::now(),
            x,
            y,
            count: 1,
        });

        false
    }

    /// 记录这次点击并返回连击次数：1 为单击，2 为双击，3 为三击，再点击则重新从 1 开始。
    ///
    /// 相邻两次点击的间隔小于 `DOUBLE_CLICK`，且横纵坐标之差均小于 [`App::repeat_slop`]
    /// 返回的容差时，计为连击。
    pub(in crate::app) fn click_count(&mut self, x: f32, y: f32) -> u8 {
        let slop = self.repeat_slop();
        let count = match self.pointer.last_click {
            Some(c)
                if c.at.elapsed() < DOUBLE_CLICK
                    && (c.x - x).abs() < slop
                    && (c.y - y).abs() < slop =>
            {
                c.count % 3 + 1
            }
            _ => 1,
        };
        self.pointer.last_click = Some(Click {
            at: Instant::now(),
            x,
            y,
            count,
        });
        count
    }
}
