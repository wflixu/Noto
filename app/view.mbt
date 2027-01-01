///|
fn editor_tab(
  tab : DocumentTab,
  index : Int32,
  active : Bool,
  width : Double,
  closable : Bool,
) -> @moui.View[Msg] {
  let icon_color = if active { shell_accent } else { shell_muted }
  let title_color = if active { shell_ink } else { shell_muted }
  let close_space = if closable { 22.0 } else { 0.0 }
  let dirty_space = if tab.dirty() { 11.0 } else { 0.0 }
  // Leave a small safety margin so a dirty dot never pushes the close button
  // past the tab's fixed width (MoUI rows do not shrink their children).
  let title_width = (width - 8.0 - 13.0 - 5.0 - close_space - dirty_space - 3.0).max(
    18.0,
  )
  // MoUI 0.11.5 treats a text width as a minimum. A width-filling container
  // re-measures its child into the tight slot, which makes the ellipsis frame
  // (and its hit area) respect the tab width instead of growing into the next
  // tab and covering the close button.
  let title_view = @views.container(
    @views.text(
      tab.title(),
      align=@core.TextAlign::TextStart,
      wrap=false,
      ellipsis=true,
    ).foreground(title_color),
    width=title_width,
    height=22.0,
    background=shell_transparent,
    padding=0.0,
    fill=true,
  )
  let main_children : Array[@moui.View[Msg]] = [
    shell_icon("file-text", 13.0, icon_color),
    title_view,
  ]
  if tab.dirty() {
    main_children.push(
      @views.container(
        @views.spacer(min_length=0.0, weight=0.0),
        width=6.0,
        height=6.0,
        background=shell_accent,
        corner_radius=3.0,
        padding=0.0,
        fill=false,
      ),
    )
  }
  let main = @views.container(
    @views.row(
      main_children,
      spacing=5.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    height=26.0,
    background=shell_transparent,
    corner_radius=0.0,
    padding=0.0,
    fill=false,
  ).on_tap(SelectTab(index))
  let children : Array[@moui.View[Msg]] = [main]
  if closable {
    children.push(
      @views.container(
        shell_icon("x", 11.0, if active { shell_ink2 } else { shell_muted }),
        width=20.0,
        height=24.0,
        background=shell_transparent,
        corner_radius=4.0,
        padding=0.0,
        fill=false,
      ).on_tap(CloseTab(index)),
    )
  }
  @views.container(
    @views.row(
      children,
      spacing=2.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height=32.0,
    background=if active { shell_canvas } else { shell_transparent },
    corner_radius=6.0,
    padding=4.0,
    fill=true,
  )
}

///|
fn editor_tabbar(
  model : Model,
  width : Double,
  height : Double,
) -> @moui.View[Msg] {
  let count = model.tab_count()
  let show_status = width > 620.0 && count <= 2
  let status_width = 170.0
  let fixed = 8.0 +
    30.0 +
    8.0 +
    78.0 +
    8.0 +
    (if show_status { status_width + 8.0 } else { 0.0 })
  let tab_space = (width - fixed).max(80.0)
  let tab_width = (tab_space / count.to_double() - 2.0).min(190.0).max(76.0)
  let tab_views : Array[@moui.View[Msg]] = []
  let mut index = 0
  while index < model.tabs.length() {
    tab_views.push(
      editor_tab(
        model.tabs[index],
        index,
        index == model.active_tab,
        tab_width,
        count > 1,
      ),
    )
    index = index + 1
  }
  let bar_children : Array[@moui.View[Msg]] = []
  bar_children.append(tab_views)
  bar_children.push(shell_icon_button("plus", NewFile))
  bar_children.push(@views.spacer(weight=1.0))
  if show_status {
    bar_children.push(
      @views.container(
        @views.text(
          model.status_line(),
          align=@core.TextAlign::TextStart,
          wrap=false,
          ellipsis=true,
        ).caption(),
        width=status_width,
        height=22.0,
        background=shell_transparent,
        padding=0.0,
        fill=true,
      ),
    )
  }
  bar_children.push(
    @views.container(
      @views.row(
        [
          shell_mode_button(
            "eye",
            SetSourceMode(false),
            !model.in_source_mode(),
          ),
          shell_mode_button("code", SetSourceMode(true), model.in_source_mode()),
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
  @views.container(
    @views.row(
      bar_children,
      spacing=3.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height~,
    background=shell_tabbar_bg,
    padding=4.0,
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
  let tab = model.active_tab()
  let editor = @editor.editor_view(
    session=tab.session,
    selection=tab.selection,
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
    base_dir=tab.base_dir,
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
  let root = @views.column(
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
  let base = match model.tree_menu() {
    Some(target) =>
      @views.context_menu_region(
        child=root,
        menu=shell_tree_context_menu(model),
        visible=true,
        anchor=Some(target.anchor),
        dismiss=Some(CloseTreeMenu),
      )
    None =>
      @views.context_menu_region(
        child=root,
        menu=shell_tree_context_menu(model),
        visible=false,
        anchor=Some(@core.Point::new(x=0.0, y=0.0)),
        dismiss=Some(CloseTreeMenu),
      )
  }
  let dialogs : Array[@views.PresentationSpec[Msg]] = []
  match model.pending_delete() {
    Some(target) =>
      dialogs.push(
        @views.PresentationSpec::new(
          id="delete-tree-item",
          kind=@views.PresentationKind::Dialog,
          content=shell_delete_alert(target),
          modality=@views.PresentationModality::Modal,
        ),
      )
    None => ()
  }
  @views.overlay_host(base, dialogs)
}
