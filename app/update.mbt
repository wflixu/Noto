///|
fn with_active_status(model : Model, status : String) -> Model {
  let tab = model.active_tab()
  with_active_tab(model, { ..tab, status, })
}

///|
/// Close the tab at `index`. The last tab never closes; a dirty tab is kept
/// so no unsaved edit can disappear without an explicit save.
fn close_tab(model : Model, index : Int32) -> Model {
  if index < 0 || index >= model.tabs.length() {
    return model
  }
  if model.tabs.length() <= 1 {
    return with_active_status(model, "至少保留一个标签页")
  }
  let closing = model.tabs[index]
  if tab_dirty(closing) {
    return with_active_status(
      model,
      "无法关闭 " +
      tab_label(closing) +
      "：有未保存的修改，请先保存",
    )
  }
  let tabs : Array[DocumentTab] = []
  let mut cursor = 0
  while cursor < model.tabs.length() {
    if cursor != index {
      tabs.push(model.tabs[cursor])
    }
    cursor = cursor + 1
  }
  let mut active = model.active_tab
  if index < active {
    active = active - 1
  } else if index == active && index >= tabs.length() {
    active = tabs.length() - 1
  }
  { ..model, tabs, active_tab: active, }
}

///|
/// 编辑器相关的消息：事务、命令、撤销重做与视图开关。
/// `at_ms` 只用于撤销历史的连续输入合并窗口。
fn apply_msg(model : Model, msg : Msg, at_ms : Int64) -> Model {
  let tab = model.active_tab()
  match msg {
    Edit(transaction) => {
      let (session, selection) = @editor.apply_transaction(
        tab.session,
        transaction,
        history=Some(tab.history),
        selection_before=Some(tab.selection),
        at_ms~,
      )
      with_active_tab(model, { ..tab, session, selection, })
    }
    Select(caret, selection) =>
      with_active_tab(model, {
        ..tab,
        selection: @editor.select(caret, selection),
      })
    ApplyCommand(command) => {
      let (session, selection) = @editor.apply_command(
        tab.session,
        tab.selection,
        command,
        history=Some(tab.history),
        at_ms~,
      )
      with_active_tab(model, { ..tab, session, selection, })
    }
    ToggleCurrentTask =>
      match
        @editor.toggle_current_task(
          tab.session,
          tab.selection,
          history=Some(tab.history),
          at_ms~,
        ) {
        Some((session, selection)) =>
          with_active_tab(model, { ..tab, session, selection, })
        None => model
      }
    ToggleTaskAt(offset) =>
      match
        @editor.toggle_task_at(
          tab.session,
          tab.selection,
          offset,
          history=Some(tab.history),
          at_ms~,
        ) {
        Some((session, selection)) =>
          with_active_tab(model, { ..tab, session, selection, })
        None => model
      }
    ToggleSourceMode =>
      with_active_tab(model, { ..tab, source_mode: !tab.source_mode, })
    SetSourceMode(enabled) =>
      with_active_tab(model, { ..tab, source_mode: enabled, })
    ToggleSidebar => { ..model, sidebar_visible: !model.sidebar_visible, }
    ToggleInspector => { ..model, inspector_visible: !model.inspector_visible, }
    ShowDocumentInspector =>
      { ..model, inspector_visible: true, inspector_tab: DocumentTab, }
    ShowGraphInspector =>
      { ..model, inspector_visible: true, inspector_tab: GraphTab, }
    Undo =>
      match @editor.undo(tab.session, tab.history) {
        Some((session, selection)) =>
          with_active_tab(model, { ..tab, session, selection, })
        None => model
      }
    Redo =>
      match @editor.redo(tab.session, tab.history) {
        Some((session, selection)) =>
          with_active_tab(model, { ..tab, session, selection, })
        None => model
      }
    SelectTab(index) =>
      if index >= 0 && index < model.tabs.length() {
        { ..model, active_tab: index, }
      } else {
        model
      }
    CloseTab(index) => close_tab(model, index)
    NewFile => append_blank_tab(model)
    OpenFile
    | SaveFile
    | SaveAsFile
    | PickVaultFolder
    | OpenVaultFile(_)
    | ToggleVaultFolder(_)
    | OpenTreeMenu(_, _, _, _)
    | CloseTreeMenu
    | CopyTreeRelativePath
    | CopyTreeAbsolutePath
    | RequestDeleteTreeItem
    | CancelDeleteTreeItem
    | ConfirmDeleteTreeItem
    | TreePathCopied(_, _)
    | TreeItemDeleted(_, _, _)
    | VaultRestored(_)
    | VaultRootSaved(_)
    | VaultNoteCreated(_, _)
    | DirectoryPicked(_)
    | VaultListed(_, _)
    | VaultFolderListed(_, _)
    | OpenDialogResult(_)
    | FileRead(_, _)
    | SaveDialogResult(_, _)
    | SaveAsDialogResult(_, _)
    | SaveChecked(_, _, _)
    | OverwriteFile
    | ReloadFile
    | FileReloaded(_, _, _)
    | CommandClick(_)
    | FileWritten(_, _, _, _) => model
  }
}

///|
/// 纯函数入口：固定时间戳，供测试与没有时钟的环境使用。
pub fn update(model : Model, msg : Msg) -> Model {
  apply_msg(model, msg, 0)
}
