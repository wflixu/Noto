//! 悬停提示：停留满 `TOOLTIP_DELAY` 后淡入，按目标放在按钮下方、旁边或从鼠标处开始。

use std::borrow::Cow;

use super::*;
use crate::app::ResultRow;

/// 绘制按钮的悬停提示。
///
/// 鼠标在按钮上停留满 `TOOLTIP_DELAY`（500 毫秒）才显示，避免鼠标扫过时闪现。提示位于按钮
/// 下方并水平居中；下方放不下时（状态栏上的按钮）改在上方；概览标尺上的提示位于标尺左侧。
pub(super) fn draw_tooltip(app: &mut App, frame: &mut Frame<'_>) {
    // 停留时间不足时不拼接提示文字，也不查找命中框。
    let rested = app
        .overlays
        .tooltip
        .since
        .is_some_and(|since| since.elapsed() >= TOOLTIP_DELAY);
    // 鼠标刚离开的提示在原处淡出。
    if let Some((button, label, place, clock)) = &app.overlays.tooltip.leaving {
        draw_tip(app, frame, (*button, label, *place), clock.fade_out());
    }
    if !rested {
        return;
    }

    let tip = workspace::panel::tooltip(app)
        .or_else(|| workspace::search_dialog::tooltip(app))
        .or_else(|| button_tip(app))
        .or_else(|| link_tip(app))
        .or_else(|| app.hits.name_tip.clone())
        .or_else(|| tree_tip(app));
    let Some((button, label)) = tip else {
        return;
    };
    use crate::app::animation::TipPlace;
    let place = match app.pointer.hover {
        Hover::MarkdownInsert(..) => TipPlace::Beside,
        // 列表的一行：提示从开始悬停时鼠标的位置开始。
        Hover::TreeRow(_) | Hover::Result(_) => TipPlace::Pointer,
        _ => TipPlace::Below,
    };
    let place = match place {
        TipPlace::Pointer => TipPlace::Pointer,
        _ => place,
    };
    let (button, place) = match place {
        TipPlace::Pointer => (
            Rect::new(app.overlays.tooltip.pointer_x, button.y, 0.0, button.h),
            place,
        ),
        _ => (button, place),
    };
    frame.with_opacity(app.tooltip_opacity(), |frame| {
        draw_tip_card(app, frame, button, &label, place);
    });
    *app.overlays.tooltip.last.borrow_mut() = Some((button, label, place));
}

/// 用提示框显示长名称时，把本帧本应展开全名的行改记为提示，不再展开。
///
/// 合并显示的目录和拖动文件时的文件树照常展开：展开后才点得到、放得进其中各级。
pub(super) fn keep_long_names_in_place(app: &mut App, frame: &mut Frame<'_>) {
    if !app.long_names_in_tooltip() {
        return;
    }
    let mut tip = None;
    if let Some(index) = app.overflow_candidate()
        && app.tree_dragging().is_none()
        && let Some(ws) = &app.editor.workspace
        && let Some(entry) = ws.rows().get(index)
        && entry.chain().is_empty()
    {
        let row = workspace::sidebar::overflow_row(app, index);
        if workspace::sidebar::tree_name_cut(app, frame, entry, row) {
            let mut text = (app.relative_path(&entry.path)).unwrap_or_else(|| entry.name.clone());
            if let Some(details) = app.tree_details_of(index) {
                text = format!("{text}\n{details}");
            }
            tip = Some((row, text));
        }
        app.panels.tree.overflow = None;
    }
    if let Some(overflow) = app.panels.global.overflow.take()
        && let Some(&ResultRow::File(f)) = app.panels.global.rows().get(overflow.index)
        && let Some(file) = app.panels.global.engine.results.get(f)
    {
        let row = app.result_row_rect(overflow.index);
        tip = Some((row, file.relative.clone()));
    }
    app.hits.name_tip = tip;
}

/// 返回鼠标所在的文件树中文件的详情（设置 `tree.showDetails` 打开时）：对着这一行，文字是大小和
/// 修改时间。
fn tree_tip(app: &App) -> Option<(Rect, String)> {
    let Hover::TreeRow(index) = app.pointer.hover else {
        return None;
    };
    Some((app.hits.tree_hovered?, app.tree_details_of(index)?))
}

/// 返回鼠标所在按钮（查找条、文件树、侧栏、预览切换、格式工具栏等）的提示：对着的范围和文字；
/// 鼠标不在这些按钮上时为 `None`。
fn button_tip(app: &App) -> Option<(Rect, String)> {
    Some(match app.pointer.hover {
        Hover::Search(button) => (app.layout.search_parts().rect(button), button.label()),
        Hover::TreeTool(tool) => match app.hits.tree_tools.iter().find(|(_, t)| *t == tool) {
            Some(&(button, _)) => (button, tool.label().to_owned()),
            None => return None,
        },
        Hover::TreeMore => (
            app.hits.tree_more?,
            t!("workspace-tip-more-actions").to_owned(),
        ),
        Hover::SidebarButton => (
            app.layout.sidebar_button,
            crate::layout::with_key(t!("cmd-toggle-sidebar"), Some(Action::ToggleSidebar)),
        ),
        Hover::Browser => (app.layout.browser, t!("preview-browser-open").to_owned()),
        Hover::HttpRun(line) => match app.hits.http_runs.iter().find(|(_, l)| *l == line) {
            Some(&(button, _)) => (
                button,
                crate::layout::with_key(
                    match app.http_sending(line) {
                        true => t!("editor-http-cancel"),
                        false => t!("cmd-send-http-request"),
                    },
                    Some(Action::SendHttpRequest),
                ),
            ),
            None => return None,
        },
        Hover::Preview(mode) => {
            use noto_editor::PreviewMode::*;
            let [source, split, preview] = crate::layout::preview_segments(app.layout.preview);
            // 「预览」对应 ⇧⌘V（在源代码与预览之间切换）。
            match mode {
                Source => (source, t!("preview-mode-source").to_owned()),
                Split => (split, t!("preview-mode-split").to_owned()),
                Preview => (
                    preview,
                    crate::layout::with_key(
                        t!("preview-mode-preview"),
                        Some(Action::TogglePreview),
                    ),
                ),
            }
        }
        // 格式工具栏的按钮：名字和快捷键。
        Hover::SelectionTool(tool) => {
            let &(rect, _) = app.hits.selection_tools.iter().find(|(_, t)| *t == tool)?;
            (
                rect,
                crate::layout::with_key(tool.label(), Some(tool.action())),
            )
        }
        // Markdown 预览拖动把手上下方的插入块按钮：提示在上方或下方插入块。
        Hover::MarkdownInsert(element, side) => {
            let rect = app.preview.markdown.insert_rect(app, element, side)?;
            let label = match side {
                crate::app::preview::markdown::drag::InsertSide::Above => {
                    t!("preview-markdown-insert-above")
                }
                crate::app::preview::markdown::drag::InsertSide::Below => {
                    t!("preview-markdown-insert-below")
                }
            };
            (rect, label.to_owned())
        }
        _ => return None,
    })
}

/// 返回鼠标所在的链接（Markdown 预览）的提示；鼠标不在链接上时为 `None`。
fn link_tip(app: &App) -> Option<(Rect, String)> {
    let key = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    };
    Some(match app.pointer.hover {
        // Markdown 预览中的链接：提示地址，脚注的编号提示脚注的内容；可编辑的预览中另起一行
        // 说明怎样打开。
        Hover::MarkdownLink(i) | Hover::MarkdownLinkText(i) if !app.markdown_link_is_control(i) => {
            let (rect, url, _) = app.hits.markdown_links.get(i)?;
            let note = (url.strip_prefix("#fn-"))
                .and_then(|n| app.preview.markdown.parsed.as_ref()?.footnote_text(n));
            let text = match note {
                Some(note) => note,
                None if url.starts_with("#fnref-") => return None,
                None => url.clone(),
            };
            // 无法打开的链接另起一行显示原因。
            let text = match app.preview.markdown.links.get(url) {
                Some(broken) => format!("{text}\n{}", broken.reason()),
                None => text,
            };
            match app.pointer.hover {
                Hover::MarkdownLinkText(_) => {
                    let hint = t!("preview-markdown-link-hint", key = key);
                    (*rect, format!("{text}\n{hint}"))
                }
                _ => (*rect, text),
            }
        }
        _ => return None,
    })
}

/// 画一条提示：对着 `button`，文字 `label`，位置见 [`crate::app::animation::TipPlace`]。整条
/// 按 `opacity` 变淡，用于淡入淡出。
fn draw_tip(
    app: &App,
    frame: &mut Frame<'_>,
    tip: (Rect, &str, crate::app::animation::TipPlace),
    opacity: f32,
) {
    let (button, label, place) = tip;
    frame.with_opacity(opacity, |frame| {
        draw_tip_card(app, frame, button, label, place);
    });
}

/// 立即在 `anchor` 下方（放不下时在上方）绘制悬停提示卡片，不等待悬停延迟。
pub(super) fn draw_instant_tip(app: &App, frame: &mut Frame<'_>, anchor: Rect, label: &str) {
    draw_tip_card(
        app,
        frame,
        anchor,
        label,
        crate::app::animation::TipPlace::Below,
    );
}

/// 绘制一张常规悬停提示。
fn draw_tip_card(
    app: &App,
    frame: &mut Frame<'_>,
    button: Rect,
    label: &str,
    place: crate::app::animation::TipPlace,
) -> Rect {
    let p = &*app.palette;
    // 提示分「名称   快捷键」两栏，快捷键以淡色显示在右侧，两栏间距至少 16 逻辑像素。含 `\n` 时
    // 第一段为正文，其余各段为淡色说明（如标签的文件名和所在目录）。
    let (name, key) = match label.split_once(crate::layout::TIP_KEY) {
        Some((name, key)) => (name, Some(key)),
        None => (label, None),
    };
    // 外部文字中的 Tab 按空格显示。
    let name = match name.contains('\t') {
        true => Cow::Owned(name.replace('\t', "    ")),
        false => Cow::Borrowed(name),
    };
    let name = name.as_ref();
    let size = app.fonts.ui_small;
    let key_w = key.map_or(0.0, |k| 16.0 + frame.measure(Font::ui(size), k));
    // 提示宽度不超过 `TOOLTIP_MAX_WIDTH`，也不超出窗口（左右各留 4 逻辑像素边距）；
    // 文字区再减去左右各 10 逻辑像素的内边距。
    let max_width = TOOLTIP_MAX_WIDTH.min(app.layout.window.w - 8.0);
    let room = max_width - 20.0;
    let lines = tip_lines(name, room, key_w, |piece| {
        frame.measure(Font::ui(size), piece)
    });
    let name_w = lines
        .iter()
        .map(|(line, _)| frame.measure(Font::ui(size), line))
        .fold(0.0, f32::max);
    let width = (name_w + key_w + 20.0).min(max_width);
    // 单行高 26 逻辑像素，每多一行增加 18。
    let height = 8.0 + TIP_LINE * lines.len() as f32;
    let rect = tip_rect(
        app,
        button,
        place,
        (false, app.layout.window),
        width,
        height,
    );
    draw_card(frame, p, rect, RADIUS_ROW, p.popup_bg);
    for (i, &(line, body)) in lines.iter().enumerate() {
        let row = tip_row(rect, i);
        let color = if body { p.text } else { p.text_dim };
        ui_text_small(frame, app, rect.x + 10.0, row, line, color, rect);
    }
    if let Some(key) = key {
        let w = frame.measure(Font::ui(size), key);
        ui_text_small(
            frame,
            app,
            rect.right() - 10.0 - w,
            tip_row(rect, 0),
            key,
            p.text_dim,
            rect,
        );
    }
    rect
}

/// 悬停提示的行高（逻辑像素，18）。
///
/// 容纳小号界面字体和等宽说明文字，同时让多行说明保持紧凑。
pub(in crate::view) const TIP_LINE: f32 = 18.0;

/// 返回一张提示卡中指定行的文字区域。
fn tip_row(card: Rect, line: usize) -> Rect {
    Rect::new(
        card.x,
        card.y + 4.0 + TIP_LINE * line as f32,
        card.w,
        TIP_LINE,
    )
}

/// 按目标和可用区域定位悬停或签名卡片。
///
/// `above` 为真时优先放在目标上方。卡片在 `bounds` 内的一侧放不下时改放另一侧，两侧都放不下时
/// 放在空间较大的一侧。水平方向只限制在窗口内。
fn tip_rect(
    app: &App,
    button: Rect,
    place: crate::app::animation::TipPlace,
    (above, bounds): (bool, Rect),
    width: f32,
    height: f32,
) -> Rect {
    use crate::app::animation::TipPlace;

    if place == TipPlace::Beside {
        // 默认放在目标左侧、垂直居中，不遮挡鼠标和右侧正文；左侧放不下时改到右侧。
        let left = button.x - 8.0 - width;
        let x = if left >= 4.0 {
            left
        } else {
            let right = (app.layout.window.right() - width - 4.0).max(4.0);
            (button.right() + 8.0).min(right)
        };
        let top = (app.layout.window.bottom() - height - 4.0).max(4.0);
        let y = (button.y + button.h / 2.0 - height / 2.0).clamp(4.0, top);
        Rect::new(x, y, width, height)
    } else {
        let (up, down) = (button.y - 6.0 - height, button.bottom() + 6.0);
        let fits_up = up >= bounds.y;
        let fits_down = down + height <= bounds.bottom();
        let y = match (above, fits_up, fits_down) {
            (true, true, _) | (false, true, false) => up,
            (_, _, true) => down,
            _ if button.y - bounds.y > bounds.bottom() - button.bottom() => up,
            _ => down,
        };
        // 对着一行时文字从鼠标处开始，对着按钮时居中。
        let x = match place {
            TipPlace::Pointer => button.x - 10.0,
            _ => button.x + (button.w - width) / 2.0,
        };
        let right = (app.layout.window.right() - width - 4.0).max(4.0);
        Rect::new(x.clamp(4.0, right), y, width, height)
    }
}

/// 把提示正文 `name` 按宽度 `room`（逻辑像素）折行，返回各行及其是否属于正文段。
///
/// `name` 以 `\n` 分段，第一段为正文，其余为说明；正文折出的各行都属于正文段。快捷键只占
/// 第一行，因此第一段的宽度再减去 `key_w`。`measure` 返回一段文字的宽度（逻辑像素）。
pub(super) fn tip_lines(
    name: &str,
    room: f32,
    key_w: f32,
    mut measure: impl FnMut(&str) -> f32,
) -> Vec<(&str, bool)> {
    let mut lines = Vec::new();
    for (i, part) in name.split('\n').enumerate() {
        let width = (room - if i == 0 { key_w } else { 0.0 }).max(1.0);
        let wrapped = crate::layout::wrap_text(part, width, &mut measure);
        lines.extend(wrapped.into_iter().map(|line| (line, i == 0)));
    }
    lines
}
