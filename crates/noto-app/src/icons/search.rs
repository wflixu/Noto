//! 查找和全局搜索的按钮：勾选框、行内的替换和勾选、筛选、替换、正则、整词。

use super::*;

/// 勾选框（[`checkbox`]、[`line_checkbox`]）的方框：边长 `size`，以
/// `center` 为中心，左上角取整到整像素。
fn checkbox_rect((cx, cy): (f32, f32), size: f32) -> Rect {
    Rect::new(
        (cx - size / 2.0).round(),
        (cy - size / 2.0).round(),
        size,
        size,
    )
}

/// 勾选框的细框：画在方框 `rect` 里面半个像素，圆角 3。
fn checkbox_outline(rect: Rect) -> [Stroke; 8] {
    Stroke::rounded_rect(
        Rect::new(rect.x + 0.5, rect.y + 0.5, rect.w - 1.0, rect.h - 1.0),
        3.0,
    )
}

/// 12×12 勾选框里的记号：勾上（`full`）时是一个勾，只勾了一部分时是一道横线。
fn checkbox_mark(rect: Rect, full: bool) -> Strokes<2> {
    let (x, y) = (rect.x, rect.y);
    let mut mark = Strokes::new();
    if full {
        mark.extend([
            Stroke::Line(x + 3.0, y + 6.2, x + 5.2, y + 8.4),
            Stroke::Line(x + 5.2, y + 8.4, x + 9.2, y + 3.8),
        ]);
    } else {
        mark.push(Stroke::Line(x + 3.0, y + 6.0, x + 9.0, y + 6.0));
    }
    mark
}

/// 绘制勾选框，12×12，圆角方框：勾上时铺强调色、画白色的勾；`partial` 时（一组里只勾了一部分）
/// 铺强调色、画一道横线；没勾时只有一圈边框。
pub fn checkbox(
    frame: &mut Frame<'_>,
    center: (f32, f32),
    state: Option<bool>,
    accent: Color,
    border: Color,
    on_accent: Color,
    clip: Rect,
) {
    let rect = checkbox_rect(center, 12.0);
    match state {
        None => frame.stroke(&checkbox_outline(rect), 1.0, border, clip),
        Some(full) => {
            frame.rect_clipped(rect, 3.0, accent, clip);
            let mark = checkbox_mark(rect, full);
            frame.stroke(mark.as_slice(), MARK_STROKE, on_accent, clip);
        }
    }
}

/// 绘制快速打开面板中的放大镜图标，约 12×12：线条版本，不带实心底色。
pub fn magnifier(frame: &mut Frame<'_>, (cx, cy): (f32, f32), color: Color, clip: Rect) {
    // 与 [`search`] 同一个放大镜，圆框略向左上偏。
    let (icon, extent) = (Icon::Search, fit(11.5, 15.5));
    draw(frame, icon, (cx - 0.5, cy - 0.5), extent, 1.5, color, clip);
}

/// 绘制「清除搜索结果」图标，12×12：三行文字，右下角叠着一个叉。
pub fn clear_results(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(
        frame,
        Icon::ClearResults,
        center,
        12.0,
        RING_STROKE,
        color,
        clip,
    );
}

/// 绘制「过滤」图标，12×11：漏斗，上沿一道横线向下收窄为一根短柄。
pub fn filter(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(frame, Icon::Filter, center, 12.0, RING_STROKE, color, clip);
}

/// 绘制「被忽略的文件」图标，约 12×12：一个文件，被一条斜线划过。
pub fn ignored_files(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(
        frame,
        Icon::IgnoredFiles,
        center,
        12.0,
        RING_STROKE,
        color,
        clip,
    );
}

/// 绘制「仅在打开的文件中搜索」图标，约 12×12：打开的文件。
pub fn open_files(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(
        frame,
        Icon::FileOpen,
        center,
        12.0,
        RING_STROKE,
        color,
        clip,
    );
}

/// 绘制「全部展开」图标，约 12×12，与「全部折叠」成对：卡片相同，卡片内是加号。
pub fn expand_all(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(
        frame,
        Icon::ExpandAll,
        center,
        12.0,
        RING_STROKE,
        color,
        clip,
    );
}

/// 绘制「替换」图标，12×12：一个圆角框（表示输入框中的文字），一支箭头从右上方横向伸来，
/// 拐弯后向下指进框内。
pub fn replace_one(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(frame, Icon::Replace, center, 12.0, RING_STROKE, color, clip);
}

/// 绘制「全部替换」图标，12×12：与「替换」相同，框下方多一道线，表示叠放。
pub fn replace_all(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(
        frame,
        Icon::ReplaceAll,
        center,
        12.0,
        RING_STROKE,
        color,
        clip,
    );
}

/// 绘制「正则」图标，约 10×11：左下一个点，右上一个星号，即「.*」。
pub fn regex(frame: &mut Frame<'_>, center: (f32, f32), color: Color, clip: Rect) {
    draw(frame, Icon::Regex, center, 14.0, GLYPH_STROKE, color, clip);
}

/// 绘制全字匹配开关中文字下方的托架：一条横线，两端向上翘，宽度为 `width`。
pub fn word_bracket(
    frame: &mut Frame<'_>,
    (cx, y): (f32, f32),
    width: f32,
    color: Color,
    clip: Rect,
) {
    let (left, right) = (cx - width / 2.0, cx + width / 2.0);
    let lines = [
        Stroke::Line(left, y - 2.5, left, y),
        Stroke::Line(left, y, right, y),
        Stroke::Line(right, y, right, y - 2.5),
    ];
    frame.stroke(&lines, GLYPH_STROKE, color, clip);
}
