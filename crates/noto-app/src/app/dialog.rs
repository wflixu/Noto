//! 重命名项目组的对话框：一个名称输入框和「取消」「重命名」按钮。
//!
//! 对话框打开时覆盖整个窗口，键盘和鼠标事件优先交给它处理；提交后把名称写入那一组目录的
//! 显示名（留空恢复为目录名）。

use super::*;
use crate::layout::{DialogLayout, DialogPart};

/// 重命名项目组的对话框。
pub(crate) struct FormDialog {
    /// 要重命名的目录组（最近列表中的那一项）。
    folder: PathBuf,
    /// 名称输入框。
    pub(crate) name: TextField,
    /// 键盘焦点所在的部件。
    pub(crate) focus: DialogPart,
    /// 鼠标悬停的部件。
    pub(crate) hover: Option<DialogPart>,
}

impl App {
    /// 打开重命名 `folder` 这一组目录的对话框，名称输入框里显示 `name`。
    pub(in crate::app) fn show_form_dialog(&mut self, folder: PathBuf, name: TextField) {
        self.overlays.form_dialog = Some(FormDialog {
            folder,
            name,
            focus: DialogPart::Branch,
            hover: None,
        });
        self.focus = Focus::Dialog;
        self.reset_blink();
        self.relayout();
        self.request_redraw();
    }

    /// 关闭对话框，焦点回到编辑区。
    pub(in crate::app) fn close_form_dialog(&mut self) {
        if self.overlays.form_dialog.take().is_none() {
            return;
        }
        self.focus = Focus::Editor;
        self.relayout();
        self.request_redraw();
    }

    /// 提交对话框：把输入的名称写入这一组目录。
    pub(in crate::app) fn submit_form_dialog(&mut self) {
        let Some(dialog) = self.overlays.form_dialog.take() else {
            return;
        };
        let name = dialog.name.text().trim().to_owned();
        self.rename_recent(dialog.folder, name);
        self.focus = Focus::Editor;
        self.relayout();
        self.request_redraw();
    }

    /// 对话框的几何。
    pub(crate) fn dialog_layout(&self) -> DialogLayout {
        DialogLayout::rename(self.layout.window)
    }

    /// 返回 (`x`, `y`) 处的对话框部件；不在对话框上时返回 `None`。
    pub(crate) fn dialog_part_at(&self, x: f32, y: f32) -> Option<DialogPart> {
        self.overlays
            .form_dialog
            .is_some()
            .then(|| self.dialog_layout().part_at(x, y))
            .flatten()
    }

    /// 处理对对话框的点击。
    pub(in crate::app) fn click_form_dialog(&mut self, x: f32, y: f32) {
        match self.dialog_layout().part_at(x, y) {
            Some(DialogPart::Close | DialogPart::Cancel) => self.close_form_dialog(),
            Some(DialogPart::Confirm) => self.submit_form_dialog(),
            Some(DialogPart::Branch) => {
                if let Some(dialog) = &mut self.overlays.form_dialog {
                    dialog.focus = DialogPart::Branch;
                }
                self.click_field(x, y);
            }
            None => {}
        }
    }

    /// 处理鼠标在对话框上的移动。
    pub(in crate::app) fn hover_form_dialog(&mut self, x: f32, y: f32) {
        let hover = self.dialog_layout().part_at(x, y);
        if let Some(dialog) = &mut self.overlays.form_dialog {
            dialog.hover = hover;
        }
        self.set_hover(Hover::None);
        self.update_cursor_icon();
        self.request_redraw();
    }
}
