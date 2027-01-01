///|
/// Warm paper / ink / amber palette used by the application shell.
let shell_paper : @core.Color = @core.Color::from_argb(0xFFFFFDF8)

///|
let shell_canvas : @core.Color = @core.Color::from_argb(0xFFFBF9F4)

///|
/// Tab strip chrome (slightly darker than the paper editor so the active tab
/// reads as a raised sheet, matching the HTML prototype's --chrome).
let shell_tabbar_bg : @core.Color = @core.Color::from_argb(0xFFF0EBE1)

///|
let shell_transparent : @core.Color = @core.Color::from_argb(0x00000000)

///|
let shell_danger : @core.Color = @core.Color::from_argb(0xFFB3261E)

///|
let shell_sidebar_bg : @core.Color = @core.Color::from_argb(0xFFEBE5DB)

///|
let shell_sidebar_active : @core.Color = @core.Color::from_argb(0xFFE6D6C3)

///|
let shell_inspector_bg : @core.Color = @core.Color::from_argb(0xFFF4EFE6)

///|
let shell_line : @core.Color = @core.Color::from_argb(0xFFDDD7CC)

///|
let shell_ink : @core.Color = @core.Color::from_argb(0xFF201C17)

///|
let shell_ink2 : @core.Color = @core.Color::from_argb(0xFF494136)

///|
let shell_muted : @core.Color = @core.Color::from_argb(0xFF6C6254)

///|
let shell_accent : @core.Color = @core.Color::from_argb(0xFF9D5923)

///|
let shell_conflict_bg : @core.Color = @core.Color::from_argb(0xFFF6E8D8)

///|
let shell_titlebar : @core.Color = @core.Color::from_argb(0xFFE9E3D9)

///|
let shell_segment_bg : @core.Color = @core.Color::from_argb(0xFFECE5DA)

///|
let shell_segment_active : @core.Color = @core.Color::from_argb(0xFFFBF8F1)

///|
fn shell_document_title(model : Model) -> String {
  model.active_tab().title()
}

///|
fn shell_icon(
  name : String,
  size : Double,
  color : @core.Color,
) -> @moui.View[Msg] {
  @views.lucide_icon(name, size~, color~, stroke_width=1.8, label=name)
}

///|
fn shell_icon_button(icon : String, message : Msg) -> @moui.View[Msg] {
  @views.container(
    shell_icon(icon, 16.0, shell_ink2),
    width=30.0,
    height=26.0,
    background=@core.Color::from_argb(0x00000000),
    corner_radius=5.0,
    padding=0.0,
    fill=false,
  ).on_tap(message)
}

///|
fn shell_mode_button(
  icon : String,
  message : Msg,
  active : Bool,
) -> @moui.View[Msg] {
  let button = shell_icon_button(icon, message)
  if active {
    @views.container(
      button,
      background=shell_segment_active,
      corner_radius=4.0,
      padding=0.0,
      fill=false,
    )
  } else {
    button
  }
}

///|
fn shell_row_fill(
  row : @moui.View[Msg],
  width : Double,
  background : @core.Color,
) -> @moui.View[Msg] {
  @views.container(row, width~, background~, padding=0.0, fill=true)
}

///|
fn shell_app_icon_path() -> String? {
  match sample_base_dir() {
    Some(directory) => {
      let crisp = directory + "/assets/app-icon-40.png"
      if @fs.path_exists(crisp) {
        Some(crisp)
      } else {
        let legacy = directory + "/assets/app-icon.png"
        if @fs.path_exists(legacy) {
          Some(legacy)
        } else {
          None
        }
      }
    }
    None => None
  }
}

///|
fn shell_topbar(_model : Model, width : Double) -> @moui.View[Msg] {
  let left = shell_row_fill(
    @views.row(
      [
        @views.spacer(min_length=64.0, weight=0.0),
        shell_icon_button("panel-left", ToggleSidebar),
      ],
      spacing=0.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    130.0,
    shell_titlebar,
  )
  let brand_icon = match shell_app_icon_path() {
    Some(path) =>
      @views.image(
        path,
        width=20.0,
        height=20.0,
        corner_radius=4.0,
        accessibility_label="Noto",
      )
    None => shell_icon("file-text", 17.0, shell_accent)
  }
  let brand = @views.row(
    [brand_icon, @views.text("Noto").foreground(shell_ink2)],
    spacing=7.0,
    justify=@views.MainAlign::Center,
    align=@views.CrossAlign::Center,
  )
  let right = shell_row_fill(
    @views.row(
      [
        @views.spacer(weight=1.0),
        shell_icon("search", 15.0, shell_muted),
        shell_icon("refresh-cw", 15.0, shell_muted),
        shell_icon_button("panel-right", ToggleInspector),
      ],
      spacing=8.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    130.0,
    shell_titlebar,
  )
  @views.container(
    @views.row(
      [left, @views.spacer(weight=1.0), brand, @views.spacer(weight=1.0), right],
      spacing=0.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height=44.0,
    background=shell_titlebar,
    padding=12.0,
    fill=true,
  )
}

///|
fn shell_is_markdown(name : String) -> Bool {
  name.has_suffix(".md") || name.has_suffix(".markdown")
}

///|
fn shell_display_name(name : String) -> String {
  let chars = name.to_array()
  if name.has_suffix(".markdown") {
    String::from_array(chars[:chars.length() - 9])
  } else if name.has_suffix(".md") {
    String::from_array(chars[:chars.length() - 3])
  } else {
    name
  }
}

///|
fn shell_append_vault_rows(
  items : Array[@moui.View[Msg]],
  entries : Array[@services.DirectoryEntry],
  model : Model,
  inner : Double,
  indent : Double,
  depth : Int32,
) -> Unit {
  if depth > 8 {
    return
  }
  for entry in entries {
    if entry.name.has_prefix(".") {
      continue
    }
    if entry.is_directory {
      let folder = model.vault_folder(entry.path)
      let expanded = match folder {
        Some(value) => value.expanded
        None => false
      }
      let selected = match model.selected_folder {
        Some(path) => path == entry.path
        None => false
      }
      items.push(
        shell_tree_row(
          entry.name,
          if expanded {
            "folder-open"
          } else {
            "folder"
          },
          indent,
          selected,
          false,
          inner,
          on_click=Some(ToggleVaultFolder(entry.path)),
          on_secondary=Some(point => {
            OpenTreeMenu(entry.path, entry.name, true, point)
          }),
        ),
      )
      if expanded {
        let children = match folder {
          Some(value) => value.entries
          None => []
        }
        if children.length() == 0 {
          items.push(
            shell_tree_row(
              "正在读取…",
              "file",
              indent + 16.0,
              false,
              true,
              inner,
            ),
          )
        } else {
          shell_append_vault_rows(
            items,
            children,
            model,
            inner,
            indent + 16.0,
            depth + 1,
          )
        }
      }
    } else if shell_is_markdown(entry.name) {
      let active = match model.document_path() {
        Some(path) => path == entry.path
        None => false
      }
      items.push(
        shell_tree_row(
          shell_display_name(entry.name),
          "file-text",
          indent,
          active,
          false,
          inner,
          on_click=Some(OpenVaultFile(entry.path)),
          on_secondary=Some(point => {
            OpenTreeMenu(entry.path, entry.name, false, point)
          }),
        ),
      )
    }
  }
}

///|
fn shell_tree_row(
  label : String,
  icon : String,
  indent : Double,
  active : Bool,
  muted : Bool,
  width : Double,
  count~ : String? = None,
  on_click~ : Msg? = None,
  on_secondary~ : ((@core.Point) -> Msg)? = None,
) -> @moui.View[Msg] {
  let background = if active { shell_sidebar_active } else { shell_sidebar_bg }
  let color = if active {
    shell_ink
  } else if muted {
    shell_muted
  } else {
    shell_ink2
  }
  let icon_color = if active { shell_accent } else { shell_muted }
  let row_children : Array[@moui.View[Msg]] = []
  if indent > 0.0 {
    row_children.push(@views.spacer(min_length=indent, weight=0.0))
  }
  row_children.push(shell_icon(icon, 14.0, icon_color))
  row_children.push(@views.text(label).foreground(color))
  match count {
    Some(value) => {
      row_children.push(@views.spacer(weight=1.0))
      row_children.push(@views.text(value).caption())
    }
    None => ()
  }
  let row = @views.container(
    @views.row(
      row_children,
      spacing=6.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width~,
    height=27.0,
    background~,
    corner_radius=5.0,
    padding=5.0,
    fill=true,
  )
  let row = match on_click {
    Some(message) => row.on_tap(message)
    None => row
  }
  match on_secondary {
    Some(handler) =>
      row.on_secondary_tap_with_frame((point, _frame) => handler(point))
    None => row
  }
}

///|
fn shell_menu_item(
  icon : String,
  label : String,
  message : Msg,
  dangerous : Bool,
) -> @moui.View[Msg] {
  let color = if dangerous { shell_danger } else { shell_ink2 }
  @views.container(
    @views.row(
      [shell_icon(icon, 14.0, color), @views.text(label).foreground(color)],
      spacing=8.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    ),
    width=204.0,
    height=29.0,
    background=shell_transparent,
    corner_radius=5.0,
    padding=8.0,
    fill=true,
  ).on_tap(message)
}

///|
fn shell_tree_context_menu(model : Model) -> @moui.View[Msg] {
  let items : Array[@moui.View[Msg]] = []
  match model.tree_menu() {
    Some(target) => {
      items.push(
        shell_menu_item(
          "copy",
          "复制相对路径",
          CopyTreeRelativePath,
          false,
        ),
      )
      items.push(
        shell_menu_item(
          "copy",
          "复制完整路径",
          CopyTreeAbsolutePath,
          false,
        ),
      )
      items.push(
        @views.divider(
          axis=@core.Axis::Horizontal,
          color=shell_line,
          thickness=1.0,
        ),
      )
      items.push(
        shell_menu_item(
          "trash-2",
          if target.is_directory {
            "删除文件夹…"
          } else {
            "删除…"
          },
          RequestDeleteTreeItem,
          true,
        ),
      )
    }
    None => ()
  }
  @views.container(
    @views.column(
      items,
      spacing=2.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width=220.0,
    background=shell_paper,
    corner_radius=8.0,
    padding=4.0,
    fill=false,
  )
}

///|
fn shell_delete_alert(target : PendingDelete) -> @moui.View[Msg] {
  let message = if target.is_directory {
    "将永久删除文件夹“" +
    target.name +
    "”及其全部内容，且不会移到废纸篓。此操作无法撤销。"
  } else {
    "将永久删除“" +
    target.name +
    "”，且不会移到废纸篓。此操作无法撤销。"
  }
  @views.dialog(
    "删除" +
    (if target.is_directory { "文件夹" } else { "文件" }) +
    "？",
    subtitle=target.name,
    content=@views.text(message, width=340.0, wrap=true).foreground(shell_ink2),
    primary_action=Some(
      @views.StateViewAction::new(label="删除", message=ConfirmDeleteTreeItem),
    ),
    secondary_action=Some(
      @views.StateViewAction::new(label="取消", message=CancelDeleteTreeItem),
    ),
    width=400.0,
    height=220.0,
  )
}

///|
fn shell_sidebar(
  model : Model,
  width : Double,
  height : Double,
) -> @moui.View[Msg] {
  let inner = (width - 20.0).max(140.0)
  let items : Array[@moui.View[Msg]] = []
  items.push(
    shell_row_fill(
      @views.row(
        [
          @views.text("文件").caption(),
          @views.spacer(weight=1.0),
          shell_icon_button("plus", NewFile),
        ],
        spacing=4.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Center,
      ),
      inner,
      shell_sidebar_bg,
    ),
  )
  items.push(@views.spacer(min_length=8.0, weight=0.0))
  match model.vault_root {
    None => {
      items.push(
        @views.text("示例文件树 · 点左下角选择本地知识库").caption(),
      )
      items.push(@views.spacer(min_length=4.0, weight=0.0))
      items.push(
        shell_tree_row("Daily", "folder-open", 0.0, false, false, inner),
      )
      for name in ["2027-01-01", "2026-12-31", "2026-12-29"] {
        items.push(shell_tree_row(name, "file-text", 16.0, false, true, inner))
      }
      items.push(
        shell_tree_row("开发", "folder-open", 0.0, false, false, inner),
      )
      items.push(
        shell_tree_row(
          shell_document_title(model),
          "file-text",
          16.0,
          true,
          false,
          inner,
        ),
      )
      for name in ["MoUI", "架构设计"] {
        items.push(shell_tree_row(name, "file-text", 16.0, false, true, inner))
      }
      items.push(shell_tree_row("阅读", "folder", 0.0, false, false, inner))
    }
    Some(_) =>
      if model.vault_entries.length() == 0 {
        items.push(@views.text("文件夹中没有 Markdown 笔记").caption())
      } else {
        shell_append_vault_rows(
          items,
          model.vault_entries,
          model,
          inner,
          0.0,
          0,
        )
      }
  }
  items.push(@views.spacer(min_length=10.0, weight=0.0))
  items.push(
    @views.divider(axis=@core.Axis::Horizontal, color=shell_line, thickness=1.0),
  )
  items.push(@views.spacer(min_length=8.0, weight=0.0))
  items.push(@views.text("资料库").caption())
  items.push(
    shell_tree_row("标签", "tag", 0.0, false, false, inner, count=Some("8")),
  )
  items.push(
    shell_tree_row("集合", "table", 0.0, false, false, inner, count=Some("1")),
  )
  items.push(
    shell_tree_row(
      "附件",
      "paperclip",
      0.0,
      false,
      false,
      inner,
      count=Some("4"),
    ),
  )
  items.push(@views.spacer(min_length=12.0, weight=1.0))
  items.push(
    @views.divider(axis=@core.Axis::Horizontal, color=shell_line, thickness=1.0),
  )
  items.push(@views.spacer(min_length=8.0, weight=0.0))
  let vault_label = match model.vault_root {
    Some(root) =>
      match path_basename(root) {
        "" => root
        name => name
      }
    None => "我的知识库"
  }
  let vault_action = match model.vault_root {
    Some(_) => "切换知识库…"
    None => "选择本地知识库…"
  }
  items.push(
    shell_row_fill(
      @views.row(
        [
          shell_icon("folder-open", 16.0, shell_muted),
          @views.column(
            [
              @views.text(vault_label).foreground(shell_ink),
              @views.text(vault_action).caption(),
            ],
            spacing=0.0,
            justify=@views.MainAlign::Start,
            align=@views.CrossAlign::Start,
          ),
          @views.spacer(weight=1.0),
          shell_icon("chevron-down", 13.0, shell_muted),
          shell_icon("settings", 15.0, shell_muted),
        ],
        spacing=8.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Center,
      ),
      inner,
      shell_sidebar_bg,
    ).on_tap(PickVaultFolder),
  )
  @views.container(
    @views.column(
      items,
      spacing=2.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width~,
    height~,
    background=shell_sidebar_bg,
    padding=10.0,
    fill=true,
  )
}

///|
fn shell_property_row(
  label : String,
  value : String,
  value_color : @core.Color,
) -> @moui.View[Msg] {
  @views.row(
    [
      @views.text(label, width=50.0).caption(),
      @views.text(value).foreground(value_color),
    ],
    spacing=8.0,
    justify=@views.MainAlign::Start,
    align=@views.CrossAlign::Center,
  )
}

///|
fn shell_segment_tab(
  label : String,
  message : Msg,
  active : Bool,
  width : Double,
) -> @moui.View[Msg] {
  let button = @views.button(
    label,
    on_click=message,
    variant=@views.ButtonVariant::Ghost,
    size=@views.ButtonSize::Small,
    width~,
    height=22.0,
  )
  if active {
    @views.container(
      button,
      width~,
      height=22.0,
      background=shell_segment_active,
      corner_radius=4.0,
      padding=0.0,
      fill=true,
    )
  } else {
    button
  }
}

///|
fn shell_inspector_document(model : Model, width : Double) -> @moui.View[Msg] {
  let inner = (width - 28.0).max(160.0)
  let title = shell_document_title(model)
  let demo = match model.document_path() {
    None => title == "Noto 编辑器 MVP"
    Some(_) => false
  }
  let path_line = match model.document_path() {
    Some(path) => path
    None =>
      if demo {
        "开发/Noto 编辑器 MVP.md"
      } else {
        "示例文档 · 尚未保存到文件"
      }
  }
  let created = if demo { "2027/01/01" } else { "—" }
  let alias_value = if demo { "Noto" } else { "—" }
  let updated = if demo { "刚刚" } else { "—" }
  let tags = if demo { "#基础  #Markdown" } else { "未设置" }
  let tag_color = if demo { shell_accent } else { shell_muted }
  let status_row = if demo {
    @views.row(
      [
        @views.text("状态", width=50.0).caption(),
        @views.text("●").foreground(shell_accent),
        @views.text("进行中").foreground(shell_ink2),
      ],
      spacing=4.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Center,
    )
  } else {
    shell_property_row("状态", "未设置", shell_muted)
  }
  @views.column(
    [
      @views.text(title).foreground(shell_ink),
      @views.text(path_line).caption(),
      @views.divider(
        axis=@core.Axis::Horizontal,
        color=shell_line,
        thickness=1.0,
      ),
      @views.spacer(min_length=2.0, weight=0.0),
      shell_row_fill(
        @views.row(
          [
            @views.text("属性").caption(),
            @views.spacer(weight=1.0),
            @views.text("待接入").caption(),
          ],
          spacing=6.0,
          justify=@views.MainAlign::Start,
          align=@views.CrossAlign::Center,
        ),
        inner,
        shell_inspector_bg,
      ),
      shell_property_row("标签", tags, tag_color),
      status_row,
      shell_property_row("创建", created, shell_ink2),
      shell_property_row("别名", alias_value, shell_ink2),
      shell_property_row("更新", updated, shell_ink2),
      shell_property_row("路径", path_line, shell_muted),
      @views.spacer(min_length=4.0, weight=0.0),
      @views.divider(
        axis=@core.Axis::Horizontal,
        color=shell_line,
        thickness=1.0,
      ),
      shell_row_fill(
        @views.row(
          [
            @views.text("反向链接").caption(),
            @views.spacer(weight=1.0),
            @views.text("0").caption(),
          ],
          spacing=6.0,
          justify=@views.MainAlign::Start,
          align=@views.CrossAlign::Center,
        ),
        inner,
        shell_inspector_bg,
      ),
      @views.text("暂无反向链接").caption(),
    ],
    spacing=7.0,
    justify=@views.MainAlign::Start,
    align=@views.CrossAlign::Start,
  )
}

///|
fn shell_inspector_graph(model : Model, width : Double) -> @moui.View[Msg] {
  let inner = (width - 24.0).max(160.0)
  @views.column(
    [
      @views.text("局部图谱").foreground(shell_ink2),
      @views.container(
        @views.column(
          [
            shell_icon("file-text", 22.0, shell_accent),
            @views.text(shell_document_title(model)).foreground(shell_ink),
            @views.text("关联笔记会显示在这里").caption(),
          ],
          spacing=8.0,
          justify=@views.MainAlign::Center,
          align=@views.CrossAlign::Center,
        ),
        width=inner,
        height=150.0,
        background=shell_canvas,
        corner_radius=8.0,
        padding=14.0,
        fill=true,
      ),
      @views.text("图谱将在文件树与链接索引接入后启用").caption(),
    ],
    spacing=10.0,
    justify=@views.MainAlign::Start,
    align=@views.CrossAlign::Start,
  )
}

///|
fn shell_inspector(
  model : Model,
  width : Double,
  height : Double,
) -> @moui.View[Msg] {
  let inner = (width - 28.0).max(160.0)
  let tab_width = ((inner - 6.0) / 2.0).max(70.0)
  let graph = model.showing_graph()
  let body = if graph {
    shell_inspector_graph(model, width)
  } else {
    shell_inspector_document(model, width)
  }
  @views.container(
    @views.column(
      [
        @views.text("笔记信息").caption(),
        @views.spacer(min_length=4.0, weight=0.0),
        @views.container(
          @views.row(
            [
              shell_segment_tab(
                "文档",
                ShowDocumentInspector,
                !graph,
                tab_width,
              ),
              shell_segment_tab("图谱", ShowGraphInspector, graph, tab_width),
            ],
            spacing=2.0,
            justify=@views.MainAlign::Start,
            align=@views.CrossAlign::Center,
          ),
          width=inner,
          height=26.0,
          background=shell_segment_bg,
          corner_radius=6.0,
          padding=2.0,
          fill=true,
        ),
        @views.spacer(min_length=6.0, weight=0.0),
        @views.divider(
          axis=@core.Axis::Horizontal,
          color=shell_line,
          thickness=1.0,
        ),
        @views.spacer(min_length=6.0, weight=0.0),
        body,
        @views.spacer(min_length=12.0, weight=1.0),
        @views.divider(
          axis=@core.Axis::Horizontal,
          color=shell_line,
          thickness=1.0,
        ),
        @views.spacer(min_length=8.0, weight=0.0),
        shell_row_fill(
          @views.row(
            [
              shell_icon("folder-open", 15.0, shell_accent),
              @views.text("我的日历").foreground(shell_ink2),
              @views.spacer(weight=1.0),
              @views.text("1 月 1 日").caption(),
            ],
            spacing=8.0,
            justify=@views.MainAlign::Start,
            align=@views.CrossAlign::Center,
          ),
          inner,
          shell_inspector_bg,
        ),
      ],
      spacing=4.0,
      justify=@views.MainAlign::Start,
      align=@views.CrossAlign::Start,
    ),
    width~,
    height~,
    background=shell_inspector_bg,
    padding=14.0,
    fill=true,
  )
}
