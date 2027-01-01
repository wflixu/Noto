///|
/// 编辑器相关的消息：事务、命令、撤销重做与视图开关。
/// `at_ms` 只用于撤销历史的连续输入合并窗口。
fn apply_msg(model : Model, msg : Msg, at_ms : Int64) -> Model {
  match msg {
    Edit(transaction) => {
      let (session, selection) = @editor.apply_transaction(
        model.session,
        transaction,
        history=Some(model.history),
        selection_before=Some(model.selection),
        at_ms~,
      )
      { ..model, session, selection, }
    }
    Select(caret, selection) =>
      { ..model, selection: @editor.select(caret, selection), }
    ApplyCommand(command) => {
      let (session, selection) = @editor.apply_command(
        model.session,
        model.selection,
        command,
        history=Some(model.history),
        at_ms~,
      )
      { ..model, session, selection, }
    }
    ToggleCurrentTask =>
      match
        @editor.toggle_current_task(
          model.session,
          model.selection,
          history=Some(model.history),
          at_ms~,
        ) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    ToggleTaskAt(offset) =>
      match
        @editor.toggle_task_at(
          model.session,
          model.selection,
          offset,
          history=Some(model.history),
          at_ms~,
        ) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    ToggleSourceMode => { ..model, source_mode: !model.source_mode, }
    SetSourceMode(enabled) => { ..model, source_mode: enabled, }
    ToggleSidebar => { ..model, sidebar_visible: !model.sidebar_visible, }
    ToggleInspector => { ..model, inspector_visible: !model.inspector_visible, }
    ShowDocumentInspector =>
      { ..model, inspector_visible: true, inspector_tab: DocumentTab, }
    ShowGraphInspector =>
      { ..model, inspector_visible: true, inspector_tab: GraphTab, }
    Undo =>
      match @editor.undo(model.session, model.history) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    Redo =>
      match @editor.redo(model.session, model.history) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    NewFile =>
      if model.dirty() {
        with_status(model, "有未保存的修改，请先保存")
      } else {
        new_document(model)
      }
    OpenFile
    | SaveFile
    | SaveAsFile
    | PickVaultFolder
    | OpenVaultFile(_)
    | ToggleVaultFolder(_)
    | DirectoryPicked(_)
    | VaultListed(_, _)
    | VaultFolderListed(_, _)
    | OpenDialogResult(_)
    | FileRead(_, _)
    | SaveDialogResult(_)
    | SaveAsDialogResult(_)
    | SaveChecked(_, _)
    | OverwriteFile
    | ReloadFile
    | CommandClick(_)
    | FileWritten(_, _, _) => model
  }
}

///|
/// 纯函数入口：固定时间戳，供测试与没有时钟的环境使用。
pub fn update(model : Model, msg : Msg) -> Model {
  apply_msg(model, msg, 0)
}
