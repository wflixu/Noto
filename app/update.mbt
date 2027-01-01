///|
pub fn update(model : Model, msg : Msg) -> Model {
  match msg {
    Edit(transaction) => {
      let (session, selection) = @editor.apply_transaction(
        model.session,
        transaction,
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
      )
      { ..model, session, selection, }
    }
    ToggleCurrentTask =>
      match @editor.toggle_current_task(model.session, model.selection) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    ToggleTaskAt(offset) =>
      match @editor.toggle_task_at(model.session, model.selection, offset) {
        Some((session, selection)) => { ..model, session, selection, }
        None => model
      }
    OpenFile
    | SaveFile
    | OpenDialogResult(_)
    | FileRead(_, _)
    | SaveDialogResult(_)
    | SaveChecked(_, _)
    | OverwriteFile
    | ReloadFile
    | FileWritten(_, _, _) => model
  }
}
