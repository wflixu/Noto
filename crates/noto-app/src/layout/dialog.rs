//! 重命名项目组对话框的几何：窗口正中一张卡片，左边一窄列右对齐的名称，右边是输入框；
//! 卡片底部右对齐「取消」「重命名」两个按钮。
//!
//! 外框沿用设置浮层的尺寸：[`SETTINGS_HEADER`] 高的标题行和关闭按钮，左右、底下留
//! [`SETTINGS_PAD`]；框 [`DIALOG_FIELD_H`] 高，按钮 [`SETTINGS_CONTROL_H`] 高。名称列取
//! [`DIALOG_LABEL_W`]。

use super::*;

/// 对话框里可以点的部件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogPart {
    /// 右上角的关闭按钮。
    Close,
    /// 「取消」。
    Cancel,
    /// 主按钮（「重命名」）。
    Confirm,
    /// 名称输入框。
    Branch,
}

/// 对话框的整套几何；绘制、悬停和点击都从这里取位置。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DialogLayout {
    /// 卡片。
    pub card: Rect,
    /// 顶部的标题行。
    pub header: Rect,
    /// 关闭按钮。
    pub close: Rect,
    /// 名称（字在里面右对齐）。
    pub label: Rect,
    /// 名称输入框。
    pub branch: Rect,
    /// 「取消」。
    pub cancel: Rect,
    /// 主按钮。
    pub confirm: Rect,
}

impl DialogLayout {
    /// 计算对话框的几何：`window` 是窗口矩形。
    ///
    /// 卡片宽 [`DIALOG_W`]，窗口太窄时缩到窗口以内；高度按内容算，水平居中。竖直方向偏上：
    /// 顶边距窗口上边缘为剩余空间高度的 42%，使视觉重心落在窗口中部。
    pub fn rename(window: Rect) -> Self {
        let w = DIALOG_W.min(window.w - SETTINGS_MARGIN * 2.0).max(0.0);
        let inner = (w - SETTINGS_PAD * 2.0).max(0.0);
        // 先按卡片左上角在原点排好，最后整体平移到窗口里。
        let x = SETTINGS_PAD;
        let cx = x + DIALOG_LABEL_W + DIALOG_LABEL_GAP;
        let cw = (inner - DIALOG_LABEL_W - DIALOG_LABEL_GAP).max(0.0);
        let header = Rect::new(0.0, 0.0, w, SETTINGS_HEADER);
        let close = Rect::new(
            w - 12.0 - BUTTON,
            (SETTINGS_HEADER - BUTTON) / 2.0,
            BUTTON,
            BUTTON,
        );

        let mut y = header.bottom() + 4.0;
        let label = Rect::new(x, y, DIALOG_LABEL_W, DIALOG_FIELD_H);
        let branch = Rect::new(cx, y, cw, DIALOG_FIELD_H);
        y += DIALOG_FIELD_H + DIALOG_GAP;

        y += 16.0;
        let confirm = Rect::new(
            x + inner - DIALOG_BUTTON_W,
            y,
            DIALOG_BUTTON_W,
            SETTINGS_CONTROL_H,
        );
        let cancel = Rect::new(
            confirm.x - 8.0 - DIALOG_BUTTON_W,
            y,
            DIALOG_BUTTON_W,
            SETTINGS_CONTROL_H,
        );
        let h = confirm.bottom() + SETTINGS_PAD;

        let room = (window.h - h).max(0.0);
        let (dx, dy) = (
            (window.x + (window.w - w) / 2.0).round(),
            (window.y + room * 0.42).round(),
        );
        let at = |r: Rect| Rect::new(r.x + dx, r.y + dy, r.w, r.h);

        DialogLayout {
            card: at(Rect::new(0.0, 0.0, w, h)),
            header: at(header),
            close: at(close),
            label: at(label),
            branch: at(branch),
            cancel: at(cancel),
            confirm: at(confirm),
        }
    }

    /// 返回 `(x, y)` 处可点击的部件；落在部件之外时返回 `None`。
    pub fn part_at(&self, x: f32, y: f32) -> Option<DialogPart> {
        [
            (self.close, DialogPart::Close),
            (self.cancel, DialogPart::Cancel),
            (self.confirm, DialogPart::Confirm),
            (self.branch, DialogPart::Branch),
        ]
        .into_iter()
        .find(|(rect, _)| rect.contains(x, y))
        .map(|(_, part)| part)
    }
}
