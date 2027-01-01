///|
pub(all) enum Msg {
  Edit(@editor.MarkdownEditTransaction)
  Select(Int32, @core.TextRange?)
  ApplyCommand(@editor.MarkdownEditorCommand)
  ToggleCurrentTask
  ToggleTaskAt(Int32)
  OpenFile
  SaveFile
  OpenDialogResult(@services.ServiceTaskResult[String])
  FileRead(String, @services.ServiceTaskResult[String])
  SaveDialogResult(@services.ServiceTaskResult[String])
  SaveChecked(String, @services.ServiceTaskResult[String])
  OverwriteFile
  ReloadFile
  FileWritten(String, String, @services.ServiceTaskResult[Unit])
}
