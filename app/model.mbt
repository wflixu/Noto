///|
pub(all) enum Page {
  Notes
  Daily
  Search
  Graph
  Tags
  Settings
}

///|
pub fn Page::id(self : Page) -> String {
  match self {
    Notes => "notes"
    Daily => "daily"
    Search => "search"
    Graph => "graph"
    Tags => "tags"
    Settings => "settings"
  }
}

///|
pub fn Page::title(self : Page) -> String {
  match self {
    Notes => "笔记"
    Daily => "日记"
    Search => "搜索"
    Graph => "图谱"
    Tags => "标签"
    Settings => "设置"
  }
}

///|
pub fn Page::summary(self : Page) -> String {
  match self {
    Notes =>
      "打开一个文件夹作为工作空间后，这里会显示笔记和文件树。"
    Daily => "每日笔记与日历会在这里显示。"
    Search => "全文搜索结果会在这里显示。"
    Graph => "笔记之间的关系图谱会在这里显示。"
    Tags => "标签列表会在这里显示。"
    Settings => "应用设置会在这里显示。"
  }
}

///|
pub struct Model {
  page : Page
}

///|
pub fn Model::new() -> Model {
  { page: Notes, }
}

///|
pub fn Model::current_page(self : Model) -> Page {
  self.page
}
