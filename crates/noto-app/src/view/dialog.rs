//! 重命名项目组对话框的绘制。
//!
//! 淡遮罩上方是编辑区底色的卡片：标题行与关闭按钮、名称一行和右下角「取消」「重命名」。
//! 输入框使用重命名框的样式，有焦点时外圈为强调色。

use cpui_render::{Frame, Rect};
use noto_i18n::t;

use super::*;
use crate::app::Focus;
use crate::layout::{DialogLayout, DialogPart};

/// 绘制对话框：遮罩，再绘制卡片（淡入途中按 [`draw_moving_card`] 整张叠上去）。
pub(super) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    let layout = app.dialog_layout();
    let p = &*app.palette;
    match app.motion.dialog_card.motion {
        Some((true, clock)) => {
            let fade = dialog_curve(true, clock).0;
            frame.rect(app.layout.window, p.scrim.alpha(p.scrim.a * fade));
        }
        // 卡片遮住的地方不用再铺遮罩。
        _ => {
            let covered = frame.covered(layout.card, RADIUS_CARD);
            frame.rect_except(app.layout.window, 0.0, p.scrim, covered);
        }
    }
    let card = layout.card;
    draw_moving_card(app, frame, Card::Dialog, card, |app, frame| {
        draw_card_frame(frame, &app.palette, card, RADIUS_CARD);
        draw_card(app, frame, &layout);
    });
}

/// 关闭后淡出期间绘制：遮罩和卡片一起淡出。
pub(super) fn draw_ghost(app: &mut App, frame: &mut Frame<'_>) {
    let p = &*app.palette;
    if let Some((clock, _, _)) = app.motion.dialog_card.closing() {
        let fade = dialog_curve(false, clock).0;
        frame.rect(app.layout.window, p.scrim.alpha(p.scrim.a * fade));
    }
    draw_card_ghost(app, frame, Card::Dialog);
}

/// 绘制卡片内部：标题行、名称一行和底部按钮。
fn draw_card(app: &mut App, frame: &mut Frame<'_>, layout: &DialogLayout) {
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    let Some(dialog) = &app.overlays.form_dialog else {
        return;
    };
    let hover = dialog.hover;
    let card = layout.card;
    frame.rounded(card, RADIUS_CARD, p.editor_bg);

    let header = layout.header;
    let x = header.x + SETTINGS_PAD;
    ui_text(
        frame,
        app,
        x,
        header,
        t!("workspace-group-rename-title"),
        p.text,
        card,
    );
    let close = layout.close;
    draw_button(
        frame,
        p,
        close,
        card,
        hover == Some(DialogPart::Close),
        false,
    );
    icons::close(frame, center(close), 7.0, p.text_muted, close);

    let label = t!("workspace-group-rename-label");
    let w = frame.measure(Font::ui(app.fonts.ui), label);
    ui_text(
        frame,
        app,
        layout.label.right() - w,
        layout.label,
        label,
        p.text_muted,
        card,
    );

    let focused = app.focus == Focus::Dialog;
    field_box(app, frame, layout.branch, p.editor_bg, focused, false);
    let Some(mut dialog) = app.overlays.form_dialog.take() else {
        return;
    };
    let area = layout.branch.inset(DIALOG_FIELD_INSET, 0.0);
    let caret = draw_bar_field(
        app,
        frame,
        area,
        &mut dialog.name,
        t!("workspace-group-rename-placeholder"),
        focused,
    );
    app.overlays.form_dialog = Some(dialog);
    if caret.is_some() {
        app.ime.cursor = caret;
    }

    draw_action(
        app,
        frame,
        layout.cancel,
        t!("common-cancel"),
        false,
        true,
        hover,
    );
    draw_action(
        app,
        frame,
        layout.confirm,
        t!("workspace-group-rename-button"),
        true,
        true,
        hover,
    );
}

/// 绘制底部的一个按钮（见 [`draw_action_button`]）。
fn draw_action(
    app: &App,
    frame: &mut Frame<'_>,
    rect: Rect,
    text: &str,
    primary: bool,
    enabled: bool,
    hover: Option<DialogPart>,
) {
    let part = if primary {
        DialogPart::Confirm
    } else {
        DialogPart::Cancel
    };
    let role = if primary {
        ButtonRole::Primary
    } else {
        ButtonRole::Normal
    };
    let hovered = hover == Some(part);
    draw_action_button(app, frame, rect, text, role, enabled, hovered);
}
