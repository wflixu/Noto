//! 右键点中的是什么：各区域按指针位置返回菜单的目标，需要时先选中点到的项。

use super::*;

impl App {
    /// 返回右键点击的最近列表条目。
    pub(super) fn recent_context_target(&self, x: f32, y: f32) -> Option<MenuTarget> {
        let entry = if self.overlays.picker.open {
            if !self.overlays.picker.folders {
                return None;
            }
            let parts = crate::app::workspace::picker::picker_parts(self, self.layout.picker);
            if !parts.list.contains(x, y) {
                return None;
            }
            let row = parts.row_at(y, crate::layout::drawn_scroll(self.overlays.picker.scroll))?;
            self.recent_entry(*self.overlays.picker.hits.get(row)?)?
        } else {
            if self.blocks_context_menu(x, y) {
                return None;
            }
            match hit(&self.hits.start, x, y)? {
                StartAction::Recent(i) | StartAction::Forget(i) => {
                    Recent::Folder(self.state.recent.get(i)?)
                }
                StartAction::RecentFile(i) | StartAction::ForgetFile(i) => {
                    Recent::File(self.state.recent_files.get(i)?)
                }
                _ => return None,
            }
        };
        Some(match entry {
            Recent::Folder(path) => MenuTarget::Recent(path.to_path_buf(), true),
            Recent::File(path) => MenuTarget::Recent(path.to_path_buf(), false),
        })
    }

    /// 右键点在搜索面板的一个结果行上（含写全名时伸出侧栏的一段）：选中这一行，焦点给结果
    /// 列表，返回它（文件路径，第几处匹配）。
    pub(super) fn search_context_target(
        &mut self,
        x: f32,
        y: f32,
    ) -> Option<(PathBuf, Option<usize>)> {
        if !self.panel_shown() {
            return None;
        }
        let in_list = self.panel_parts().results.contains(x, y) && self.panel_rect().contains(x, y);
        if !in_list && !self.in_result_overflow(x, y) {
            return None;
        }
        let index = self.result_row_at(y)?;
        self.panels.global.select_row(index);
        self.focus = Focus::Results;
        self.panels.global.selected.clone()
    }

    /// 返回右键点击处所在的编辑区文档；该位置不应弹出编辑区菜单时返回 `None`。
    ///
    /// 点在选区外时光标先移到点击处；点在选区内时保留选区，菜单作用于该选区。不显示文本的
    /// 文档没有菜单。
    pub(super) fn editor_context_target(&mut self, x: f32, y: f32) -> Option<DocumentId> {
        let l = self.layout;
        if !l.editor.contains(x, y) {
            return None;
        }

        if self.hex_active() {
            if let Some(at) = self.hex_byte_at(x, y) {
                let inside = (self.editor.active().and_then(|d| d.hex.as_deref()))
                    .is_some_and(|v| v.selection().contains(&at));
                if !inside {
                    self.hex_press(x, y);
                    self.pointer.drag = Drag::None;
                }
            }
            return self.editor.active().map(|d| d.id);
        }
        let pos = self.pos_at(x.max(l.text.x), y)?;
        let doc = self.editor.active_mut()?;
        if !doc.shows_text() {
            return None;
        }
        if !(doc.selection.from()..=doc.selection.to()).contains(&pos) {
            doc.selection = Selection::point(pos);
            doc.goal_cell = None;
        }
        let id = doc.id;

        self.focus = Focus::Editor;
        self.ime.preedit.clear();
        Some(id)
    }

    /// 右键点在辅助栏的标签上：返回该标签。
    pub(super) fn aux_tab_context_target(&self, x: f32, y: f32) -> Option<crate::app::AuxTab> {
        use crate::app::dock::PanelHit;
        match crate::layout::hit(&self.hits.dock, x, y)? {
            PanelHit::AuxTab(tab) | PanelHit::AuxClose(tab) => Some(tab),
            _ => None,
        }
    }

    /// 右键点在文件树下方大纲的标题行上。
    pub(super) fn outline_header_context_target(&self, x: f32, y: f32) -> bool {
        !self.outline_docked()
            && crate::layout::hit(&self.hits.outline, x, y)
                == Some(crate::app::OutlineTarget::Header)
    }


}
