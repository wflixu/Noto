///|
/// Shared with the macOS host so the self-drawn top bar can act as the
/// window's drag band while the native traffic lights stay visible.
let window_drag_region : @services.WindowDragRegionSource = @services.WindowDragRegionSource::new()

///|
pub fn window_drag_source() -> @services.WindowDragRegionSource {
  window_drag_region
}

///|
fn register_image_metrics_reader() -> Unit {
  @editor.set_image_metrics_reader(fn(source) {
    if source.has_prefix("http://") ||
      source.has_prefix("https://") ||
      source.has_prefix("data:") ||
      source.has_prefix("file://") {
      None
    } else {
      Some(@fs.read_file_to_bytes(source)) catch {
        _ => None
      }
    }
  })
}

///|
pub fn program_with_environment(
  environment : @services.AppEnvironment,
) -> @moui.Program[Model, Msg] {
  let services = environment.services()
  let clock = environment.clock()
  @moui.Program::new_with_environment(
    init=fn() {
      register_image_metrics_reader()
      // The center of the 44px top bar (brand and surrounding empty space) is
      // a native window-drag band. Sidebar toggle, traffic lights, and right
      // icons remain normal clickable controls.
      services
      .platform()
      .window_drag()
      .set_region(
        Some(@core.Rect::new(x=160.0, y=0.0, width=900.0, height=44.0)),
      )
      (Model::new(), read_vault_root_effect(services))
    },
    update=fn(model, msg) { update_with_clock(model, msg, services, clock) },
    view=fn(model, runtime_environment) { view(model, runtime_environment) },
  ).with_commands(commands=_ => shortcut_commands())
}

///|
pub fn program() -> @moui.Program[Model, Msg] {
  program_with_environment(@services.AppEnvironment::new())
}

///|
fn meta() -> @views.KeyModifiers {
  @views.KeyModifiers::new(meta=true)
}

///|
fn meta_shift() -> @views.KeyModifiers {
  @views.KeyModifiers::new(meta=true, shift=true)
}

///|
fn host_command(
  label : String,
  key : String,
  modifiers : @views.KeyModifiers,
  message : Msg,
) -> @moui.ProgramCommand[Msg] {
  @moui.ProgramCommand::new(
    command=@views.ActionCommand::new(
      intent=@views.CommandIntent::Activate,
      label~,
      shortcut=Some(@views.KeyboardShortcut::new(key~, modifiers~)),
      context_menu=false,
    ),
    message~,
  )
}

///|
fn meta_alt() -> @views.KeyModifiers {
  @views.KeyModifiers::new(meta=true, alt=true)
}

///|
fn shortcut_commands() -> Array[@moui.ProgramCommand[Msg]] {
  [
    host_command("标题 1", "1", meta_alt(), ApplyCommand(@editor.heading(1))),
    host_command("标题 2", "2", meta_alt(), ApplyCommand(@editor.heading(2))),
    host_command("标题 3", "3", meta_alt(), ApplyCommand(@editor.heading(3))),
    host_command(
      "待办清单",
      "4",
      meta_alt(),
      ApplyCommand(@editor.task_list()),
    ),
    host_command(
      "无序列表",
      "5",
      meta_alt(),
      ApplyCommand(@editor.bullet_list()),
    ),
    host_command(
      "有序列表",
      "6",
      meta_alt(),
      ApplyCommand(@editor.ordered_list()),
    ),
    host_command("引用", "7", meta_alt(), ApplyCommand(@editor.quote())),
    host_command(
      "代码块",
      "8",
      meta_alt(),
      ApplyCommand(@editor.code_block()),
    ),
    host_command("表格", "9", meta_alt(), ApplyCommand(@editor.table())),
    host_command("粗体", "b", meta(), ApplyCommand(@editor.bold())),
    host_command("斜体", "i", meta(), ApplyCommand(@editor.italic())),
    host_command(
      "行内代码",
      "e",
      meta(),
      ApplyCommand(@editor.inline_code()),
    ),
    host_command(
      "删除线",
      "X",
      meta_shift(),
      ApplyCommand(@editor.strikethrough()),
    ),
    host_command("链接", "l", meta(), ApplyCommand(@editor.link())),
    host_command("图片", "I", meta_shift(), ApplyCommand(@editor.image())),
    host_command("勾选当前任务", "Enter", meta(), ToggleCurrentTask),
    host_command("撤销", "z", meta(), Undo),
    host_command("重做", "Z", meta_shift(), Redo),
    host_command("新建", "n", meta(), NewFile),
    host_command("打开", "o", meta(), OpenFile),
    host_command("保存", "s", meta(), SaveFile),
    // macOS reports Shift+letter as the uppercase character in
    // charactersIgnoringModifiers; shortcuts compare the key literally.
    host_command("另存为", "S", meta_shift(), SaveAsFile),
  ]
}
