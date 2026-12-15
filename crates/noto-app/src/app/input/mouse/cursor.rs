//! 鼠标指针的样式：按指针下的目标和进行中的拖动决定。

use super::target::Target;
use super::*;
use crate::app::workspace::search_dialog::DialogPart;
use crate::layout::PanelButton;

impl App {
    /// 根据鼠标位置和拖动状态更新鼠标指针的样式；鼠标在其他窗格上时按那个窗格判断。
    pub(in crate::app) fn update_cursor_icon(&mut self) {
        self.in_hovered_pane(Self::place_cursor_icon);
    }

    fn place_cursor_icon(&mut self) {
        let (x, y) = self.pointer.mouse;
        // 提示框和菜单可叠加于设置与对话框之上，故先行判断，打开期间一律显示箭头。
        if self.modal_open() {
            self.set_cursor_icon(CursorIcon::Default);
            return;
        }
        // 拖动选中的文字时显示箭头，按住复制键时显示复制样式。
        if matches!(self.pointer.drag, Drag::MoveText { moving: true, .. }) {
            let copy = self.drop_copies();
            self.set_cursor_icon(if copy {
                CursorIcon::Copy
            } else {
                CursorIcon::Default
            });
            return;
        }
        // 对话框打开时只判断对话框自身：
        // 名称输入框上显示文本光标（I 形），其余位置显示箭头。
        if self.overlays.form_dialog.is_some() {
            let in_field = self.dialog_part_at(x, y) == Some(crate::layout::DialogPart::Branch);
            let icon = if in_field {
                CursorIcon::Text
            } else {
                CursorIcon::Default
            };
            self.set_cursor_icon(icon);
            return;
        }
        // 位于全屏查看的图片上时，工具栏按钮处显示手形指针，其余位置显示表示可拖动的抓手指针。
        if let Some(view) = &self.preview.markdown.diagram
            && (view.area.contains(x, y) || view.grab.is_some())
            && !self.settings.open
            && self.overlays.form_dialog.is_none()
        {
            let icon = if view.grab.is_some() {
                CursorIcon::Grabbing
            } else if view.hover.is_some() {
                CursorIcon::Pointer
            } else {
                CursorIcon::Grab
            };
            self.set_cursor_icon(icon);
            return;
        }
        if self.settings.open {
            // 设置浮层打开时只判断浮层自身：字体名输入框、搜索框和正在编辑的输入框上显示文本光标，
            // 链接上显示手形，其余位置显示箭头。
            let editing = self.settings.editing.as_ref().map(|(s, _)| *s);
            let icon = match self.settings_part_at(x, y) {
                Some(SettingsPart::Field(s))
                    if s.control() == SettingControl::Font || editing == Some(s) =>
                {
                    CursorIcon::Text
                }
                Some(SettingsPart::KeySearch | SettingsPart::SearchField) => CursorIcon::Text,
                Some(SettingsPart::Link(_)) => CursorIcon::Pointer,
                _ => CursorIcon::Default,
            };
            self.set_cursor_icon(icon);
            return;
        }

        // 在文件中查找的对话框上：边缘显示改变大小的指针，输入框上显示文本光标，其余位置显示箭头。
        let edge = match self.pointer.drag {
            Drag::SearchDialogEdge { edge, .. } => Some(Some(DialogPart::Edge(edge.0, edge.1))),
            Drag::SearchDialog { .. } => Some(Some(DialogPart::Title)),
            _ => None,
        };
        let part = edge.unwrap_or_else(|| self.search_dialog_part_at(x, y));
        if part.is_none()
            && let Some(docked) = self.docked_part_at(x, y)
        {
            let icon = if docked == DialogPart::Query {
                CursorIcon::Text
            } else {
                CursorIcon::Default
            };
            self.set_cursor_icon(icon);
            return;
        }
        if let Some(part) = part {
            let icon = match part {
                DialogPart::Edge(0, _) => CursorIcon::NsResize,
                DialogPart::Edge(_, 0) => CursorIcon::EwResize,
                DialogPart::Edge(h, v) if h == v => CursorIcon::NwseResize,
                DialogPart::Edge(..) => CursorIcon::NeswResize,
                DialogPart::Query => CursorIcon::Text,
                _ => CursorIcon::Default,
            };
            self.set_cursor_icon(icon);
            return;
        }

        // 源代码和 Markdown 预览仅在最上层的目标为文字时显示文本光标；拖选预览期间保持显示。
        let target = self.target_at(x, y);
        let in_text = self.active_shows_text()
            && self.layout.text.contains(x, y)
            && x < self.layout.editor.right() - SCROLLBAR_HIT
            && matches!(target, Target::Editor);
        let in_field = self.field_at(x, y).is_some()
            || matches!(self.pointer.drag, Drag::MarkdownText)
            || matches!(target, Target::MarkdownText(None));

        let icon = if let Hover::ResizeEdge(direction) = self.pointer.hover {
            resize_cursor(direction)
        } else if matches!(self.pointer.drag, Drag::Scrollbar { .. }) {
            // 拖动滚动条期间鼠标经过文字和链接时保持箭头。
            CursorIcon::Default
        } else if matches!(self.pointer.drag, Drag::ImageResize)
            || self.pointer.hover == Hover::ImageHandle
        {
            CursorIcon::ColResize
        } else if let Some(drag) = self.tree_dragging() {
            // 鼠标在文件树内但放置没有效果（目标在被拖项自身之内，或被拖项已在该目录中）时显示
            // 禁止图标；在文件树之外松开则不移动，显示普通箭头。
            if drag.target.is_none() && self.layout.tree.contains(x, y) {
                CursorIcon::NotAllowed
            } else {
                CursorIcon::Default
            }
        } else if matches!(self.pointer.drag, Drag::OutlineDivider { .. })
            || self.pointer.hover == Hover::OutlineDivider
        {
            CursorIcon::RowResize
        } else if let Some(axis) = self.pane_divider_axis() {
            match axis {
                noto_editor::panes::Axis::Row => CursorIcon::ColResize,
                noto_editor::panes::Axis::Column => CursorIcon::RowResize,
            }
        } else if let (Drag::DockDivider { dock, .. }, _) | (_, Hover::DockDivider(dock)) =
            (&self.pointer.drag, &self.pointer.hover)
        {
            if self.dock_right(*dock) {
                CursorIcon::ColResize
            } else {
                CursorIcon::RowResize
            }
        } else if self.split_divider_active() {
            if self.split_position().vertical() {
                CursorIcon::RowResize
            } else {
                CursorIcon::ColResize
            }
        } else if matches!(
            self.pointer.drag,
            Drag::Splitter { .. }
        ) || matches!(self.pointer.hover, Hover::Splitter) {
            CursorIcon::ColResize
        } else if matches!(
            self.pointer.hover,
            Hover::MarkdownLink(_)
                | Hover::MarkdownInsert(..)
                | Hover::MarkdownToc(
                    crate::app::preview::markdown::TocTarget::Heading(_)
                        | crate::app::preview::markdown::TocTarget::Pin
                )
        ) || self.pointer.link.is_some()
            || matches!(target, Target::Panel(Hover::Panel(PanelButton::OpenFolder)))
        {
            // 提交图中的线可点击（沿线跳转）。
            CursorIcon::Pointer
        } else if matches!(self.pointer.drag, Drag::MarkdownBlock) {
            CursorIcon::Grabbing
        } else if self.markdown_handle_at(x, y).is_some() {
            CursorIcon::Grab
        } else if matches!(self.pointer.drag, Drag::Picture { .. }) {
            CursorIcon::Grabbing
        } else if self.picture_pannable() && matches!(target, Target::Picture) {
            // 图片超出预览区域时可以按住拖动。
            CursorIcon::Grab
        } else if in_text || in_field {
            CursorIcon::Text
        } else {
            CursorIcon::Default
        };

        self.set_cursor_icon(icon);
    }

    fn set_cursor_icon(&mut self, icon: CursorIcon) {
        if icon != self.pointer.cursor_icon {
            self.pointer.cursor_icon = icon;

            if let Some(window) = &self.window.handle {
                window.set_cursor(icon);
            }
        }
    }
}
