///|
pub(all) enum InspectorTab {
  DocumentTab
  GraphTab
}

///|
pub(all) struct VaultFolder {
  path : String
  entries : Array[@services.DirectoryEntry]
  expanded : Bool
}

///|
#derive(Eq, Debug)
pub(all) struct TreeMenuTarget {
  path : String
  name : String
  is_directory : Bool
  anchor : @core.Point
}

///|
#derive(Eq, Debug)
pub(all) struct PendingDelete {
  path : String
  name : String
  is_directory : Bool
}

///|
/// One open document tab. Everything that belongs to a document lives here;
/// switching tabs only switches the active index, so edits, carets and undo
/// history in the other tabs stay intact.
pub(all) struct DocumentTab {
  id : Int32
  session : @editor.MarkdownDocumentSession
  selection : @editor.MarkdownEditorSelection
  document_path : String?
  saved_source : String
  base_dir : String?
  status : String
  disk_conflict : Bool
  source_mode : Bool
  history : @editor.MarkdownEditHistory
}

///|
pub struct Model {
  tabs : Array[DocumentTab]
  active_tab : Int32
  next_tab_id : Int32
  sidebar_visible : Bool
  inspector_visible : Bool
  inspector_tab : InspectorTab
  vault_root : String?
  vault_entries : Array[@services.DirectoryEntry]
  vault_folders : Array[VaultFolder]
  selected_folder : String?
  tree_menu : TreeMenuTarget?
  pending_delete : PendingDelete?
}

///|
fn sample_markdown() -> String {
  "# Noto 编辑器 MVP\n" +
  "\n" +
  "这是 Noto 2.0 的最小 Markdown 所见即所得编辑器。\n" +
  "\n" +
  "## 常用格式\n" +
  "\n" +
  "**粗体**、*斜体*、`行内代码`、~~删除线~~、==高亮==，以及 [链接](https://moonbitlang.com)。\n" +
  "\n" +
  "> 引用块：把光标移进文字时，对应的 Markdown 标记才会显示。\n" +
  "\n" +
  "维基链接：[[示例笔记]]（`⌘` + 点击可打开同目录下的笔记）。\n" +
  "\n" +
  "- 无序列表项\n" +
  "- 另一项\n" +
  "\n" +
  "1. 有序列表第一项\n" +
  "2. 有序列表第二项\n" +
  "\n" +
  "## 图片\n" +
  "\n" +
  "![Noto 工作流示意](assets/demo-banner.png)\n" +
  "\n" +
  "## 表格\n" +
  "\n" +
  "| 功能 | 状态 |\n" +
  "| --- | --- |\n" +
  "| 标题、代码块 | 已支持 |\n" +
  "| 待办清单 | 已支持 |\n" +
  "| 图片 | 本地图片 |\n" +
  "\n" +
  "## 快捷键\n" +
  "\n" +
  "- `⌘⌥1` / `⌘⌥2` / `⌘⌥3`：一级、二级、三级标题\n" +
  "- `⌘⌥4` / `⌘⌥5` / `⌘⌥6`：待办清单、无序列表、有序列表\n" +
  "- `⌘⌥7` / `⌘⌥8` / `⌘⌥9`：引用、代码块、表格\n" +
  "- `⌘↵`：勾选或取消当前待办\n" +
  "- `⌘B`、`⌘I`、`⌘E`、`⌘⇧X`：粗体、斜体、行内代码、删除线\n" +
  "- `⌘L`、`⌘⇧I`：链接、图片\n" +
  "- `⌘` + 点击 `[[笔记]]`：打开同目录下的对应笔记\n" +
  "- 顶部「源码 / 所见即所得」按钮：切换编辑模式\n" +
  "- `⌘Z`、`⇧⌘Z`：撤销、重做\n" +
  "\n" +
  "## 代码块\n" +
  "\n" +
  "```moonbit\n" +
  "fn greet(name : String) -> String {\n" +
  "  \"hello \" + name\n" +
  "}\n" +
  "```\n" +
  "\n" +
  "## 待办清单\n" +
  "\n" +
  "- [x] 显示标题\n" +
  "- [ ] 显示代码块\n" +
  "- [ ] 显示 checklist\n"
}

///|
/// Locate the directory that holds the built-in sample's relative image.
/// Running from the repository (moon run) uses the current directory; a
/// packaged Noto.app carries the same file under Contents/Resources.
fn sample_base_dir() -> String? {
  let has_sample_image = dir => @fs.path_exists(dir + "/assets/demo-banner.png")
  match @env.current_dir() {
    Some(dir) => if has_sample_image(dir) { return Some(dir) }
    None => ()
  }
  match @env.args() {
    [executable, ..] =>
      match parent_directory(executable) {
        Some(macos_dir) =>
          match parent_directory(macos_dir) {
            Some(contents_dir) => {
              let resources = contents_dir + "/Resources"
              if has_sample_image(resources) {
                return Some(resources)
              }
              None
            }
            None => None
          }
        None => None
      }
    _ => None
  }
}

///|
fn tab_from_source(
  id : Int32,
  source : String,
  base_dir : String?,
  status : String,
) -> DocumentTab {
  {
    id,
    session: @editor.new_session(source),
    selection: @editor.select(0, None),
    document_path: None,
    saved_source: source,
    base_dir,
    status,
    disk_conflict: false,
    source_mode: false,
    history: @editor.new_history(),
  }
}

///|
/// A fresh empty tab draft; `append_tab` assigns its stable id.
fn blank_tab_draft() -> DocumentTab {
  tab_from_source(0, "", None, "新建文档")
}

///|
pub fn Model::new() -> Model {
  let source = sample_markdown()
  {
    tabs: [tab_from_source(0, source, sample_base_dir(), "示例文档")],
    active_tab: 0,
    next_tab_id: 1,
    sidebar_visible: true,
    inspector_visible: true,
    inspector_tab: DocumentTab,
    vault_root: None,
    vault_entries: [],
    vault_folders: [],
    selected_folder: None,
    tree_menu: None,
    pending_delete: None,
  }
}

///|
pub fn Model::from_markdown(source : String) -> Model {
  {
    tabs: [tab_from_source(0, source, None, "示例文档")],
    active_tab: 0,
    next_tab_id: 1,
    sidebar_visible: true,
    inspector_visible: true,
    inspector_tab: DocumentTab,
    vault_root: None,
    vault_entries: [],
    vault_folders: [],
    selected_folder: None,
    tree_menu: None,
    pending_delete: None,
  }
}

///|
pub fn Model::active_tab(self : Model) -> DocumentTab {
  self.tabs[self.active_tab]
}

///|
pub fn Model::tab_count(self : Model) -> Int32 {
  self.tabs.length()
}

///|
pub fn Model::active_tab_index(self : Model) -> Int32 {
  self.active_tab
}

///|
pub fn Model::tab_at(self : Model, index : Int32) -> DocumentTab? {
  if index >= 0 && index < self.tabs.length() {
    Some(self.tabs[index])
  } else {
    None
  }
}

///|
fn with_active_tab(model : Model, tab : DocumentTab) -> Model {
  let tabs = model.tabs.copy()
  tabs[model.active_tab] = tab
  { ..model, tabs, }
}

///|
fn tab_index_of_id(model : Model, id : Int32) -> Int32? {
  let mut index = 0
  while index < model.tabs.length() {
    if model.tabs[index].id == id {
      return Some(index)
    }
    index = index + 1
  }
  None
}

///|
fn tab_index_of_path(model : Model, path : String) -> Int32? {
  let mut index = 0
  while index < model.tabs.length() {
    match model.tabs[index].document_path {
      Some(open_path) => if open_path == path { return Some(index) }
      None => ()
    }
    index = index + 1
  }
  None
}

///|
/// Replace the tab with the same stable id; unknown ids (for example an
/// async callback whose tab was closed) are ignored.
fn with_tab(model : Model, tab : DocumentTab) -> Model {
  match tab_index_of_id(model, tab.id) {
    Some(index) => {
      let tabs = model.tabs.copy()
      tabs[index] = tab
      { ..model, tabs, }
    }
    None => model
  }
}

///|
/// Append a new tab and make it active. Never reuses or closes an old tab.
fn append_tab(model : Model, draft : DocumentTab) -> Model {
  let tabs = model.tabs.copy()
  let id = model.next_tab_id
  tabs.push({ ..draft, id, })
  { ..model, tabs, active_tab: tabs.length() - 1, next_tab_id: id + 1, }
}

///|
fn append_blank_tab(model : Model) -> Model {
  append_tab(model, blank_tab_draft())
}

///|
/// Open a loaded document in a new tab. Vault membership is handled by the
/// caller because it also owns the sidebar tree state.
fn append_loaded_tab(
  model : Model,
  path : String,
  text : String,
  status : String,
) -> Model {
  append_tab(model, {
    id: 0,
    session: @editor.new_session(text),
    selection: @editor.select(0, None),
    document_path: Some(path),
    saved_source: text,
    base_dir: parent_directory(path),
    status,
    disk_conflict: false,
    source_mode: false,
    history: @editor.new_history(),
  })
}

///|
pub fn Model::vault_root(self : Model) -> String? {
  self.vault_root
}

///|
pub fn Model::vault_entries(self : Model) -> Array[@services.DirectoryEntry] {
  self.vault_entries
}

///|
pub fn Model::vault_folders(self : Model) -> Array[VaultFolder] {
  self.vault_folders
}

///|
pub fn Model::vault_folder(self : Model, path : String) -> VaultFolder? {
  for folder in self.vault_folders {
    if folder.path == path {
      return Some(folder)
    }
  }
  None
}

///|
pub fn Model::selected_folder(self : Model) -> String? {
  self.selected_folder
}

///|
pub fn Model::tree_menu(self : Model) -> TreeMenuTarget? {
  self.tree_menu
}

///|
pub fn Model::pending_delete(self : Model) -> PendingDelete? {
  self.pending_delete
}

///|
pub fn Model::sidebar_visible(self : Model) -> Bool {
  self.sidebar_visible
}

///|
pub fn Model::inspector_visible(self : Model) -> Bool {
  self.inspector_visible
}

///|
pub fn Model::inspector_tab(self : Model) -> InspectorTab {
  self.inspector_tab
}

///|
pub fn Model::showing_graph(self : Model) -> Bool {
  match self.inspector_tab {
    GraphTab => true
    DocumentTab => false
  }
}

///|
pub fn Model::source(self : Model) -> String {
  @editor.source(self.active_tab().session)
}

///|
pub fn Model::caret(self : Model) -> Int32 {
  @editor.selection_caret(self.active_tab().selection)
}

///|
fn tab_dirty(tab : DocumentTab) -> Bool {
  @editor.source(tab.session) != tab.saved_source
}

///|
pub fn Model::dirty(self : Model) -> Bool {
  tab_dirty(self.active_tab())
}

///|
/// 上一次保存被拦下：磁盘内容与上次读取 / 保存的基线不一致。
pub fn Model::has_conflict(self : Model) -> Bool {
  self.active_tab().disk_conflict
}

///|
/// 编辑器当前是否处于源码模式（否则是所见即所得）。
pub fn Model::in_source_mode(self : Model) -> Bool {
  self.active_tab().source_mode
}

///|
fn path_basename(path : String) -> String {
  let chars = path.to_array()
  let mut last = -1
  for index in 0..<chars.length() {
    if chars[index] == '/' {
      last = index
    }
  }
  if last < 0 {
    path
  } else {
    String::from_array(chars[last + 1:])
  }
}

///|
fn tab_label(tab : DocumentTab) -> String {
  match tab.document_path {
    Some(path) =>
      match path_basename(path) {
        "" => path
        name => name
      }
    None => "未命名"
  }
}

///|
fn source_title(source : String, fallback : String) -> String {
  for line in source.split("\n") {
    let text = line.trim().to_owned()
    if text.has_prefix("# ") {
      let chars = text.to_array()
      let title = String::from_array(chars[2:]).trim().to_owned()
      if title != "" {
        return title
      }
    }
  }
  fallback
}

///|
fn tab_title(tab : DocumentTab) -> String {
  source_title(@editor.source(tab.session), tab_label(tab))
}

///|
/// A human title for the tab: its first H1, otherwise its file name.
pub fn DocumentTab::title(self : DocumentTab) -> String {
  tab_title(self)
}

///|
/// Whether the tab has unsaved edits.
pub fn DocumentTab::dirty(self : DocumentTab) -> Bool {
  tab_dirty(self)
}

///|
pub fn Model::document_path(self : Model) -> String? {
  self.active_tab().document_path
}

///|
pub fn Model::document_label(self : Model) -> String {
  tab_label(self.active_tab())
}

///|
pub fn Model::status_line(self : Model) -> String {
  let tab = self.active_tab()
  let label = tab_label(tab)
  if tab_dirty(tab) {
    label + " · " + tab.status + " · 未保存"
  } else {
    label + " · " + tab.status
  }
}
