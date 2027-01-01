///|
pub struct Model {
  session : @editor.MarkdownDocumentSession
  selection : @editor.MarkdownEditorSelection
  document_path : String?
  saved_source : String
  base_dir : String?
  status : String
  disk_conflict : Bool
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
pub fn Model::new() -> Model {
  let source = sample_markdown()
  {
    session: @editor.new_session(source),
    selection: @editor.select(0, None),
    document_path: None,
    saved_source: source,
    base_dir: sample_base_dir(),
    status: "示例文档",
    disk_conflict: false,
  }
}

///|
pub fn Model::from_markdown(source : String) -> Model {
  {
    session: @editor.new_session(source),
    selection: @editor.select(0, None),
    document_path: None,
    saved_source: source,
    base_dir: None,
    status: "示例文档",
    disk_conflict: false,
  }
}

///|
pub fn Model::source(self : Model) -> String {
  @editor.source(self.session)
}

///|
pub fn Model::caret(self : Model) -> Int32 {
  @editor.selection_caret(self.selection)
}

///|
pub fn Model::dirty(self : Model) -> Bool {
  @editor.source(self.session) != self.saved_source
}

///|
/// 上一次保存被拦下：磁盘内容与上次读取 / 保存的基线不一致。
pub fn Model::has_conflict(self : Model) -> Bool {
  self.disk_conflict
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
pub fn Model::document_label(self : Model) -> String {
  match self.document_path {
    Some(path) =>
      match path_basename(path) {
        "" => path
        name => name
      }
    None => "未命名"
  }
}

///|
pub fn Model::status_line(self : Model) -> String {
  if self.dirty() {
    self.document_label() + " · " + self.status + " · 未保存"
  } else {
    self.document_label() + " · " + self.status
  }
}
