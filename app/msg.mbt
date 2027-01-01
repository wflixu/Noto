///|
pub(all) enum Msg {
  Edit(@editor.MarkdownEditTransaction)
  Select(Int32, @core.TextRange?)
  ApplyCommand(@editor.MarkdownEditorCommand)
  ToggleCurrentTask
}
