///|
pub(all) enum Msg {
  Edit(@editor.MarkdownEditTransaction)
  Select(Int32, @core.TextRange?)
  ApplyCommand(@editor.MarkdownEditorCommand)
  ToggleCurrentTask
  ToggleTaskAt(Int32)
  ToggleSourceMode
  SetSourceMode(Bool)
  ToggleSidebar
  ToggleInspector
  ShowDocumentInspector
  ShowGraphInspector
  CommandClick(Int32)
  Undo
  Redo
  NewFile
  OpenFile
  SaveFile
  SaveAsFile
  OpenDialogResult(@services.ServiceTaskResult[String])
  FileRead(String, @services.ServiceTaskResult[String])
  SaveDialogResult(@services.ServiceTaskResult[String])
  SaveAsDialogResult(@services.ServiceTaskResult[String])
  SaveChecked(String, @services.ServiceTaskResult[String])
  OverwriteFile
  ReloadFile
  FileWritten(String, String, @services.ServiceTaskResult[Unit])
}
