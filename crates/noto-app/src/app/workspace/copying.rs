//! 文件树里在后台进行的复制（拖入、粘贴、从远端下载）：超过一定时间还没有结束时在右上角显示
//! 进度，可以取消。

use std::sync::Arc;
use std::time::{Duration, Instant};

use noto_editor::Copying;
use noto_editor::paste::CopyError;
use noto_i18n::t;
use noto_preview::image::size_label;

use super::*;

/// 复制开始后多久还没有结束才显示进度（800 ms）：很快结束的复制不显示提示。
///
/// 取值与常见编辑器在资源管理器中复制、上传文件时显示进度之前的等待一致。
const PROGRESS_DELAY: Duration = Duration::from_millis(800);

/// 进度上的数字每隔多久更新一次（1 秒）：更新更频繁时数字跳动，难以读出。
///
/// 取值与常见编辑器上传文件时进度文字的更新间隔一致。
const PROGRESS_REFRESH: Duration = Duration::from_secs(1);

/// 文件树里正在后台进行的各次复制。
#[derive(Default)]
pub struct Copies {
    /// 尚未结束的各次复制，按开始的先后；以及是否是从远端下载。
    running: Vec<(Arc<Copying>, bool)>,
    /// 下一次显示或更新进度的时刻；没有复制在进行时为 `None`。
    due: Option<Instant>,
}

// 用到它的测试只在 Unix 上编译。
#[cfg(all(test, unix))]
impl Copies {
    /// 把 `copying` 记为正在进行、已到显示进度的时刻的一次复制。
    pub(in crate::app) fn track(&mut self, copying: Arc<Copying>, download: bool) {
        self.running.push((copying, download));
        self.due = Some(Instant::now());
    }
}

/// 复制 `copying` 的进度说明：正在复制的一项的名字和已复制的大小，单个文件时还有总大小；
/// `download` 时说下载。
fn progress_label(copying: &Copying, download: bool) -> String {
    let (name, total) = copying.item();
    let done = size_label(copying.copied());
    match (total, download) {
        (Some(total), false) => t!(
            "workspace-tree-copying-file",
            name = name,
            done = done,
            total = size_label(total)
        ),
        (Some(total), true) => t!(
            "workspace-download-file",
            name = name,
            done = done,
            total = size_label(total)
        ),
        (None, false) => t!("workspace-tree-copying-folder", name = name, done = done),
        (None, true) => t!("workspace-download-folder", name = name, done = done),
    }
}

/// 把一次复制的结果 `result` 分成复制好的各项和失败的原因（由 `failed` 写出）；`copying` 被取消时
/// 不算失败，取消之前复制好的各项仍然列出。
pub(in crate::app) fn copy_outcome(
    result: Result<Vec<PathBuf>, CopyError>,
    copying: &Copying,
    failed: impl FnOnce(&Path, &std::io::Error) -> String,
) -> (Vec<PathBuf>, Option<String>) {
    match result {
        Ok(done) => (done, None),
        Err(CopyError { done, .. }) if copying.is_cancelled() => (done, None),
        Err(CopyError { path, error, done }) => (done, Some(failed(&path, &error))),
    }
}

impl App {
    /// 在后台执行一次复制 `work`，完成后把它的结果经 `done` 包成事件送回界面线程；`remote` 表示
    /// 有一侧在远端主机上，`download` 表示是从远端下载（进度和取消时这样说）。没有事件循环
    /// （测试中）时就地执行，返回结果。
    ///
    /// 内容经网络传输时可能很久，不占用共用的线程池。
    pub(in crate::app) fn spawn_copy<R: Send + 'static>(
        &mut self,
        download: bool,
        work: impl FnOnce(&Copying) -> R + Send + 'static,
        done: impl FnOnce(R, Arc<Copying>) -> UserEvent + Send + 'static,
    ) -> Option<R> {
        let copying = Arc::new(Copying::default());
        let Some(proxy) = self.link.proxy.clone() else {
            return Some(work(&copying));
        };
        (self.panels.tree.copies.running).push((Arc::clone(&copying), download));
        if self.panels.tree.copies.due.is_none() {
            self.panels.tree.copies.due = Some(Instant::now() + PROGRESS_DELAY);
        }
        let task = move || {
            let result = work(&copying);
            let _ = proxy.send_event(done(result, copying));
        };
        noto_editor::background::spawn_blocking(task);
        None
    }

    /// 复制 `copying` 结束：不再显示它的进度，返回它是否是被取消的。
    pub(in crate::app) fn copy_finished(&mut self, copying: &Arc<Copying>) -> bool {
        let copies = &mut self.panels.tree.copies;
        let download = (copies.running.iter()).any(|(other, d)| Arc::ptr_eq(other, copying) && *d);
        copies
            .running
            .retain(|(other, _)| !Arc::ptr_eq(other, copying));
        if copies.running.iter().all(|(other, _)| other.is_cancelled()) {
            copies.due = None;
            self.dismiss_notice(NoticeKey::Copy);
        }
        if copying.is_cancelled() {
            self.flash(match download {
                true => t!("workspace-download-canceled"),
                false => t!("workspace-tree-copy-canceled"),
            });
        }
        copying.is_cancelled()
    }


    /// 取消正在进行的各次复制：各自正在复制的一项停止，已复制完的各项保留。
    pub(in crate::app) fn cancel_copies(&mut self) {
        for (copying, _) in &self.panels.tree.copies.running {
            copying.cancel();
        }
        self.panels.tree.copies.due = None;
    }

    /// 到时刻时显示或更新复制的进度，返回下一次的时刻；没有复制在进行时返回 `None`。
    ///
    /// 显示最早开始的一次。
    pub(in crate::app) fn copy_tick(&mut self, now: Instant) -> Option<Instant> {
        let due = self.panels.tree.copies.due?;
        if now < due {
            return Some(due);
        }
        let running =
            (self.panels.tree.copies.running.iter()).find(|(copying, _)| !copying.is_cancelled());
        if let Some(message) = running.map(|(copying, download)| progress_label(copying, *download))
        {
            self.pin_notice(NoticeKey::Copy, message, NoticeAction::CancelCopy);
        }
        let next = now + PROGRESS_REFRESH;
        self.panels.tree.copies.due = Some(next);
        Some(next)
    }
}

#[cfg(test)]
mod tests {}
