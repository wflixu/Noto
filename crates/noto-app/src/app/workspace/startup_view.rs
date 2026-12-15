//! 启动或新建窗口且无可恢复内容时打开的页面：开始页或未命名文件。

use noto_config::StartupView;

use super::*;

impl App {
    /// 返回实际生效的启动页面（`editor.startupView`）。
    pub(in crate::app) fn startup_view(&self) -> StartupView {
        self.config.startup_view.unwrap_or_default()
    }

    /// 启动或新建窗口时没有目录和标签的，按 [`App::startup_view`] 代替开始页。
    ///
    /// 新建的未命名文件由之后打开的第一个文件或目录替换（见 [`App::startup_file_index`]）。
    pub(crate) fn show_startup_view(&mut self) {
        let empty = self.editor.root().is_none() && self.editor.tab_count() == 0;
        if !empty {
            return;
        }
        match self.startup_view() {
            StartupView::StartPage => {}
            StartupView::NewFile => {
                self.new_file();
                self.startup_file = self.editor.active().map(|doc| doc.id);
            }
        }
    }

    /// 返回启动时新建的文件的序号；它不是唯一的标签、已关闭或已修改时为 `None`。
    pub(crate) fn startup_file_index(&self) -> Option<usize> {
        let index = self.editor.index_of(self.startup_file?)?;
        let doc = &self.editor.documents[index];
        (self.editor.tab_count() == 1 && !doc.history.has_changes()).then_some(index)
    }

    /// 窗口是否什么都没开：没有目录，标签至多是启动时新建、尚未修改的那个文件。
    pub(crate) fn is_blank(&self) -> bool {
        let unused = self.editor.documents.is_empty() || self.startup_file_index().is_some();
        self.editor.root().is_none() && unused
    }
}
