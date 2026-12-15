//! 状态栏绘制。
//!
//! 左侧是当前文档的路径和临时消息；右侧依次是光标位置、行尾、编码、缩进和语言。行尾、编码、
//! 缩进可点击，点击后弹出菜单修改；语言可点击，点击后列出所有语言。

use noto_core::Lines;
use noto_i18n::t;

use super::*;
use crate::app::{StatusEntry, StatusItem, StatusKey, StatusMotion, indent_label};
use crate::icons::Direction;

mod crumbs;

/// 路径中相邻两段文字之间的距离（逻辑像素），箭头绘制在正中。
const CRUMB_GAP: f32 = 22.0;

/// 状态栏右侧相邻两项之间的距离（逻辑像素）。
const STATUS_GAP: f32 = 15.0;
/// 状态栏右端相邻两个图标的墨迹之间的距离（逻辑像素）；图标按墨迹宽度排开，宽窄不同的图标
/// 间隙一致。取自调参：略宽于图标本身，各图标清楚分开，与文字项之间的 `STATUS_GAP` 相近。
const ICON_GAP: f32 = 16.0;
/// 状态栏各图标墨迹的宽度（逻辑像素），按 2 倍缩放渲染实测：设置的齿轮、锁，以及各状态按钮
/// 共用的圆角框。
const GEAR_INK: f32 = 14.0;
/// 见 [`GEAR_INK`]。
const LOCK_INK: f32 = 12.0;
/// 见 [`GEAR_INK`]。
/// 提示种类图标的墨迹宽度（逻辑像素），与图标的绘制大小 11×11 相同。
const MARK_INK: f32 = 11.0;

/// 路径中一段的底色在文字两侧各超出的宽度（逻辑像素）。
///
/// 箭头半宽约 2.4 逻辑像素（`6.5 / 4 + 1.5 / 2`：箭头尺寸 6.5 的四分之一加半个笔宽），因此
/// 底色与相邻箭头之间还留有约 3.6 逻辑像素的间隙（`CRUMB_GAP / 2 - CRUMB_PAD - 2.4`）。
const CRUMB_PAD: f32 = 5.0;

/// 状态栏左侧一段文字截短后仍然显示的最小宽度（逻辑像素）。
///
/// 取自调参：小号界面字体下约为「…」加三四个汉字的宽度，更窄时文字无法辨认。
const MIN_TEXT: f32 = 60.0;

/// 文档组的项，按从左到右的顺序。
const DOCUMENT: &[StatusKey] = &[
    StatusKey::Words,
    StatusKey::Position,
    StatusKey::LineEnding,
    StatusKey::Encoding,
    StatusKey::Indent,
    StatusKey::Language,
];

/// 图片预览组的项，按从左到右的顺序。
const PICTURE: &[StatusKey] = &[
    StatusKey::PictureMissing,
    StatusKey::PictureSize,
    StatusKey::PictureFile,
    StatusKey::PictureFormat,
];

/// PDF 预览组的项。
const PDF: &[StatusKey] = &[StatusKey::PdfPage];

/// 状态项文字中代表错误图标的字符（Unicode 私用区）：绘制时换成图标，其后是条数。
const ERROR_MARK: char = '\u{E000}';
/// 状态项文字中代表警告图标的字符，见 [`ERROR_MARK`]。
const WARNING_MARK: char = '\u{E001}';
/// 一个图标记号所占的宽度（逻辑像素）：与前文的间距 8、图标 11、图标与条数的间距 3。
const MARK_ADVANCE: f32 = 22.0;

/// 从 `right` 起向左绘制状态栏右侧的一组项，并把可点击项的命中区域追加到 `hits`。
///
/// `group` 列出该组可能出现的全部项，`entries` 是本帧要显示的项，宽度与不透明度由 `motion`
/// 计算。`opacity` 为整组内容的不透明度，小于 1 时各项随之淡化且不可点击。返回时 `right` 位于
/// 最左一项左侧一个 `STATUS_GAP` 处。
#[allow(clippy::too_many_arguments)]
fn draw_group(
    frame: &mut Frame<'_>,
    app: &App,
    motion: &mut StatusMotion,
    animate: bool,
    group: &[StatusKey],
    entries: Vec<(StatusKey, String, Option<StatusItem>)>,
    opacity: f32,
    bar: Rect,
    right: &mut f32,
    hits: &mut Vec<(Rect, StatusItem)>,
) {
    let size = app.fonts.ui_small;
    // 占用宽度按最宽的数字计算每一位数字：光标移动时位数不变，宽度也不变。
    let widest = ('0'..='9')
        .map(|digit| {
            (
                frame.measure(Font::ui(size), digit.encode_utf8(&mut [0; 4])),
                digit,
            )
        })
        .fold((0.0, '0'), |a, b| if b.0 > a.0 { b } else { a })
        .1;
    let entries = entries
        .into_iter()
        .map(|(key, text, item)| {
            let extra = 0.0;
            let stable: String = text
                .chars()
                .map(|c| if c.is_ascii_digit() { widest } else { c })
                .collect();
            StatusEntry {
                key,
                content: measure_marked(frame, size, &text) + extra,
                width: measure_marked(frame, size, &stable) + extra,
                text,
                item,
            }
        })
        .collect();

    let p = &*app.palette;
    for row in motion.sync(group, entries, animate).into_iter().rev() {
        let w = row.width;
        *right -= w;
        let pill = Rect::new(
            *right - CRUMB_PAD,
            bar.y + 4.0,
            w + 2.0 * CRUMB_PAD,
            bar.h - 8.0,
        );
        if let Some(item) = row.item.filter(|_| opacity >= 1.0) {
            // 可点击项与路径各段的样式相同：悬停时铺按钮底色，菜单打开时显示为按下状态。
            draw_button(
                frame,
                p,
                pill,
                bar,
                app.pointer.hover == Hover::Status(item),
                app.overlays.menu_button == Some(MenuButton::Status(item)),
            );
            hits.push((pill, item));
        }
        // 内容靠右对齐。宽度过渡途中内容可能宽于占用宽度，超出部分不绘制，
        // 以免与左侧的项重叠。
        let clip = bar.intersect(Rect::new(*right, bar.y, w, bar.h));
        if let Some((text, content, alpha)) = &row.previous {
            let x = *right + w - content;
            draw_content(frame, app, x, bar, clip, text, row.key, alpha * opacity);
        }
        let (text, content) = &row.text;
        let x = *right + w - content;
        draw_content(frame, app, x, bar, clip, text, row.key, row.alpha * opacity);
        *right -= STATUS_GAP * row.share;
    }
}

/// 在 `x` 处绘制 `key` 一项的内容，不透明度为 `alpha`，超出 `clip` 的部分不绘制。
#[allow(clippy::too_many_arguments)]
fn draw_content(
    frame: &mut Frame<'_>,
    app: &App,
    x: f32,
    bar: Rect,
    clip: Rect,
    text: &str,
    key: StatusKey,
    alpha: f32,
) {
    if alpha <= 0.0 {
        return;
    }
    let p = &*app.palette;
    let fade = |c: Color| c.alpha(c.a * alpha);
    let ink = p.text_muted;
    let _ = key;
    let mut x = x;
    // 文字中的图标记号换成错误、警告图标，颜色与行号栏的问题圆点相同。
    let mut rest = text;
    while let Some(at) = rest.find([ERROR_MARK, WARNING_MARK]) {
        x = ui_text_small(frame, app, x, bar, &rest[..at], fade(ink), clip);
        let center = (
            x + 8.0 + MARK_INK / 2.0,
            icon_center_y(app, bar, app.fonts.ui_small),
        );
        if rest[at..].starts_with(ERROR_MARK) {
            icons::error(frame, center, fade(p.error), clip);
        } else {
            icons::warning(frame, center, fade(p.warning), clip);
        }
        x += MARK_ADVANCE;
        rest = &rest[at + ERROR_MARK.len_utf8()..];
    }
    ui_text_small(frame, app, x, bar, rest, fade(ink), clip);
}

/// 返回状态项文字 `text` 按小号界面字体绘制的宽度（逻辑像素），图标记号按 [`MARK_ADVANCE`] 计。
fn measure_marked(frame: &mut Frame<'_>, size: f32, text: &str) -> f32 {
    let is_mark = |c| c == ERROR_MARK || c == WARNING_MARK;
    let marks = text.chars().filter(|&c| is_mark(c)).count();
    let words: f32 = (text.split(is_mark))
        .map(|part| frame.measure(Font::ui(size), part))
        .sum();
    words + MARK_ADVANCE * marks as f32
}

/// 绘制状态栏，并更新路径段和右侧可点击项的命中区域（`StatusState::crumb_hits`、
/// `StatusState::hits`）。
pub(super) fn draw_status(app: &mut App, frame: &mut Frame<'_>) {
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    let bar = app.layout.status;
    frame.surface(bar, p.frame_bg);
    // Vim 模式的命令行与查找占用整行。
    if app.vim_prompt_open() {
        draw_command_line(app, frame);
        return;
    }
    // 隐藏时只剩窗口底边的边距，没有可以点击的项。
    if !app.status_bar_shown() {
        return;
    }
    // 绘制各组时同时读取 `app`，因此过渡状态先移出，绘制结束后恢复。
    let animate = app.animate_status();
    let mut motion = std::mem::take(&mut app.status.motion);

    let doc = app.editor.active();
    // 无法显示文本的文件没有光标、编码等信息；仍在读取中的文件这些信息也尚不可用。
    let shown = doc.filter(|d| d.shows_text() && !d.is_pending());
    let mut right = bar.right() - 14.0;
    let mut status_hits = Vec::new();

    // 最右边始终是设置按钮，不随模块和当前文档变化：悬停时与其他可点击项一样铺按钮底色。
    let item = StatusItem::Settings;
    let (pill, center) = icon_slot(bar, &mut right, GEAR_INK, 1.0);
    let hovered = app.pointer.hover == Hover::Status(item);
    draw_button(frame, p, pill, bar, hovered, false);
    let color = if hovered { p.text } else { p.text_muted };
    icons::gear(frame, center, color, bar);
    status_hits.push((pill, item));

    draw_missed_notices(app, frame, bar, &mut right, &mut status_hits);

    // 文档因自身的状态而只读时不显示。
    if let Some(doc) = shown.filter(|doc| doc.can_lock()) {
        let item = StatusItem::ReadOnly;
        let (pill, center) = icon_slot(bar, &mut right, LOCK_INK, 1.0);
        let locked = doc.readonly_reason().is_some();
        let hovered = app.pointer.hover == Hover::Status(item);
        let pressed = app.overlays.menu_button == Some(MenuButton::Status(item));
        draw_button(frame, p, pill, bar, hovered || locked, pressed);
        let color = if locked || hovered {
            p.text
        } else {
            p.text_muted
        };
        icons::status_lock(frame, center, !locked, color, bar);
        status_hits.push((pill, item));
    }

    // 图片、SVG 预览：依次显示图片大小（像素）、文件大小、格式，以及 SVG 中未能绘制的特性。
    // 切换源代码与预览的按钮在标签栏右端（`Layout::preview`）。
    let mut items = Vec::new();
    if let Some(picture) = doc.and_then(|d| d.picture()) {
        if !picture.missing().is_empty() {
            let features = picture.missing().join(t!("workspace-list-separator"));
            let text = t!("workspace-status-not-shown", features = features);
            items.push((StatusKey::PictureMissing, text, None));
        }
        let size = format!("{} × {}", picture.width, picture.height);
        items.push((StatusKey::PictureSize, size, None));
        let file = noto_preview::image::size_label(picture.file_size);
        items.push((StatusKey::PictureFile, file, None));
        items.push((StatusKey::PictureFormat, picture.format.to_owned(), None));
    }
    draw_group(
        frame,
        app,
        &mut motion,
        animate,
        PICTURE,
        items,
        1.0,
        bar,
        &mut right,
        &mut status_hits,
    );

    // PDF 预览：视口中线所在的页和总页数。
    let mut items = Vec::new();
    if let Some((page, total)) = app.preview.pdf.page {
        let text = t!("preview-pdf-page", page = page + 1, total = total);
        items.push((StatusKey::PdfPage, text, None));
    }
    draw_group(
        frame,
        app,
        &mut motion,
        animate,
        PDF,
        items,
        1.0,
        bar,
        &mut right,
        &mut status_hits,
    );

    let mut items = Vec::new();
    if let Some(doc) = shown {
        let (line, col) = doc.text().pos_to_line_col(doc.selection.head);
        let selected = doc.selection.to() - doc.selection.from();
        let language = doc.highlighter.language();
        let extra = doc.extra_selections();
        let position = if extra.is_empty() {
            let position = format!("{}:{}", line + 1, col + 1);
            // 选区跨过多行时同时显示行数。
            match (selected, doc.text().lines_spanned(doc.selection.range())) {
                (0, _) => position,
                (n, 1) => t!(
                    "workspace-status-position-selected",
                    position = position,
                    count = n
                ),
                (n, lines) => t!(
                    "workspace-status-position-lines",
                    position = position,
                    lines = lines,
                    count = n
                ),
            }
        } else {
            // 多光标：显示选区个数和一共选中的字符数。
            let count = extra.len() + 1;
            match selected + doc.extra_selected_chars() {
                0 => t!("workspace-status-selections", count = count),
                n => t!(
                    "workspace-status-selections-chars",
                    count = count,
                    chars = n
                ),
            }
        };
        let indent = indent_label(doc.indent(), doc.tab_width(app.editor.tab_width));
        // 仅供查看的标签（格式化输出）没有可修改的缩进、行尾和编码。
        let clickable = |item| doc.title.is_none().then_some(item);

        items = vec![(StatusKey::Position, position, Some(StatusItem::Position))];
        if let Some((total, selected)) = app.word_count() {
            let words = match selected {
                0 => t!("workspace-status-words", count = total),
                n => t!(
                    "workspace-status-words-selected",
                    selected = n,
                    count = total
                ),
            };
            items.insert(0, (StatusKey::Words, words, None));
        }
        items.extend([
            (
                StatusKey::LineEnding,
                doc.line_ending.label().to_owned(),
                clickable(StatusItem::LineEnding),
            ),
            (
                StatusKey::Encoding,
                noto_editor::encoding::label(doc.encoding).to_owned(),
                clickable(StatusItem::Encoding),
            ),
            (StatusKey::Indent, indent, clickable(StatusItem::Indent)),
            (
                StatusKey::Language,
                language.name.to_owned(),
                clickable(StatusItem::Language),
            ),
        ]);
    } else if let Some(view) = doc.and_then(|d| d.hex.as_deref()) {
        // 十六进制视图：光标所在的偏移和选中的字节数；编码一项可以切回文本。
        let range = view.selection();
        let offset = format!("0x{:X}", view.head);
        let position = match range.end - range.start {
            0 | 1 => t!("hex-status-offset", offset = offset),
            n => t!("hex-status-selected", offset = offset, count = n),
        };
        let hex = t!("editor-encoding-hex").to_owned();
        items = vec![
            (StatusKey::Position, position, Some(StatusItem::Position)),
            (StatusKey::Encoding, hex, Some(StatusItem::Encoding)),
        ];
    }
    draw_group(
        frame,
        app,
        &mut motion,
        animate,
        DOCUMENT,
        items,
        1.0,
        bar,
        &mut right,
        &mut status_hits,
    );

    if let Some(doc) = shown {
        // 只读和大文件是需要留意的状态，用带底色的小胶囊排在右侧一组的最左边。
        let flags = [
            (doc.readonly, t!("workspace-status-readonly"), true),
            (doc.is_large(), t!("workspace-status-large-file"), false),
        ];

        for (_, text, locked) in flags.into_iter().filter(|(on, ..)| *on) {
            let icon_w = if locked { 13.0 } else { 0.0 };
            let w = frame.measure(Font::ui(app.fonts.ui_small), text) + icon_w + 16.0;
            let chip = Rect::new(right + 8.0 - w, bar.y + 4.0, w, bar.h - 8.0);
            frame.rounded(chip, chip.h / 2.0, p.selected_inactive);

            if locked {
                let cy = icon_center_y(app, chip, app.fonts.ui_small);
                icons::lock(frame, (chip.x + 13.0, cy), p.text_muted, bar);
            }

            let x = chip.x + 8.0 + icon_w;
            ui_text_small(frame, app, x, chip, text, p.text_muted, bar);
            right = chip.x - 10.0;
        }
    }

    let left = Rect::new(bar.x, bar.y, (right - 16.0 - bar.x).max(0.0), bar.h);
    let mut x = bar.x + 14.0;
    let mut hits = Vec::new();

    // 消息和 Vim 模式的状态先占位，消息最多占左侧的一半；路径和键路径排在余下的宽度内。
    let size = app.fonts.ui_small;
    let half = left.w / 2.0;
    let vim = app.vim_status();
    let message = app.status_text().map(std::borrow::Cow::into_owned);
    let message = message.as_deref();
    let mut reserved = 0.0;
    if let Some(vim) = &vim {
        reserved += frame.measure(Font::ui(size), vim) + 16.0;
    }
    if let Some(message) = message {
        reserved += frame.measure(Font::ui(size), message).min(half);
    }

    if doc.is_some() {
        let crumbs = app.crumbs();
        let budget = (left.right() - x - 24.0 - reserved).max(0.0);
        // 工作区以外的文件只有一段完整路径，最多占左侧的一半。
        let max = if crumbs.len() == 1 {
            budget.min(half)
        } else {
            budget
        };
        let names: Vec<&str> = crumbs.iter().map(|crumb| crumb.name.as_str()).collect();
        let path = crumbs.first().is_some_and(|crumb| crumb.path.is_some());
        let shown = crumbs::fit(frame, &names, path, size, max);
        let used = crumbs::width(frame, &shown, size);

        for (at, part) in shown.iter().enumerate() {
            let (i, name) = (part.index, &part.name);
            let crumb = i.map(|i| &crumbs[i]);
            if at > 0 {
                let arrow = (
                    x + CRUMB_GAP / 2.0,
                    icon_center_y(app, bar, app.fonts.ui_small),
                );
                icons::chevron(frame, arrow, 6.5, Direction::Right, p.text_dim, left);
                x += CRUMB_GAP;
            }

            // 有路径的段可点击：悬停时铺按钮底色，其目录菜单打开时显示为按下状态。
            if let Some(i) = i.filter(|_| crumb.is_some_and(|crumb| crumb.path.is_some())) {
                let w = frame.measure(Font::ui(app.fonts.ui_small), name);
                let pill = Rect::new(x - CRUMB_PAD, bar.y + 4.0, w + 2.0 * CRUMB_PAD, bar.h - 8.0);
                let hovered = app.pointer.hover == Hover::Crumb(i);
                draw_button(
                    frame,
                    p,
                    pill,
                    left,
                    hovered,
                    app.overlays.menu_button == Some(MenuButton::Crumb(i)),
                );
                if pill.x < left.right() {
                    let visible = pill.w.min(left.right() - pill.x);
                    hits.push((Rect::new(pill.x, pill.y, visible, pill.h), i));
                }
            }

            let color = if i.is_some_and(|i| i + 1 == crumbs.len()) {
                p.text
            } else {
                p.text_muted
            };
            x = ui_text_small(frame, app, x, bar, name, color, left);
        }

        // 配置文件中光标所在的键路径：接在文件名之后，颜色较淡，放不下时从中间截短，余下的
        // 宽度不超过 `MIN_TEXT` 时不显示。
        let room = budget - used - CRUMB_GAP;
        if let Some(path) = app.key_path().filter(|_| room > MIN_TEXT) {
            let arrow = (
                x + CRUMB_GAP / 2.0,
                icon_center_y(app, bar, app.fonts.ui_small),
            );
            icons::chevron(frame, arrow, 6.5, Direction::Right, p.text_dim, left);
            x += CRUMB_GAP;
            let path = ellipsize(frame, &path, app.fonts.ui_small, room);
            x = ui_text_small(frame, app, x, bar, &path, p.text_muted, left);
        }

        x += 24.0;
    }

    // Vim 模式的状态（模式、未完成的按键）排在消息之前。
    if let Some(vim) = vim {
        x = ui_text_small(frame, app, x, bar, &vim, p.text, left) + 16.0;
    }

    // 消息放不下时从中间截短，悬停时提示全文；可用宽度不超过 `MIN_TEXT` 时不显示。
    let room = left.right() - x;
    app.hits.status_message = None;
    if let Some(message) = message
        && room > MIN_TEXT
    {
        let shown = ellipsize(frame, message, app.fonts.ui_small, room);
        let end = ui_text_small(frame, app, x, bar, &shown, p.status_message, left);
        if shown != message {
            app.hits.status_message = Some(Rect::new(x, bar.y, end - x, bar.h));
        }
    }

    app.status.motion = motion;
    app.hits.crumbs = hits;
    app.hits.status = status_hits;
}

/// 在状态栏所在的一行绘制 Vim 模式的命令行或查找：开头是 `:`、`/` 或 `?`，其后是输入框。
fn draw_command_line(app: &mut App, frame: &mut Frame<'_>) {
    let Some(mut field) = app.bars.goto_input.take() else {
        return;
    };
    let p = &*app.palette;
    let bar = app.layout.status;
    let title = match app.bars.prompt_kind {
        crate::app::PromptKind::VimSearch { forward: true } => "/",
        crate::app::PromptKind::VimSearch { forward: false } => "?",
        _ => ":",
    };
    let start = super::ui_text(frame, app, bar.x + 14.0, bar, title, p.text, bar) + 2.0;
    let area = Rect::new(start, bar.y, (bar.right() - 14.0 - start).max(0.0), bar.h);
    let focused = app.focus == crate::app::Focus::Prompt;
    let caret = super::fields::draw_bar_field(app, frame, area, &mut field, "", focused);
    app.bars.goto_input = Some(field);
    if caret.is_some() {
        app.ime.cursor = caret;
    }
    // 状态栏的各项没有绘制，不可点击。
    app.hits.crumbs = Vec::new();
    app.hits.status = Vec::new();
}

/// 在 `right` 左边排一个墨迹宽 `ink` 的图标按钮，`right` 左移该宽度与 [`ICON_GAP`]（乘以
/// `share`：开关模块时左边各项跟着滑动）；返回按钮底色的范围和图标的中心。
fn icon_slot(bar: Rect, right: &mut f32, ink: f32, share: f32) -> (Rect, (f32, f32)) {
    let cx = *right - ink / 2.0;
    *right -= (ink + ICON_GAP) * share;
    let w = icons::SIDEBAR_WIDTH + 2.0 * CRUMB_PAD;
    let pill = Rect::new(cx - w / 2.0, bar.y + 4.0, w, bar.h - 8.0);
    (pill, (cx, bar.y + bar.h / 2.0))
}

/// 绘制错过提示的提醒：有未经查看即收起的警告或出错时出现，图标为其中最严重的种类。`right`
/// 是左边剩下的右沿，画完后左移。
fn draw_missed_notices(
    app: &App,
    frame: &mut Frame<'_>,
    bar: Rect,
    right: &mut f32,
    hits: &mut Vec<(Rect, StatusItem)>,
) {
    let missed = app.notices.missed();
    let share = app.motion.presence_fx.notices.share(missed.is_some());
    if share <= 0.0 {
        return;
    }
    let opacity = app.motion.presence_fx.notices.opacity(missed.is_some());
    let item = StatusItem::Notices;
    let (pill, center) = icon_slot(bar, right, MARK_INK, share);
    let hovered = missed.is_some() && app.pointer.hover == Hover::Status(item);
    frame.with_opacity(opacity, |frame| {
        draw_button(frame, &app.palette, pill, bar, hovered, false);
        let kind = missed.unwrap_or(crate::app::NoticeKind::Warning);
        super::overlays::draw_kind_icon(app, frame, kind, center, bar);
    });
    if missed.is_some() {
        hits.push((pill, item));
    }
}

#[cfg(test)]
mod tests;
