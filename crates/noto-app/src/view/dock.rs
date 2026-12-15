//! 辅助栏（编辑区下方和右侧）的绘制：面板卡片、标签栏上的辅助标签和按钮，以及拖动辅助标签
//! 的放置目标。

use cpui_render::{Font, Frame, Rect};
use noto_i18n::t;

use super::*;
use crate::app::AuxTab;
use crate::app::dock::{Dock, PanelHit, header_height, tab_inset};
use crate::keymap::Action;
use crate::layout::with_key;
use crate::theme::{BUTTON, RADIUS_ROW, TAB_HEIGHT};

/// 标签栏上一个标签的高度（逻辑像素），与编辑区的标签相同。
const TAB_H: f32 = TAB_HEIGHT;
/// 最右端的按钮离面板右边的距离（逻辑像素），与编辑区标签栏相同。
const BUTTONS_END: f32 = 8.0;
/// 标签之间的间距（逻辑像素）。
const TAB_GAP: f32 = 4.0;
/// 放不下时一个标签的最窄宽度（逻辑像素）。
const TAB_SQUEEZED: f32 = 72.0;

/// 绘制辅助栏：面板卡片、标题行，以及正在显示的辅助标签的内容。
pub(super) fn draw_dock(app: &mut App, frame: &mut Frame<'_>) {
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    for dock in Dock::ALL {
        let card = app.dock_card(dock);
        if card.w > 0.0 && card.h > 0.0 {
            frame.surface(card, p.editor_bg);
        }
    }
    for dock in Dock::ALL {
        let card = app.dock_card(dock);
        if card.w > 0.0 && card.h > 0.0 && app.shown_aux_tab_in(dock).is_some() {
            draw_header(app, frame, dock, card);
        }
    }
    if app.docked_search_shown() {
        workspace::search_dialog::draw_dock(app, frame);
    }
    if app.outline_tab_shown() {
        workspace::outline::draw_outline(app, frame);
    }
    draw_aux_drop(app, frame);
}

/// 拖出的辅助标签：标出松开后放进的辅助栏（收着时是编辑区靠那一侧的一条）或侧栏，一张写着
/// 标签名的卡片跟着鼠标。
fn draw_aux_drop(app: &App, frame: &mut Frame<'_>) {
    let Some(tab) = app.dragged_aux_tab() else {
        return;
    };
    let p = &*app.palette;
    let (x, y) = app.mouse();
    if let Some((_, area)) = app.aux_drop_at(tab, x, y) {
        let area = area.inset(6.0, 6.0);
        frame.rect_clipped(area, RADIUS_ISLAND - 4.0, p.drop_target, area);
    }
    let (card, icon_x, cy) = super::draw_move_card(app, frame, aux_label(tab));
    icons::panel(frame, (icon_x + 6.0, cy), true, p.text_muted, card);
}

/// 辅助标签上的名字。
pub(super) fn aux_label(tab: AuxTab) -> &'static str {
    match tab {
        AuxTab::Outline => t!("workspace-outline-title"),
        AuxTab::Result(None) => t!("workspace-search-dock-tab"),
        AuxTab::Result(Some(kind)) => kind.title(),
    }
}

/// 绘制标签栏：左边是辅助标签，右边是辅助栏的按钮。
fn draw_header(app: &mut App, frame: &mut Frame<'_>, dock: Dock, card: Rect) {
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    let header = Rect::new(card.x, card.y, card.w, header_height(card));
    let y = card.y + (header.h - TAB_H) / 2.0;
    // 标签栏与窗口顶栏控件在纵向重叠时才让位：右侧让给窗口按钮，左侧让给侧栏开关。
    let overlaps_header = |rect: Rect| rect.y < header.bottom() && rect.bottom() > header.y;
    let toggle = app.layout.sidebar_button;
    let tab_start = card.x + tab_inset(card);
    let left = if overlaps_header(toggle) && toggle.right() > card.x {
        tab_start.max(toggle.right() + TAB_GAP)
    } else {
        tab_start
    };
    let controls = app.layout.controls;
    let end = if controls.w > 0.0 && overlaps_header(controls) && controls.x < header.right() {
        controls.x - TAB_GAP
    } else {
        header.right()
    };
    let button_y = card.y + (header.h - BUTTON) / 2.0;
    let shown = app.shown_aux_tab_in(dock);
    // 按钮从右到左：收起、移动辅助标签、最大化、标签自己的工具。
    let hide = Rect::new(end - BUTTONS_END - BUTTON, button_y, BUTTON, BUTTON);
    let position = Rect::new(hide.x - (BUTTON + TAB_GAP), button_y, BUTTON, BUTTON);
    let maximize = Rect::new(position.x - (BUTTON + TAB_GAP), button_y, BUTTON, BUTTON);
    let reopen_shown = shown == Some(AuxTab::Result(None));
    let fold_shown = shown == Some(AuxTab::Outline) && !app.panels.outline.items.is_empty();
    let reopen = (reopen_shown || fold_shown).then(|| {
        Rect::new(
            maximize.x - (BUTTON + TAB_GAP),
            button_y,
            BUTTON,
            BUTTON,
        )
    });
    let restart = reopen.map_or(maximize.x, |r| r.x);
    let area = Rect::new(
        left,
        header.y,
        (restart - TAB_GAP - left).max(0.0),
        header.h,
    )
    .intersect(header);
    let mut hits = draw_aux_tabs(app, frame, dock, area, y);

    if let Some(reopen) = reopen {
        if reopen_shown {
            let on = app.pointer.hover == Hover::PanelHeader(PanelHit::SearchDialog);
            draw_button(frame, p, reopen, header, on, false);
            icons::external(frame, center(reopen), p.text_muted, header);
            hits.push((reopen, PanelHit::SearchDialog));
        } else {
            let on = app.pointer.hover == Hover::PanelHeader(PanelHit::OutlineFold);
            draw_button(frame, p, reopen, header, on, false);
            workspace::outline::draw_fold_icon(app, frame, reopen, header);
            hits.push((reopen, PanelHit::OutlineFold));
        }
    }

    // 最大化或还原面板，图标绘制的是点下去以后的样子。
    if app.pointer.hover == Hover::PanelHeader(PanelHit::Maximize) {
        frame.rect_clipped(maximize, RADIUS_ROW, p.hover, header);
    }
    if app.docks.dock(dock).maximized {
        icons::shrink(frame, center(maximize), p.text_muted, header);
    } else {
        icons::expand(frame, center(maximize), p.text_muted, header);
    }
    hits.push((maximize, PanelHit::Maximize));

    // 移动辅助标签到另一侧的辅助栏；图标绘制的是点下去以后的位置。
    if app.pointer.hover == Hover::PanelHeader(PanelHit::Position) {
        frame.rect_clipped(position, RADIUS_ROW, p.hover, header);
    }
    let right = match shown {
        Some(tab) => app.aux_tab_right(tab),
        None => app.dock_right(dock),
    };
    icons::panel(frame, center(position), !right, p.text_muted, header);
    hits.push((position, PanelHit::Position));

    // 最右端：收起面板，箭头朝面板收进去的那一边。
    if app.pointer.hover == Hover::PanelHeader(PanelHit::Hide) {
        frame.rect_clipped(hide, RADIUS_ROW, p.hover, header);
    }
    let toward = if app.dock_right(dock) {
        icons::Direction::Right
    } else {
        icons::Direction::Down
    };
    icons::collapse(frame, center(hide), toward, p.text_muted, header);
    hits.push((hide, PanelHit::Hide));
    app.hits.dock = hits;
}

/// 绘制面板中的辅助标签，返回可点的部位。
fn draw_aux_tabs(
    app: &App,
    frame: &mut Frame<'_>,
    dock: Dock,
    area: Rect,
    y: f32,
) -> Vec<(Rect, PanelHit)> {
    let p = &*app.palette;
    let tabs = app.aux_tabs_in(dock);
    let shown = app.shown_aux_tab_in(dock);
    if tabs.is_empty() {
        return Vec::new();
    }
    let most = (area.w - TAB_GAP * (tabs.len() - 1) as f32) / tabs.len() as f32;
    let mut hits = Vec::new();
    let mut x = area.x;
    for tab in tabs {
        let label = aux_label(tab);
        let w = (frame.measure(Font::ui(app.fonts.ui), label) + 36.0)
            .clamp(TAB_SQUEEZED, most.max(TAB_SQUEEZED));
        let rect = Rect::new(x, y, w, TAB_H);
        let clip = rect.intersect(area);
        let active = shown == Some(tab);
        let hovered = matches!(
            app.pointer.hover,
            Hover::PanelHeader(PanelHit::AuxTab(t) | PanelHit::AuxClose(t)) if t == tab
        );
        let color = if active { p.text } else { p.text_muted };
        workspace::top_bar::draw_tab_fill(frame, p, rect, active, hovered, clip);
        let text = Rect::new(rect.x + 10.0, rect.y, rect.w - 32.0, TAB_H);
        let label = truncate_end(frame, label, app.fonts.ui, text.w);
        ui_text(frame, app, text.x, text, &label, color, text.intersect(clip));
        let close = workspace::top_bar::tab_close(rect);
        if active || hovered {
            let on = app.pointer.hover == Hover::PanelHeader(PanelHit::AuxClose(tab));
            workspace::top_bar::draw_tab_close(frame, p, close, on, clip);
        }
        hits.push((close.intersect(clip), PanelHit::AuxClose(tab)));
        hits.push((clip, PanelHit::AuxTab(tab)));
        x = rect.right() + TAB_GAP;
    }
    hits
}

/// 返回面板标签栏上 `hit` 处的悬停提示（按钮矩形和提示文本）；没有提示时返回 `None`。
pub(in crate::view) fn panel_tip(app: &App, hit: PanelHit) -> Option<(Rect, String)> {
    let rect = app
        .hits
        .dock
        .iter()
        .find(|(_, h)| *h == hit)
        .map(|(rect, _)| *rect)?;
    let dock = app.dock_at(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)?;
    match hit {
        PanelHit::SearchDialog => Some((
            rect,
            with_key(
                t!("workspace-search-tool-open-dialog"),
                Some(Action::OpenSearchDialog),
            ),
        )),
        PanelHit::OutlineFold => {
            let label = if app.outline_any_expanded() {
                t!("workspace-outline-tool-collapse-all")
            } else {
                t!("workspace-outline-tool-expand-all")
            };
            Some((rect, label.to_owned()))
        }
        PanelHit::Maximize => {
            let label = if app.docks.dock(dock).maximized {
                t!("terminal-restore-panel")
            } else {
                t!("terminal-maximize-panel")
            };
            Some((rect, label.to_owned()))
        }
        PanelHit::Position => {
            let shown = app.shown_aux_tab_in(dock);
            let label = match shown.map(|tab| app.aux_tab_right(tab)) {
                Some(true) => t!("workspace-aux-move-bottom"),
                Some(false) => t!("workspace-aux-move-right"),
                None if app.dock_right(dock) => t!("workspace-aux-move-bottom"),
                None => t!("workspace-aux-move-right"),
            };
            Some((rect, label.to_owned()))
        }
        PanelHit::Hide => {
            let label = aux_panel_label(app, dock, true);
            Some((rect, label.to_owned()))
        }
        PanelHit::AuxClose(AuxTab::Outline) => {
            Some((rect, t!("workspace-outline-move-sidebar").to_owned()))
        }
        _ => None,
    }
}

/// 显示或隐藏辅助栏 `dock` 的按钮的名称：按它在编辑区下方还是右侧说「隐藏下方辅助栏」等，
/// `open` 为面板现在是否展开（展开时说隐藏）。
pub(in crate::view) fn aux_panel_label(app: &App, dock: Dock, open: bool) -> &'static str {
    match (app.dock_right(dock), open) {
        (false, true) => t!("workspace-aux-hide-bottom"),
        (false, false) => t!("workspace-aux-show-bottom"),
        (true, true) => t!("workspace-aux-hide-right"),
        (true, false) => t!("workspace-aux-show-right"),
    }
}
