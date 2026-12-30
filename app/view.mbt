///|
using @views {column, container, row, sidebar, sidebar_item, text}

///|
pub fn view(
  model : Model,
  environment : @moui.ViewEnvironment,
) -> @moui.View[Msg] {
  let viewport = environment.viewport_size()
  let viewport_width = viewport.width
  let viewport_height = viewport.height
  let show_inspector = viewport_width >= 1024.0
  let left_width = if viewport_width < 900.0 { 200.0 } else { 232.0 }
  let right_width = if show_inspector { 264.0 } else { 0.0 }
  let center_width = (viewport_width - left_width - right_width).max(360.0)
  let nav_items = [
    sidebar_item(id="notes", label="笔记", message=SelectPage(Notes)),
    sidebar_item(id="daily", label="日记", message=SelectPage(Daily)),
    sidebar_item(id="search", label="搜索", message=SelectPage(Search)),
    sidebar_item(id="graph", label="图谱", message=SelectPage(Graph)),
    sidebar_item(id="tags", label="标签", message=SelectPage(Tags)),
    sidebar_item(id="settings", label="设置", message=SelectPage(Settings)),
  ]
  let left = container(
    column(
      [
        container(
          column(
            [text("Noto").title(), text("本地 Markdown 知识库").caption()],
            spacing=2.0,
            align=@views.CrossAlign::Start,
          ),
          padding=16.0,
        ),
        sidebar(
          "导航",
          nav_items,
          selected=model.page.id(),
          width=left_width,
          height=260.0,
        ),
        container(
          column(
            [
              text("工作空间").caption(),
              text("尚未打开文件夹").caption(),
            ],
            spacing=6.0,
            align=@views.CrossAlign::Start,
          ),
          padding=16.0,
        ),
      ],
      spacing=0.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Stretch,
    ),
    width=left_width,
    height=viewport_height,
    padding=0.0,
    fill=true,
  )
  let center = container(
    column(
      [
        text(model.page.title()).title(),
        text(model.page.summary(), wrap=true).caption(),
      ],
      spacing=12.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width=center_width,
    height=viewport_height,
    padding=32.0,
    fill=true,
  )
  let panes : Array[@moui.View[Msg]] = if show_inspector {
    let inspector = container(
      column(
        [
          text("大纲").caption(),
          text("尚未打开笔记").caption(),
          text("反向链接").caption(),
          text("尚未打开笔记").caption(),
        ],
        spacing=8.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Start,
      ),
      width=right_width,
      height=viewport_height,
      padding=16.0,
      fill=true,
    )
    [left, center, inspector]
  } else {
    [left, center]
  }
  row(panes, spacing=0.0, align=@views.CrossAlign::Stretch)
}
