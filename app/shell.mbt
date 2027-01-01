///|
/// Warm paper / ink / amber palette used by the application shell.
let shell_paper : @core.Color = @core.Color::from_argb(0xFFFFFDF8)

///|
let shell_canvas : @core.Color = @core.Color::from_argb(0xFFFBF9F4)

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
  for line in model.source().split("\n") {
    let text = line.trim().to_owned()
    if text.has_prefix("# ") {
      let chars = text.to_array()
      let title = String::from_array(chars[2:]).trim().to_owned()
      if title != "" {
        return title
      }
    }
  }
  model.document_label()
}

///|
fn shell_icon_button(icon : @views.IconName, message : Msg) -> @moui.View[Msg] {
  @views.button(
    "",
    on_click=message,
    variant=@views.ButtonVariant::Ghost,
    size=@views.ButtonSize::Small,
    icon=Some(icon),
    width=30.0,
    height=26.0,
  )
}

///|
fn shell_mode_button(
  icon : @views.IconName,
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
      let path = directory + "/assets/app-icon.png"
      if @fs.path_exists(path) {
        Some(path)
      } else {
        None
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
        shell_icon_button(@views.IconName::Sidebar, ToggleSidebar),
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
    None =>
      @views.icon(@views.IconName::FileMarkdown, size=17.0, color=shell_accent)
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
        @views.icon(@views.IconName::Search, size=15.0, color=shell_muted),
        @views.icon(@views.IconName::Refresh, size=15.0, color=shell_muted),
        shell_icon_button(@views.IconName::Columns, ToggleInspector),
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
) -> Unit {
  for entry in entries {
    if entry.name.has_prefix(".") {
      continue
    }
    if entry.is_directory {
      let expanded = match model.expanded_folder {
        Some(path) => path == entry.path
        None => false
      }
      items.push(
        shell_tree_row(
          entry.name,
          if expanded {
            @views.IconName::FolderOpened
          } else {
            @views.IconName::Folder
          },
          indent,
          false,
          false,
          inner,
          on_click=Some(ToggleVaultFolder(entry.path)),
        ),
      )
      if expanded {
        if model.expanded_entries.length() == 0 {
          items.push(
            shell_tree_row(
              "正在读取…",
              @views.IconName::File,
              indent + 16.0,
              false,
              true,
              inner,
            ),
          )
        } else {
          for child in model.expanded_entries {
            if child.name.has_prefix(".") {
              continue
            }
            if child.is_directory {
              items.push(
                shell_tree_row(
                  child.name,
                  @views.IconName::Folder,
                  indent + 16.0,
                  false,
                  false,
                  inner,
                ),
              )
            } else if shell_is_markdown(child.name) {
              let active = match model.document_path {
                Some(path) => path == child.path
                None => false
              }
              items.push(
                shell_tree_row(
                  shell_display_name(child.name),
                  @views.IconName::FileMarkdown,
                  indent + 16.0,
                  active,
                  false,
                  inner,
                  on_click=Some(OpenVaultFile(child.path)),
                ),
              )
            }
          }
        }
      }
    } else if shell_is_markdown(entry.name) {
      let active = match model.document_path {
        Some(path) => path == entry.path
        None => false
      }
      items.push(
        shell_tree_row(
          shell_display_name(entry.name),
          @views.IconName::FileMarkdown,
          indent,
          active,
          false,
          inner,
          on_click=Some(OpenVaultFile(entry.path)),
        ),
      )
    }
  }
}

///|
fn shell_tree_row(
  label : String,
  icon : @views.IconName,
  indent : Double,
  active : Bool,
  muted : Bool,
  width : Double,
  count~ : String? = None,
  on_click~ : Msg? = None,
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
  row_children.push(@views.icon(icon, size=14.0, color=icon_color))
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
  match on_click {
    Some(message) => row.on_tap(message)
    None => row
  }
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
          shell_icon_button(@views.IconName::Plus, NewFile),
          shell_icon_button(@views.IconName::FolderOpen, PickVaultFolder),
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
        @views.text("示例文件树 · 点文件夹图标打开知识库").caption(),
      )
      items.push(@views.spacer(min_length=4.0, weight=0.0))
      items.push(
        shell_tree_row(
          "Daily",
          @views.IconName::FolderOpened,
          0.0,
          false,
          false,
          inner,
        ),
      )
      for name in ["2027-01-01", "2026-12-31", "2026-12-29"] {
        items.push(
          shell_tree_row(
            name,
            @views.IconName::FileMarkdown,
            16.0,
            false,
            true,
            inner,
          ),
        )
      }
      items.push(
        shell_tree_row(
          "开发",
          @views.IconName::FolderOpened,
          0.0,
          false,
          false,
          inner,
        ),
      )
      items.push(
        shell_tree_row(
          shell_document_title(model),
          @views.IconName::FileMarkdown,
          16.0,
          true,
          false,
          inner,
        ),
      )
      for name in ["MoUI", "架构设计"] {
        items.push(
          shell_tree_row(
            name,
            @views.IconName::FileMarkdown,
            16.0,
            false,
            true,
            inner,
          ),
        )
      }
      items.push(
        shell_tree_row(
          "阅读",
          @views.IconName::Folder,
          0.0,
          false,
          false,
          inner,
        ),
      )
    }
    Some(_) =>
      if model.vault_entries.length() == 0 {
        items.push(@views.text("文件夹中没有 Markdown 笔记").caption())
      } else {
        shell_append_vault_rows(items, model.vault_entries, model, inner, 0.0)
      }
  }
  items.push(@views.spacer(min_length=10.0, weight=0.0))
  items.push(
    @views.divider(axis=@core.Axis::Horizontal, color=shell_line, thickness=1.0),
  )
  items.push(@views.spacer(min_length=8.0, weight=0.0))
  items.push(@views.text("资料库").caption())
  items.push(
    shell_tree_row(
      "标签",
      @views.IconName::Pin,
      0.0,
      false,
      false,
      inner,
      count=Some("8"),
    ),
  )
  items.push(
    shell_tree_row(
      "集合",
      @views.IconName::Table,
      0.0,
      false,
      false,
      inner,
      count=Some("1"),
    ),
  )
  items.push(
    shell_tree_row(
      "附件",
      @views.IconName::FileImage,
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
  items.push(
    shell_row_fill(
      @views.row(
        [
          @views.icon(
            @views.IconName::FolderOpened,
            size=16.0,
            color=shell_muted,
          ),
          @views.column(
            [
              @views.text("我的知识库").foreground(shell_ink),
              @views.text("本地 Markdown").caption(),
            ],
            spacing=0.0,
            justify=@views.MainAlign::Start,
            align=@views.CrossAlign::Start,
          ),
          @views.spacer(weight=1.0),
          @views.icon(@views.IconName::Gear, size=15.0, color=shell_muted),
        ],
        spacing=8.0,
        justify=@views.MainAlign::Start,
        align=@views.CrossAlign::Center,
      ),
      inner,
      shell_sidebar_bg,
    ),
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
  let demo = match model.document_path {
    None => title == "Noto 编辑器 MVP"
    Some(_) => false
  }
  let path_line = match model.document_path {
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
            @views.icon(
              @views.IconName::FileMarkdown,
              size=22.0,
              color=shell_accent,
            ),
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
              @views.icon(
                @views.IconName::FolderOpened,
                size=15.0,
                color=shell_accent,
              ),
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
