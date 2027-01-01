///|
pub fn update(model : Model, msg : Msg) -> Model {
  match msg {
    Edit(transaction) => {
      let (session, selection) = @editor.apply_transaction(
        model.session,
        transaction,
      )
      { session, selection, }
    }
    Select(caret, selection) =>
      { session: model.session, selection: @editor.select(caret, selection), }
    ApplyCommand(command) => {
      let (session, selection) = @editor.apply_command(
        model.session,
        model.selection,
        command,
      )
      { session, selection, }
    }
    ToggleCurrentTask =>
      match @editor.toggle_current_task(model.session, model.selection) {
        Some((session, selection)) => { session, selection, }
        None => model
      }
  }
}
