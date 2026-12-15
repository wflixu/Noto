//! 一行在行号栏里的部分：行号、书签和问题圆点、`.http` 文件发送请求的按钮和折叠箭头。

use super::*;

impl Screen<'_> {
    /// 行号；有光标的行颜色深一些。
    ///
    /// `number` 是复用的缓冲区。
    pub(super) fn draw_number(&self, frame: &mut Frame<'_>, row: &Row<'_>, number: &mut String) {
        let (p, gutter, line) = (&*self.app.palette, self.gutter, row.line);
        number.clear();
        // 相对行号：当前行显示行号，其余各行显示与当前行的距离。
        let shown = match self.relative {
            true if line != self.caret_line => line.abs_diff(self.caret_line),
            _ => line + 1,
        };
        let _ = write!(number, "{shown}");
        let number_x = gutter.right() - GUTTER_PADDING - number.len() as f32 * self.cell;
        let number_color =
            if line == self.caret_line || self.extra_carets.iter().any(|c| c.0 == line) {
                p.gutter_text_current
            } else {
                p.gutter_text
            };
        frame.text(
            Font::mono(self.app.fonts.code),
            (number_x, row.gutter_baseline),
            number,
            number_color,
            gutter,
        );
    }

    /// 书签绘制在行号左侧的空白处，没有书签时画 LaTeX 的错误红点。
    pub(super) fn draw_bookmark(&self, frame: &mut Frame<'_>, row: &Row<'_>) {
        if self.doc.bookmarks().contains(row.line) {
            let center = self.bookmark_center(row);
            icons::bookmark(frame, center, self.app.palette.accent, self.gutter);
        } else if self.problems.binary_search(&row.line).is_ok() {
            self.draw_problem_dot(frame, row, self.app.palette.error);
        }
    }

    /// 返回本行书签的中心：行号左侧的空白处。
    fn bookmark_center(&self, row: &Row<'_>) -> (f32, f32) {
        (
            self.gutter.x + GUTTER_PADDING / 2.0 + 1.0,
            row.gutter_y + self.lh / 2.0,
        )
    }

    /// 在书签的位置绘制颜色为 `color`、直径为 [`PROBLEM_DOT`] 的问题圆点，返回圆点所在的一格
    /// （宽 [`GUTTER_PADDING`]、高一行），供悬停时显示说明。
    pub(super) fn draw_problem_dot(
        &self,
        frame: &mut Frame<'_>,
        row: &Row<'_>,
        color: Color,
    ) -> Rect {
        let center = self.bookmark_center(row);
        let r = PROBLEM_DOT / 2.0;
        let dot = Rect::new(center.0 - r, center.1 - r, PROBLEM_DOT, PROBLEM_DOT);
        frame.rect_clipped(dot, r, color, self.gutter);
        Rect::new(self.gutter.x, row.gutter_y, GUTTER_PADDING, self.lh)
    }

    /// `.http` 文件中请求行的发送按钮，位于书签的位置（该行有书签时不画），位置记入 `hits`。
    ///
    /// 发送中的请求转动（关闭动画效果时是静止的停止方块），点击即取消；刚结束的请求显示结果
    /// （成功为对勾，失败为叉），随后淡回发送按钮。
    pub(super) fn draw_http_run(&self, frame: &mut Frame<'_>, row: &Row<'_>, hits: &mut LineHits) {
        use crate::app::editor::http::RunMark;

        let Some(requests) = &self.http_requests else {
            return;
        };
        if requests.binary_search(&row.line).is_err() || self.doc.bookmarks().contains(row.line) {
            return;
        }
        let (app, p, gutter) = (self.app, &*self.app.palette, self.gutter);
        let button = Rect::new(gutter.x, row.gutter_y, GUTTER_PADDING, self.lh);
        if app.pointer.hover == Hover::HttpRun(row.line) {
            frame.rect_clipped(button.inset(1.0, 1.0), RADIUS_ROW, p.hover, gutter);
        }
        let center = (button.x + button.w / 2.0, button.y + button.h / 2.0);
        let mark = (self.http_mark)
            .filter(|&(line, _)| line == row.line)
            .map(|(_, mark)| mark);
        match mark {
            Some(RunMark::Running) if app.animations_on() => {
                icons::spinner(frame, center, 4.0, icons::spin_turn(), p.git_added, gutter);
            }
            Some(RunMark::Running) => {
                let stop = Rect::new(center.0 - 3.5, center.1 - 3.5, 7.0, 7.0);
                frame.rect_clipped(stop, 1.0, p.git_added, gutter);
            }
            Some(RunMark::Done { ok, shown }) => {
                frame.with_opacity(1.0 - shown, |frame| {
                    icons::play_solid(frame, center, p.git_added, gutter);
                });
                frame.with_opacity(shown, |frame| match ok {
                    true => icons::check(frame, center, 8.0, p.git_added, gutter),
                    false => icons::close(frame, center, 7.0, p.error, gutter),
                });
            }
            None => icons::play_solid(frame, center, p.git_added, gutter),
        }
        hits.push((button, row.line));
    }

    /// 折叠箭头：已折叠的行、鼠标在行号栏上时可折叠的行，以及动画中转动的那一个。
    pub(super) fn draw_fold_arrow(&self, frame: &mut Frame<'_>, row: &Row<'_>) {
        let line = row.line;
        let turn = self
            .turning
            .filter(|&(at, _)| at == line)
            .map(|(_, open)| open);
        if row.collapsed || turn.is_some() || self.foldable.contains(&line) {
            let gutter = self.gutter;
            let column = fold_column(gutter);
            // 折叠箭头位于行号栏中靠近文本的一侧，远离行号。
            let center = (
                column.x + column.w / 2.0 + 1.0,
                row.gutter_y + self.lh / 2.0,
            );
            // 展开时朝下，折叠时朝右，动画中在两者之间转动。
            let open = turn.unwrap_or(if row.collapsed { 0.0 } else { 1.0 });
            let angle = open * std::f32::consts::FRAC_PI_2;
            icons::chevron_turned(frame, center, 6.0, angle, self.app.palette.text_dim, gutter);
        }
    }
}
