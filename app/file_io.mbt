///|
fn with_status(model : Model, status : String) -> Model {
  with_active_status(model, status)
}

///|
fn with_tab_status(model : Model, tab_id : Int32, status : String) -> Model {
  match tab_index_of_id(model, tab_id) {
    Some(index) => {
      let tab = model.tabs[index]
      with_tab(model, { ..tab, status, })
    }
    None => model
  }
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
/// Open a loaded file in a new tab. Opening a path outside the current vault
/// root switches the sidebar to the file's directory, as the single-document
/// flow did before; an in-vault file keeps the expanded tree.
fn open_loaded_file_tab(
  model : Model,
  path : String,
  text : String,
  status : String,
) -> Model {
  let directory = parent_directory(path)
  let inside_vault = match model.vault_root {
    Some(root) => path.has_prefix(root + "/")
    None => false
  }
  let base = if inside_vault {
    model
  } else {
    { ..model, vault_root: directory, vault_entries: [], vault_folders: [], }
  }
  append_loaded_tab({ ..base, selected_folder: None, }, path, text, status)
}

///|
/// Replace the contents of an existing tab (reload), preserving its id and
/// every other open tab.
fn reload_document_tab(
  model : Model,
  tab_id : Int32,
  path : String,
  text : String,
) -> Model {
  match tab_index_of_id(model, tab_id) {
    Some(index) => {
      let tab = model.tabs[index]
      with_tab(model, {
        ..tab,
        session: @editor.new_session(text),
        selection: @editor.select(0, None),
        document_path: Some(path),
        saved_source: text,
        base_dir: parent_directory(path),
        status: "已重新载入",
        disk_conflict: false,
        source_mode: false,
        history: @editor.new_history(),
      })
    }
    None => model
  }
}

///|
fn mark_document_saved(
  model : Model,
  tab_id : Int32,
  path : String,
  text : String,
) -> Model {
  match tab_index_of_id(model, tab_id) {
    Some(index) => {
      let tab = model.tabs[index]
      with_tab(model, {
        ..tab,
        document_path: Some(path),
        saved_source: text,
        base_dir: parent_directory(path),
        status: "已保存",
        disk_conflict: false,
      })
    }
    None => model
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
  match model.document_path() {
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
  tab_id : Int32,
  path : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  match tab_index_of_id(model, tab_id) {
    Some(index) => {
      let tab = model.tabs[index]
      let text = @editor.source(tab.session)
      let next = with_tab(model, {
        ..tab,
        status: "正在保存…",
        disk_conflict: false,
      })
      (
        next,
        services
        .files()
        .write_text(path, text)
        .effect(map=result => FileWritten(tab_id, path, text, result)),
      )
    }
    None => (model, @moui.Effect::none())
  }
}

///|
/// 写盘之前先读磁盘：只有磁盘内容仍等于上次读取 / 保存的基线时才允许覆盖。
/// 另存到当前文档之外的路径时，磁盘上已有的任何内容都算冲突，避免静默覆盖别的文件。
fn disk_conflicts(tab : DocumentTab, path : String, disk : String) -> Bool {
  match tab.document_path {
    Some(current) => current != path || disk != tab.saved_source
    None => true
  }
}

///|
fn start_checked_write(
  model : Model,
  tab_id : Int32,
  path : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  match tab_index_of_id(model, tab_id) {
    Some(index) => {
      let tab = model.tabs[index]
      (
        with_tab(model, { ..tab, status: "正在检查磁盘…", }),
        services
        .files()
        .read_text(path)
        .effect(map=result => SaveChecked(tab_id, path, result)),
      )
    }
    None => (model, @moui.Effect::none())
  }
}

///|
/// `[[目标]]` 里的目标换成同目录下的 Markdown 路径；`#锚点` 去掉，缺 `.md` 时补上。
fn wiki_note_path(model : Model, name : String) -> String? {
  let base = match model.active_tab().base_dir {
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
      // The target will open in a new tab; leave the current tab's status
      // untouched so switching back later never shows a stale "opening" text.
      (model, effect)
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
fn with_vault_folder(model : Model, folder : VaultFolder) -> Model {
  let folders = model.vault_folders.copy()
  let mut index = 0
  let mut replaced = false
  while index < folders.length() {
    if folders[index].path == folder.path {
      folders[index] = folder
      replaced = true
      break
    }
    index = index + 1
  }
  if !replaced {
    folders.push(folder)
  }
  { ..model, vault_folders: folders, }
}

///|
const VAULT_ROOT_SETTING : String = "noto.vault_root"

///|
fn save_vault_root_effect(
  services : @services.AppServices,
  path : String,
) -> @moui.Effect[Msg] {
  services
  .settings()
  .write(VAULT_ROOT_SETTING, path)
  .effect(map=result => VaultRootSaved(result))
}

///|
fn read_vault_root_effect(
  services : @services.AppServices,
) -> @moui.Effect[Msg] {
  services
  .settings()
  .read(VAULT_ROOT_SETTING)
  .effect(map=result => VaultRestored(result))
}

///|
fn refresh_vault_effect(
  services : @services.AppServices,
  model : Model,
  save_root : Bool,
) -> @moui.Effect[Msg] {
  let effects : Array[@moui.Effect[Msg]] = []
  match model.vault_root {
    Some(root) => {
      effects.push(vault_list_effect(services, root))
      for folder in model.vault_folders {
        if folder.expanded {
          effects.push(vault_folder_list_effect(services, folder.path))
        }
      }
      if save_root {
        effects.push(save_vault_root_effect(services, root))
      }
    }
    None => ()
  }
  if effects.length() == 0 {
    @moui.Effect::none()
  } else {
    @moui.Effect::batch(effects)
  }
}

///|
fn unique_note_path(directory : String) -> String {
  let mut index = 0
  let mut path = directory + "/未命名.md"
  while @fs.path_exists(path) {
    index = index + 1
    path = directory + "/未命名 " + index.to_string() + ".md"
  }
  path
}

///|
fn vault_relative_path(model : Model, path : String) -> String {
  match model.vault_root {
    Some(root) => {
      let body = path.to_array()
      let prefix = (root + "/").to_array()
      if body.length() < prefix.length() {
        return path
      }
      let mut index = 0
      while index < prefix.length() {
        if body[index] != prefix[index] {
          return path
        }
        index = index + 1
      }
      String::from_array(body[prefix.length():])
    }
    None => path
  }
}

///|
fn tree_copy_effect(
  services : @services.AppServices,
  text : String,
  label : String,
) -> @moui.Effect[Msg] {
  services
  .clipboard()
  .write_text(text)
  .effect(map=result => TreePathCopied(label, result))
}

///|
fn tree_has_unsaved_tab(model : Model, path : String, is_dir : Bool) -> Bool {
  for tab in model.tabs {
    match tab.document_path {
      Some(open_path) => {
        let affected = if is_dir {
          open_path == path || open_path.has_prefix(path + "/")
        } else {
          open_path == path
        }
        if affected && tab_dirty(tab) {
          return true
        }
      }
      None => ()
    }
  }
  false
}

///|
fn prune_tree_entries(
  entries : Array[@services.DirectoryEntry],
  path : String,
  is_dir : Bool,
) -> Array[@services.DirectoryEntry] {
  let kept : Array[@services.DirectoryEntry] = []
  for entry in entries {
    let removed = entry.path == path ||
      (is_dir && entry.path.has_prefix(path + "/"))
    if !removed {
      kept.push(entry)
    }
  }
  kept
}

///|
fn prune_vault_after_delete(
  model : Model,
  path : String,
  is_dir : Bool,
) -> Model {
  let folders : Array[VaultFolder] = []
  for folder in model.vault_folders {
    let removed = folder.path == path ||
      (is_dir && folder.path.has_prefix(path + "/"))
    if !removed {
      folders.push({
        ..folder,
        entries: prune_tree_entries(folder.entries, path, is_dir),
      })
    }
  }
  let selected = match model.selected_folder {
    Some(folder) =>
      if folder == path || (is_dir && folder.has_prefix(path + "/")) {
        None
      } else {
        Some(folder)
      }
    None => None
  }
  {
    ..model,
    vault_entries: prune_tree_entries(model.vault_entries, path, is_dir),
    vault_folders: folders,
    selected_folder: selected,
    tree_menu: None,
    pending_delete: None,
  }
}

///|
fn tab_survives_tree_delete(
  tab : DocumentTab,
  path : String,
  is_dir : Bool,
) -> Bool {
  match tab.document_path {
    Some(open_path) =>
      if is_dir {
        !(open_path == path || open_path.has_prefix(path + "/"))
      } else {
        open_path != path
      }
    None => true
  }
}

///|
fn remove_tabs_for_deleted_path(
  model : Model,
  path : String,
  is_dir : Bool,
) -> Model {
  let kept : Array[DocumentTab] = []
  let mut new_active = -1
  let mut cursor = 0
  while cursor < model.tabs.length() {
    if tab_survives_tree_delete(model.tabs[cursor], path, is_dir) {
      if cursor == model.active_tab {
        new_active = kept.length()
      }
      kept.push(model.tabs[cursor])
    }
    cursor = cursor + 1
  }
  let empty = kept.length() == 0
  let fallback_active = if new_active >= 0 {
    new_active
  } else if empty {
    0
  } else if model.active_tab >= kept.length() {
    kept.length() - 1
  } else {
    model.active_tab
  }
  let base = {
    ..model,
    tabs: kept,
    active_tab: fallback_active,
    tree_menu: None,
    pending_delete: None,
  }
  if empty {
    append_blank_tab(base)
  } else {
    base
  }
}

///|
fn apply_tree_delete_success(
  model : Model,
  path : String,
  is_dir : Bool,
) -> Model {
  let pruned = prune_vault_after_delete(model, path, is_dir)
  remove_tabs_for_deleted_path(pruned, path, is_dir)
}

///|
fn tree_delete_file_effect(
  services : @services.AppServices,
  path : String,
) -> @moui.Effect[Msg] {
  services
  .files()
  .delete_file(path)
  .effect(map=result => TreeItemDeleted(path, false, result))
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
    NewFile =>
      match model.vault_root {
        Some(root) => {
          let directory = match model.selected_folder {
            Some(folder) => folder
            None => root
          }
          let path = unique_note_path(directory)
          (
            model,
            services
            .files()
            .write_text(path, "")
            .effect(map=result => VaultNoteCreated(path, result)),
          )
        }
        None => (apply_msg(model, msg, at_ms), @moui.Effect::none())
      }
    VaultRestored(result) =>
      match result {
        @services.Success(Some(path)) =>
          if path == "" {
            (model, @moui.Effect::none())
          } else {
            let next = {
              ..model,
              vault_root: Some(path),
              vault_entries: [],
              vault_folders: [],
              selected_folder: None,
            }
            (
              with_status(next, "已加载上次的知识库"),
              vault_list_effect(services, path),
            )
          }
        @services.Success(None) => (model, @moui.Effect::none())
        // No saved value (or settings unavailable in an offscreen/test host)
        // falls back to the built-in sample workspace without an error banner.
        @services.Failure(_) => (model, @moui.Effect::none())
        @services.Cancelled => (model, @moui.Effect::none())
      }
    VaultRootSaved(result) =>
      match result {
        @services.Success(_) => (model, @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法保存知识库设置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled => (model, @moui.Effect::none())
      }
    VaultNoteCreated(path, result) =>
      match result {
        @services.Success(_) => {
          let next = open_loaded_file_tab(model, path, "", "已新建笔记")
          (next, refresh_vault_effect(services, next, false))
        }
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法新建笔记", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消新建笔记"), @moui.Effect::none())
      }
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
            vault_folders: [],
            selected_folder: None,
          }
          (
            with_status(next, "已打开知识库"),
            refresh_vault_effect(services, next, true),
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
      match tab_index_of_path(model, path) {
        // Re-opening an already open note activates its existing tab; every
        // other note gets a brand-new tab and the previous tab stays open.
        Some(index) =>
          (
            { ..model, active_tab: index, selected_folder: None, },
            @moui.Effect::none(),
          )
        None => (model, open_vault_file_effect(services, path))
      }
    ToggleVaultFolder(path) =>
      match model.vault_folder(path) {
        Some(folder) =>
          if folder.expanded {
            (
              with_vault_folder({ ..model, selected_folder: Some(path), }, {
                ..folder,
                expanded: false,
              }),
              @moui.Effect::none(),
            )
          } else {
            (
              with_vault_folder({ ..model, selected_folder: Some(path), }, {
                ..folder,
                expanded: true,
              }),
              vault_folder_list_effect(services, path),
            )
          }
        None => {
          let next = with_vault_folder(
            { ..model, selected_folder: Some(path), },
            { path, entries: [], expanded: true, },
          )
          (next, vault_folder_list_effect(services, path))
        }
      }
    OpenTreeMenu(path, name, is_directory, anchor) =>
      (
        {
          ..model,
          tree_menu: Some({ path, name, is_directory, anchor, }),
          pending_delete: None,
        },
        @moui.Effect::none(),
      )
    CloseTreeMenu => ({ ..model, tree_menu: None, }, @moui.Effect::none())
    CopyTreeRelativePath =>
      match model.tree_menu {
        Some(target) => {
          let relative = vault_relative_path(model, target.path)
          (
            with_status({ ..model, tree_menu: None, }, "正在复制路径…"),
            tree_copy_effect(services, relative, "已复制相对路径"),
          )
        }
        None => (model, @moui.Effect::none())
      }
    CopyTreeAbsolutePath =>
      match model.tree_menu {
        Some(target) =>
          (
            with_status({ ..model, tree_menu: None, }, "正在复制路径…"),
            tree_copy_effect(services, target.path, "已复制完整路径"),
          )
        None => (model, @moui.Effect::none())
      }
    RequestDeleteTreeItem =>
      match model.tree_menu {
        Some(target) =>
          if target.is_directory {
            (
              with_status(
                { ..model, tree_menu: None, },
                "暂不支持在 Noto 中删除文件夹，请在 Finder 中操作",
              ),
              @moui.Effect::none(),
            )
          } else if tree_has_unsaved_tab(model, target.path, false) {
            (
              with_status(
                { ..model, tree_menu: None, },
                "无法删除：该文件有未保存的修改，请先保存",
              ),
              @moui.Effect::none(),
            )
          } else {
            (
              {
                ..model,
                tree_menu: None,
                pending_delete: Some({
                  path: target.path,
                  name: target.name,
                  is_directory: false,
                }),
              },
              @moui.Effect::none(),
            )
          }
        None => (model, @moui.Effect::none())
      }
    CancelDeleteTreeItem =>
      (
        with_status({ ..model, pending_delete: None, }, "已取消删除"),
        @moui.Effect::none(),
      )
    ConfirmDeleteTreeItem =>
      match model.pending_delete {
        Some(target) => {
          let next = { ..model, pending_delete: None, tree_menu: None, }
          if target.is_directory {
            (
              with_status(
                next, "暂不支持在 Noto 中删除文件夹，请在 Finder 中操作",
              ),
              @moui.Effect::none(),
            )
          } else {
            (
              with_status(next, "正在删除…"),
              tree_delete_file_effect(services, target.path),
            )
          }
        }
        None => (model, @moui.Effect::none())
      }
    TreePathCopied(label, result) =>
      match result {
        @services.Success(_) =>
          (with_status(model, label), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_status(model, "复制路径失败：" + error.message),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消复制"), @moui.Effect::none())
      }
    TreeItemDeleted(path, is_dir, result) =>
      match result {
        @services.Success(_) => {
          let next = apply_tree_delete_success(model, path, is_dir)
          let name = path_basename(path)
          let message = if is_dir {
            "已删除文件夹 " + name
          } else {
            "已删除 " + name
          }
          (
            with_status(next, message),
            refresh_vault_effect(services, next, false),
          )
        }
        @services.Failure(error) =>
          (
            with_status(model, "删除失败：" + error.message),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消删除"), @moui.Effect::none())
      }
    VaultFolderListed(path, result) =>
      match model.vault_folder(path) {
        Some(folder) =>
          match result {
            @services.Success(entries) =>
              (
                with_vault_folder(model, { ..folder, entries, }),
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
        None => (model, @moui.Effect::none())
      }
    OpenFile => (model, open_dialog_effect(services))
    OpenDialogResult(result) =>
      match result {
        @services.Success(path) => {
          let effect = services
            .files()
            .read_text(path)
            .effect(map=result => FileRead(path, result))
          (model, effect)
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
        @services.Success(text) =>
          match tab_index_of_path(model, path) {
            Some(index) =>
              (
                { ..model, active_tab: index, selected_folder: None, },
                @moui.Effect::none(),
              )
            None => {
              let next = open_loaded_file_tab(model, path, text, "已打开")
              let effect = refresh_vault_effect(services, next, true)
              (next, effect)
            }
          }
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法读取文件", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消读取"), @moui.Effect::none())
      }
    SaveFile => {
      let tab = model.active_tab()
      match tab.document_path {
        Some(path) => start_checked_write(model, tab.id, path, services)
        None =>
          (
            with_status(model, "正在选择保存位置…"),
            save_dialog_effect(services, "保存 Markdown", "未命名.md", result => {
              SaveDialogResult(tab.id, result)
            }),
          )
      }
    }
    SaveAsFile => {
      let tab = model.active_tab()
      (
        with_status(model, "正在选择保存位置…"),
        save_dialog_effect(
          services,
          "另存为 Markdown",
          save_default_name(model),
          result => SaveAsDialogResult(tab.id, result),
        ),
      )
    }
    SaveDialogResult(tab_id, result) =>
      match result {
        // 保存面板已经确认过覆盖；未命名文档没有可比较的基线，直接写入所选路径。
        @services.Success(path) => start_write(model, tab_id, path, services)
        @services.Failure(error) =>
          (
            with_tab_status(
              model,
              tab_id,
              file_dialog_error("无法选择保存位置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (
            with_tab_status(model, tab_id, "已取消保存"),
            @moui.Effect::none(),
          )
      }
    SaveAsDialogResult(tab_id, result) =>
      match result {
        // 另存为同样以保存面板的覆盖确认为准，写入后再把文档路径切到新位置。
        @services.Success(path) => start_write(model, tab_id, path, services)
        @services.Failure(error) =>
          (
            with_tab_status(
              model,
              tab_id,
              file_dialog_error("无法选择保存位置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (
            with_tab_status(model, tab_id, "已取消另存为"),
            @moui.Effect::none(),
          )
      }
    SaveChecked(tab_id, path, result) =>
      match tab_index_of_id(model, tab_id) {
        None => (model, @moui.Effect::none())
        Some(index) => {
          let tab = model.tabs[index]
          match result {
            @services.Success(disk) =>
              if disk_conflicts(tab, path, disk) {
                (
                  with_tab(model, {
                    ..tab,
                    disk_conflict: true,
                    status: "磁盘上的文件已被外部修改，未覆盖",
                  }),
                  @moui.Effect::none(),
                )
              } else {
                start_write(model, tab_id, path, services)
              }
            // 读不到磁盘内容（多为文件不存在）时无法比对，交给写入本身报告错误。
            @services.Failure(_) => start_write(model, tab_id, path, services)
            @services.Cancelled =>
              (
                with_tab_status(model, tab_id, "已取消保存"),
                @moui.Effect::none(),
              )
          }
        }
      }
    OverwriteFile => {
      let tab = model.active_tab()
      match tab.document_path {
        Some(path) => start_write(model, tab.id, path, services)
        None => (model, @moui.Effect::none())
      }
    }
    ReloadFile => {
      let tab = model.active_tab()
      match tab.document_path {
        Some(path) => {
          let effect = services
            .files()
            .read_text(path)
            .effect(map=result => FileReloaded(tab.id, path, result))
          (with_tab_status(model, tab.id, "正在重新载入…"), effect)
        }
        None => (model, @moui.Effect::none())
      }
    }
    FileReloaded(tab_id, path, result) =>
      match result {
        @services.Success(text) =>
          (reload_document_tab(model, tab_id, path, text), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_tab_status(
              model,
              tab_id,
              file_dialog_error("无法读取文件", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (
            with_tab_status(model, tab_id, "已取消读取"),
            @moui.Effect::none(),
          )
      }
    CommandClick(offset) =>
      match
        @editor.link_target_at(
          model.active_tab().session,
          @editor.select(offset, None),
        ) {
        Some(resolved) =>
          match @editor.wiki_target(resolved) {
            Some(name) => open_wiki_target(model, name, services)
            None =>
              (with_status(model, "链接：" + resolved), @moui.Effect::none())
          }
        None => (model, @moui.Effect::none())
      }
    FileWritten(tab_id, path, text, result) =>
      match result {
        @services.Success(_) =>
          (mark_document_saved(model, tab_id, path, text), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_tab_status(
              model,
              tab_id,
              file_dialog_error("保存失败", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (
            with_tab_status(model, tab_id, "已取消保存"),
            @moui.Effect::none(),
          )
      }
    _ => (apply_msg(model, msg, at_ms), @moui.Effect::none())
  }
}
