//! 标签所代表的文件，以及它能否在系统文件管理器中显示。

use super::*;

impl App {
    /// 文件命令所指的路径：文档对应的文件。历史和已删除的文件也可以有路径。
    pub(in crate::app) fn document_file_target(&self, id: DocumentId) -> Option<&Path> {
        self.editor.document(id)?.path.as_deref()
    }

    /// 标签在文件管理器中的目标：文档对应的本机文件。
    pub(in crate::app) fn document_reveal_path(&self, id: DocumentId) -> Option<&Path> {
        let path = self.editor.document(id)?.path.as_deref()?;
        self.can_reveal_file(path).then_some(path)
    }

    /// 文件或链接在本机文件管理器中可选中。
    pub(in crate::app) fn can_reveal_file(&self, path: &Path) -> bool {
        self.local_entry_type(path)
            .is_some_and(|kind| kind.is_file() || kind.is_symlink())
    }

    /// 文件管理器能定位的条目类型。读取链接本身。
    pub(in crate::app) fn local_entry_type(&self, path: &Path) -> Option<noto_backend::fs::Kind> {
        noto_backend::fs::symlink_metadata(path)
            .ok()
            .map(|metadata| metadata.kind)
    }

    /// 在系统文件管理器中显示 `path`；失败时提示原因。
    pub(in crate::app) fn reveal_in_file_manager(&mut self, path: &Path) {
        if let Err(e) = system::reveal_in_file_manager(path) {
            self.notify(
                NoticeKind::Error,
                t!(
                    "workspace-reveal-failed",
                    action = system::reveal_label(),
                    error = e.to_string()
                ),
            );
        }
    }
}
