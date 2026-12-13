//! 侧栏的日历视图：一个月一屏，点日期打开（或新建）当天的每日笔记。

use super::*;

/// 标题行的高度（逻辑像素）。
const TITLE_H: f32 = 30.0;
/// 星期行的高度。
const WEEK_H: f32 = 20.0;
/// 日期格子的高度。
const CELL_H: f32 = 26.0;

/// 绘制日历视图；同时把可点击的位置记进 `app.hits.calendar_*`。
pub(in crate::view) fn draw_calendar(app: &mut App, frame: &mut Frame<'_>) {
    let p = &*app.palette;
    let clip = app.layout.sidebar;
    let top = app.layout.sidebar_header.bottom() + 6.0;
    let area = Rect::new(clip.x + 10.0, top, clip.w - 20.0, (clip.bottom() - top - 8.0).max(0.0));
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }

    let (year, month) = app.calendar_month();
    let (today_year, today_month, today_day) = noto_notes::today_local();

    // 标题行：「‹ 2026 年 12 月 ›」，「‹」「›」各占 20。
    let title = format!("{year} 年 {month} 月");
    let title_w = frame.measure(Font::ui(app.fonts.ui), &title);
    ui_text(
        frame,
        app,
        area.x + (area.w - title_w) / 2.0,
        Rect::new(area.x, area.y, area.w, TITLE_H),
        &title,
        p.text,
        clip,
    );
    let nav = [
        (Rect::new(area.x, area.y + 3.0, 20.0, 22.0), -1),
        (Rect::new(area.right() - 20.0, area.y + 3.0, 20.0, 22.0), 1),
    ];
    for (rect, delta) in nav {
        let label = if delta < 0 { "‹" } else { "›" };
        let hovered = matches!(app.pointer.hover, Hover::None);
        let _ = hovered;
        ui_text(frame, app, rect.x + 5.0, rect, label, p.text_muted, clip);
    }
    app.hits.calendar_nav = nav.to_vec();

    // 星期行。
    let week_top = area.y + TITLE_H;
    let col_w = area.w / 7.0;
    for (index, label) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
        let x = area.x + index as f32 * col_w;
        let w = frame.measure(Font::ui(app.fonts.ui_small), label);
        ui_text(
            frame,
            app,
            x + (col_w - w) / 2.0,
            Rect::new(x, week_top, col_w, WEEK_H),
            label,
            p.text_dim,
            clip,
        );
    }

    // 日期格子：第一行从当月 1 号所在列的周一开始。
    let start = noto_notes::month_start_weekday(year, month);
    let days = noto_notes::days_in_month(year, month);
    let grid_top = week_top + WEEK_H;
    let root = app.editor.root().map(std::path::Path::to_path_buf);
    let mut hits = Vec::new();
    for day in 1..=days {
        let cell = start + day - 1;
        let (row, col) = (cell / 7, cell % 7);
        let rect = Rect::new(
            area.x + col as f32 * col_w,
            grid_top + row as f32 * CELL_H,
            col_w,
            CELL_H,
        );
        if rect.bottom() > clip.bottom() {
            break;
        }
        let is_today = (year, month, day) == (today_year, today_month, today_day);
        if is_today {
            let dot = Rect::new(rect.x + col_w / 2.0 - 9.0, rect.y + 3.0, 18.0, 18.0);
            frame.rect_clipped(dot, 9.0, p.accent, clip);
        }
        let label = day.to_string();
        let w = frame.measure(Font::ui(app.fonts.ui), &label);
        let color = if is_today { p.editor_bg } else { p.text };
        ui_text(
            frame,
            app,
            rect.x + (col_w - w) / 2.0,
            rect,
            &label,
            color,
            clip,
        );
        // 当天已有每日笔记：数字下面一个小点。
        let exists = root.as_ref().is_some_and(|root| {
            let rel = noto_notes::daily_relative_path("Daily", (year, month, day));
            root.join(rel).exists()
        });
        if exists && !is_today {
            let dot = Rect::new(rect.x + col_w / 2.0 - 1.5, rect.y + 20.0, 3.0, 3.0);
            frame.rect_clipped(dot, 1.5, p.text_dim, clip);
        }
        hits.push((rect, (year, month, day)));
    }
    app.hits.calendar_days = hits;
}
