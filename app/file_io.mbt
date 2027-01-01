///|
fn with_status(model : Model, status : String) -> Model {
  { ..model, status, }
}

///|
fn parent_directory(path : String) -> String? {
  let chars = path.to_array()
  let mut last = -1
  for index in 0..<chars.length() {
    if chars[index] == '/' {
      last = index
    }
  }
  if last < 0 {
    None
  } else if last == 0 {
    Some("/")
  } else {
    Some(String::from_array(chars[:last]))
  }
}

///|
fn load_document(model : Model, path : String, text : String) -> Model {
  let directory = parent_directory(path)
  let inside_vault = match model.vault_root {
    Some(root) => path.has_prefix(root + "/")
    None => false
  }
  {
    ..model,
    session: @editor.new_session(text),
    selection: @editor.select(0, None),
    document_path: Some(path),
    saved_source: text,
    base_dir: directory,
    status: "已打开",
    disk_conflict: false,
    source_mode: false,
    history: @editor.new_history(),
    vault_root: if inside_vault {
      model.vault_root
    } else {
      directory
    },
    vault_entries: if inside_vault {
      model.vault_entries
    } else {
      []
    },
    expanded_folder: if inside_vault {
      model.expanded_folder
    } else {
      None
    },
    expanded_entries: if inside_vault {
      model.expanded_entries
    } else {
      []
    },
  }
}

///|
fn new_document(model : Model) -> Model {
  {
    ..model,
    session: @editor.new_session(""),
    selection: @editor.select(0, None),
    document_path: None,
    saved_source: "",
    base_dir: None,
    status: "新建文档",
    disk_conflict: false,
    source_mode: false,
    history: @editor.new_history(),
  }
}

///|
fn mark_document_saved(model : Model, path : String, text : String) -> Model {
  {
    ..model,
    document_path: Some(path),
    saved_source: text,
    base_dir: parent_directory(path),
    status: "已保存",
    disk_conflict: false,
  }
}

///|
fn file_dialog_error(prefix : String, error : @services.ServiceError) -> String {
  prefix + "：" + error.message
}

///|
fn open_dialog_effect(services : @services.AppServices) -> @moui.Effect[Msg] {
  services
  .files()
  .open_file(
    options=@services.FileDialogOptions::new(title="打开 Markdown", filters=[
      "md", "markdown",
    ]),
  )
  .effect(map=result => OpenDialogResult(result))
}

///|
fn save_dialog_effect(
  services : @services.AppServices,
  title : String,
  default_name : String,
  wrap : (@services.ServiceTaskResult[String]) -> Msg,
) -> @moui.Effect[Msg] {
  services
  .files()
  .save_file(
    options=@services.FileDialogOptions::new(
      title~,
      filters=["md", "markdown"],
      default_name=Some(default_name),
    ),
  )
  .effect(map=wrap)
}

///|
fn save_default_name(model : Model) -> String {
  match model.document_path {
    Some(path) =>
      match path_basename(path) {
        "" => "未命名.md"
        name => name
      }
    None => "未命名.md"
  }
}

///|
fn start_write(
  model : Model,
  path : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  let text = @editor.source(model.session)
  (
    with_status({ ..model, disk_conflict: false, }, "正在保存…"),
    services
    .files()
    .write_text(path, text)
    .effect(map=result => FileWritten(path, text, result)),
  )
}

///|
/// 写盘之前先读磁盘：只有磁盘内容仍等于上次读取 / 保存的基线时才允许覆盖。
/// 另存到当前文档之外的路径时，磁盘上已有的任何内容都算冲突，避免静默覆盖别的文件。
fn disk_conflicts(model : Model, path : String, disk : String) -> Bool {
  match model.document_path {
    Some(current) => current != path || disk != model.saved_source
    None => true
  }
}

///|
fn start_checked_write(
  model : Model,
  path : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  (
    with_status(model, "正在检查磁盘…"),
    services
    .files()
    .read_text(path)
    .effect(map=result => SaveChecked(path, result)),
  )
}

///|
/// `[[目标]]` 里的目标换成同目录下的 Markdown 路径；`#锚点` 去掉，缺 `.md` 时补上。
fn wiki_note_path(model : Model, name : String) -> String? {
  let base = match model.base_dir {
    Some(dir) => dir
    None => return None
  }
  let chars = name.to_array()
  let mut end = chars.length()
  for index in 0..<chars.length() {
    if chars[index] == '#' {
      end = index
      break
    }
  }
  let stem = String::from_array(chars[:end])
  if stem == "" {
    return None
  }
  let file = if stem.has_suffix(".md") { stem } else { stem + ".md" }
  Some(base + "/" + file)
}

///|
fn open_wiki_target(
  model : Model,
  name : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  if model.dirty() {
    return (
      with_status(model, "有未保存的修改，请先保存"),
      @moui.Effect::none(),
    )
  }
  match wiki_note_path(model, name) {
    None =>
      (
        with_status(model, "无法解析链接目标：" + name),
        @moui.Effect::none(),
      )
    Some(path) => {
      let effect = services
        .files()
        .read_text(path)
        .effect(map=result => FileRead(path, result))
      (with_status(model, "正在打开 " + name + "…"), effect)
    }
  }
}

///|
fn vault_list_effect(
  services : @services.AppServices,
  path : String,
) -> @moui.Effect[Msg] {
  services
  .files()
  .list_directory(path)
  .effect(map=result => VaultListed(path, result))
}

///|
fn vault_folder_list_effect(
  services : @services.AppServices,
  path : String,
) -> @moui.Effect[Msg] {
  services
  .files()
  .list_directory(path)
  .effect(map=result => VaultFolderListed(path, result))
}

///|
fn pick_vault_folder_effect(
  services : @services.AppServices,
) -> @moui.Effect[Msg] {
  services
  .files()
  .pick_directory(
    options=@services.FileDialogOptions::new(title="打开知识库文件夹"),
  )
  .effect(map=result => DirectoryPicked(result))
}

///|
fn open_vault_file_effect(
  services : @services.AppServices,
  path : String,
) -> @moui.Effect[Msg] {
  services.files().read_text(path).effect(map=result => FileRead(path, result))
}

///|
pub fn update_with_services(
  model : Model,
  msg : Msg,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  update_with_clock(model, msg, services, None)
}

///|
/// 带时钟的更新入口：时钟只用于撤销历史的连续输入合并窗口。
pub fn update_with_clock(
  model : Model,
  msg : Msg,
  services : @services.AppServices,
  clock : (() -> Double)?,
) -> (Model, @moui.Effect[Msg]) {
  let at_ms = match clock {
    Some(now) => now().to_int64()
    None => 0
  }
  match msg {
    PickVaultFolder =>
      (
        with_status(model, "正在选择知识库文件夹…"),
        pick_vault_folder_effect(services),
      )
    DirectoryPicked(result) =>
      match result {
        @services.Success(path) => {
          let next = {
            ..model,
            vault_root: Some(path),
            vault_entries: [],
            expanded_folder: None,
            expanded_entries: [],
          }
          (
            with_status(next, "已打开知识库"),
            vault_list_effect(services, path),
          )
        }
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法选择知识库文件夹", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消打开知识库"), @moui.Effect::none())
      }
    VaultListed(root, result) =>
      match result {
        @services.Success(entries) =>
          (
            { ..model, vault_root: Some(root), vault_entries: entries, },
            @moui.Effect::none(),
          )
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法读取文件夹", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled => (model, @moui.Effect::none())
      }
    OpenVaultFile(path) =>
      if model.dirty() {
        (
          with_status(model, "有未保存的修改，请先保存"),
          @moui.Effect::none(),
        )
      } else {
        (
          with_status(model, "正在打开…"),
          open_vault_file_effect(services, path),
        )
      }
    ToggleVaultFolder(path) =>
      match model.expanded_folder {
        Some(current) =>
          if current == path {
            (
              { ..model, expanded_folder: None, expanded_entries: [], },
              @moui.Effect::none(),
            )
          } else {
            (
              { ..model, expanded_folder: Some(path), expanded_entries: [], },
              vault_folder_list_effect(services, path),
            )
          }
        None =>
          (
            { ..model, expanded_folder: Some(path), expanded_entries: [], },
            vault_folder_list_effect(services, path),
          )
      }
    VaultFolderListed(path, result) =>
      match model.expanded_folder {
        Some(current) =>
          if current == path {
            match result {
              @services.Success(entries) =>
                ({ ..model, expanded_entries: entries, }, @moui.Effect::none())
              @services.Failure(error) =>
                (
                  with_status(
                    model,
                    file_dialog_error("无法读取文件夹", error),
                  ),
                  @moui.Effect::none(),
                )
              @services.Cancelled => (model, @moui.Effect::none())
            }
          } else {
            (model, @moui.Effect::none())
          }
        None => (model, @moui.Effect::none())
      }
    OpenFile =>
      if model.dirty() {
        (
          with_status(model, "有未保存的修改，请先保存"),
          @moui.Effect::none(),
        )
      } else {
        (
          with_status(model, "正在选择文件…"),
          open_dialog_effect(services),
        )
      }
    OpenDialogResult(result) =>
      match result {
        @services.Success(path) => {
          let effect = services
            .files()
            .read_text(path)
            .effect(map=result => FileRead(path, result))
          (with_status(model, "正在读取…"), effect)
        }
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法选择文件", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消打开"), @moui.Effect::none())
      }
    FileRead(path, result) =>
      match result {
        @services.Success(text) => {
          let next = load_document(model, path, text)
          let effect = match next.vault_root {
            Some(directory) => vault_list_effect(services, directory)
            None => @moui.Effect::none()
          }
          (next, effect)
        }
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法读取文件", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消读取"), @moui.Effect::none())
      }
    SaveFile =>
      match model.document_path {
        Some(path) => start_checked_write(model, path, services)
        None =>
          (
            with_status(model, "正在选择保存位置…"),
            save_dialog_effect(services, "保存 Markdown", "未命名.md", result => {
              SaveDialogResult(result)
            }),
          )
      }
    SaveAsFile =>
      (
        with_status(model, "正在选择保存位置…"),
        save_dialog_effect(
          services,
          "另存为 Markdown",
          save_default_name(model),
          result => SaveAsDialogResult(result),
        ),
      )
    SaveDialogResult(result) =>
      match result {
        // 保存面板已经确认过覆盖；未命名文档没有可比较的基线，直接写入所选路径。
        @services.Success(path) => start_write(model, path, services)
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法选择保存位置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消保存"), @moui.Effect::none())
      }
    SaveAsDialogResult(result) =>
      match result {
        // 另存为同样以保存面板的覆盖确认为准，写入后再把文档路径切到新位置。
        @services.Success(path) => start_write(model, path, services)
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法选择保存位置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消另存为"), @moui.Effect::none())
      }
    SaveChecked(path, result) =>
      match result {
        @services.Success(disk) =>
          if disk_conflicts(model, path, disk) {
            (
              {
                ..model,
                disk_conflict: true,
                status: "磁盘上的文件已被外部修改，未覆盖",
              },
              @moui.Effect::none(),
            )
          } else {
            start_write(model, path, services)
          }
        // 读不到磁盘内容（多为文件不存在）时无法比对，交给写入本身报告错误。
        @services.Failure(_) => start_write(model, path, services)
        @services.Cancelled =>
          (with_status(model, "已取消保存"), @moui.Effect::none())
      }
    OverwriteFile =>
      match model.document_path {
        Some(path) => start_write(model, path, services)
        None => (model, @moui.Effect::none())
      }
    ReloadFile =>
      match model.document_path {
        Some(path) => {
          let effect = services
            .files()
            .read_text(path)
            .effect(map=result => FileRead(path, result))
          (with_status(model, "正在重新载入…"), effect)
        }
        None => (model, @moui.Effect::none())
      }
    CommandClick(offset) =>
      match
        @editor.link_target_at(model.session, @editor.select(offset, None)) {
        Some(resolved) =>
          match @editor.wiki_target(resolved) {
            Some(name) => open_wiki_target(model, name, services)
            None =>
              (with_status(model, "链接：" + resolved), @moui.Effect::none())
          }
        None => (model, @moui.Effect::none())
      }
    FileWritten(path, text, result) =>
      match result {
        @services.Success(_) =>
          (mark_document_saved(model, path, text), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("保存失败", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消保存"), @moui.Effect::none())
      }
    _ => (apply_msg(model, msg, at_ms), @moui.Effect::none())
  }
}
