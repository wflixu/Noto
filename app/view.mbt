///|
fn editor_tabbar(
  model : Model,
  width : Double,
  height : Double,
) -> @moui.View[Msg] {
  let tab_children : Array[@moui.View[Msg]] = [
    @views.icon(@views.IconName::FileMarkdown, size=14.0, color=shell_accent),
    @views.text(shell_document_title(model)).foreground(shell_ink),
  ]
  if model.dirty() {
    tab_children.push(@views.text("●").caption())
  }
  let bar_children : Array[@moui.View[Msg]] = [
    @views.container(
      @views.row(
        tab_children,
        spacing=6.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Center,
      ),
      height=28.0,
      background=shell_paper,
      corner_radius=6.0,
      padding=6.0,
      fill=false,
    ),
    shell_icon_button(@views.IconName::Plus, NewFile),
    @views.spacer(weight=1.0),
  ]
  if width > 560.0 {
    bar_children.push(@views.text(model.status_line()).caption())
  }
  bar_children.push(
    @views.container(
      @views.row(
        [
          shell_mode_button(
            @views.IconName::Eye,
            SetSourceMode(false),
            !model.in_source_mode(),
          ),
          shell_mode_button(
            @views.IconName::FileCode,
            SetSourceMode(true),
            model.in_source_mode(),
          ),
        ],
        spacing=2.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Center,
      ),
      height=30.0,
      background=shell_segment_bg,
      corner_radius=6.0,
      padding=2.0,
      fill=false,
    ),
  )
  let row_children : Array[@moui.View[Msg]] = [
    @views.spacer(min_length=8.0, weight=0.0),
  ]
  row_children.append(bar_children)
  row_children.push(@views.spacer(min_length=8.0, weight=0.0))
  @views.container(
    @views.row(
      row_children,
      spacing=5.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height~,
    background=shell_canvas,
    padding=0.0,
    fill=true,
  )
}

///|
fn editor_conflict_bar(width : Double) -> @moui.View[Msg] {
  @views.container(
    @views.row(
      [
        @views.text("磁盘上的文件已被外部修改").caption(),
        @views.spacer(weight=1.0),
        @views.button(
          "重新载入磁盘版本（丢弃本地修改）",
          on_click=ReloadFile,
          variant=@views.ButtonVariant::Outline,
          size=@views.ButtonSize::Small,
          height=26.0,
        ),
        @views.button(
          "覆盖保存",
          on_click=OverwriteFile,
          variant=@views.ButtonVariant::Primary,
          size=@views.ButtonSize::Small,
          height=26.0,
        ),
      ],
      spacing=8.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height=38.0,
    background=shell_conflict_bg,
    padding=6.0,
    fill=true,
  )
}

///|
fn editor_panel(
  model : Model,
  width : Double,
  height : Double,
) -> @moui.View[Msg] {
  let tabbar_height = 40.0
  let conflict_height = if model.has_conflict() { 38.0 } else { 0.0 }
  let editor_height = (height - tabbar_height - 1.0 - conflict_height).max(
    120.0,
  )
  let page_width = if width - 48.0 < 760.0 {
    (width - 48.0).max(200.0)
  } else {
    760.0
  }
  let font = @core.FontSpec::new(size=15.0)
  let editor = @editor.editor_view(
    session=model.session,
    selection=model.selection,
    on_transaction=transaction => Edit(transaction),
    on_selection_change=(caret, selection) => Select(caret, selection),
    placeholder="开始写 Markdown…",
    size=@core.Size::new(
      width=(page_width - 56.0).max(160.0),
      height=(editor_height - 56.0).max(80.0),
    ),
    font~,
    foreground=shell_ink,
    placeholder_color=shell_muted,
    background=@core.Brush::solid(shell_paper),
    cursor_color=shell_accent,
    on_prefix_click=offset => ToggleTaskAt(offset),
    on_command_click=offset => CommandClick(offset),
    source_mode=model.in_source_mode(),
    base_dir=model.base_dir,
  )
  let children : Array[@moui.View[Msg]] = [
    editor_tabbar(model, width, tabbar_height),
    @views.divider(axis=@core.Axis::Horizontal, color=shell_line, thickness=1.0),
  ]
  if model.has_conflict() {
    children.push(editor_conflict_bar(width))
  }
  children.push(
    shell_row_fill(
      @views.row(
        [
          @views.spacer(weight=1.0),
          @views.container(
            editor,
            width=page_width,
            height=editor_height,
            background=shell_paper,
            padding=28.0,
            fill=true,
          ),
          @views.spacer(weight=1.0),
        ],
        spacing=0.0,
        justify=@views.MainAlign::Center,
        align=@views.CrossAlign::Stretch,
      ),
      width,
      shell_paper,
    ),
  )
  @views.container(
    @views.column(
      children,
      spacing=0.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width~,
    height~,
    padding=0.0,
    fill=true,
  )
}

///|
pub fn view(
  model : Model,
  environment : @moui.ViewEnvironment,
) -> @moui.View[Msg] {
  let viewport = environment.viewport_size()
  let width = viewport.width.max(520.0)
  let height = viewport.height.max(360.0)
  let topbar_height = 44.0
  let body_height = (height - topbar_height - 1.0).max(200.0)
  let show_sidebar = model.sidebar_visible() && width > 860.0
  let show_inspector = model.inspector_visible() && width > 1120.0
  let sidebar_width = 264.0
  let inspector_width = 318.0
  let mut center_width = width
  if show_sidebar {
    center_width = center_width - sidebar_width - 1.0
  }
  if show_inspector {
    center_width = center_width - inspector_width - 1.0
  }
  let center_width = center_width.max(320.0)
  let body_children : Array[@moui.View[Msg]] = []
  if show_sidebar {
    body_children.push(shell_sidebar(model, sidebar_width, body_height))
    body_children.push(
      @views.divider(axis=@core.Axis::Vertical, color=shell_line, thickness=1.0),
    )
  }
  body_children.push(editor_panel(model, center_width, body_height))
  if show_inspector {
    body_children.push(
      @views.divider(axis=@core.Axis::Vertical, color=shell_line, thickness=1.0),
    )
    body_children.push(shell_inspector(model, inspector_width, body_height))
  }
  @views.column(
    [
      shell_topbar(model, width),
      @views.divider(
        axis=@core.Axis::Horizontal,
        color=shell_line,
        thickness=1.0,
      ),
      @views.row(
        body_children,
        spacing=0.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Stretch,
      ),
    ],
    spacing=0.0,
    justify=@views.MainAlign::Start,
    align=@views.CrossAlign::Start,
  )
}
