///|
pub fn view(
  model : Model,
  environment : @moui.ViewEnvironment,
) -> @moui.View[Msg] {
  let viewport = environment.viewport_size()
  let width = viewport.width.max(520.0)
  let height = viewport.height.max(360.0)
  let conflict = model.has_conflict()
  let header_height = if conflict { 212.0 } else { 172.0 }
  let editor_height = (height - header_height).max(200.0)
  let paper = @core.Color::from_argb(0xFFFBF9F4)
  let ink = @core.Color::from_argb(0xFF2C2A26)
  let muted = @core.Color::from_argb(0xFF8A8175)
  let accent = @core.Color::from_argb(0xFFB87333)
  let font = @core.FontSpec::new(size=16.0)

  let inline_toolbar = @views.row(
    [
      @views.button(
        "标题 1  ⌘⌥1",
        on_click=ApplyCommand(@editor.heading(1)),
      ),
      @views.button(
        "标题 2  ⌘⌥2",
        on_click=ApplyCommand(@editor.heading(2)),
      ),
      @views.button(
        "标题 3  ⌘⌥3",
        on_click=ApplyCommand(@editor.heading(3)),
      ),
      @views.button("粗体  ⌘B", on_click=ApplyCommand(@editor.bold())),
      @views.button("斜体  ⌘I", on_click=ApplyCommand(@editor.italic())),
      @views.button(
        "行内代码  ⌘E",
        on_click=ApplyCommand(@editor.inline_code()),
      ),
      @views.button(
        "删除线  ⌘⇧X",
        on_click=ApplyCommand(@editor.strikethrough()),
      ),
    ],
    spacing=6.0,
    align=@views.CrossAlign::Center,
  )
  let block_toolbar = @views.row(
    [
      @views.button(
        "待办清单  ⌘⌥4",
        on_click=ApplyCommand(@editor.task_list()),
      ),
      @views.button(
        "无序列表  ⌘⌥5",
        on_click=ApplyCommand(@editor.bullet_list()),
      ),
      @views.button(
        "有序列表  ⌘⌥6",
        on_click=ApplyCommand(@editor.ordered_list()),
      ),
      @views.button("引用  ⌘⌥7", on_click=ApplyCommand(@editor.quote())),
      @views.button(
        "代码块  ⌘⌥8",
        on_click=ApplyCommand(@editor.code_block()),
      ),
      @views.button("表格  ⌘⌥9", on_click=ApplyCommand(@editor.table())),
      @views.button("链接  ⌘L", on_click=ApplyCommand(@editor.link())),
      @views.button("图片  ⌘⇧I", on_click=ApplyCommand(@editor.image())),
      @views.button("勾选任务  ⌘↵", on_click=ToggleCurrentTask),
    ],
    spacing=6.0,
    align=@views.CrossAlign::Center,
  )

  let header_children = [
    @views.row(
      [
        @views.text("Noto · Markdown 编辑器 MVP").title(),
        @views.text(model.status_line()).caption(),
        @views.button("新建  ⌘N", on_click=NewFile),
        @views.button(
          if model.in_source_mode() {
            "所见即所得"
          } else {
            "源码"
          },
          on_click=ToggleSourceMode,
        ),
        @views.button("打开  ⌘O", on_click=OpenFile),
        @views.button("保存  ⌘S", on_click=SaveFile),
        @views.button("另存为  ⇧⌘S", on_click=SaveAsFile),
      ],
      spacing=10.0,
      align=@views.CrossAlign::Center,
    ),
    @views.column(
      [inline_toolbar, block_toolbar],
      spacing=6.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
  ]
  if conflict {
    header_children.push(
      @views.row(
        [
          @views.text("磁盘上的文件已被外部修改").caption(),
          @views.button(
            "重新载入磁盘版本（丢弃本地修改）",
            on_click=ReloadFile,
          ),
          @views.button("覆盖保存", on_click=OverwriteFile),
        ],
        spacing=10.0,
        align=@views.CrossAlign::Center,
      ),
    )
  }

  let header = @views.container(
    @views.column(
      header_children,
      spacing=10.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width~,
    height=header_height,
    background=paper,
    padding=16.0,
    fill=true,
  )

  let editor = @editor.editor_view(
    session=model.session,
    selection=model.selection,
    on_transaction=transaction => Edit(transaction),
    on_selection_change=(caret, selection) => Select(caret, selection),
    placeholder="开始写 Markdown…",
    size=@core.Size::new(width~, height=editor_height),
    font~,
    foreground=ink,
    placeholder_color=muted,
    background=@core.Brush::solid(paper),
    cursor_color=accent,
    on_prefix_click=offset => ToggleTaskAt(offset),
    on_command_click=offset => CommandClick(offset),
    source_mode=model.in_source_mode(),
    base_dir=model.base_dir,
  )

  @views.column(
    [
      header,
      @views.container(
        editor,
        width~,
        height=editor_height,
        background=paper,
        padding=14.0,
        fill=true,
      ),
    ],
    spacing=0.0,
    justify=@views.MainAlign::Start,
    align=@views.CrossAlign::Stretch,
  )
}
