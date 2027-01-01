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
  SelectTab(Int32)
  CloseTab(Int32)
  NewFile
  OpenFile
  SaveFile
  SaveAsFile
  PickVaultFolder
  OpenVaultFile(String)
  ToggleVaultFolder(String)
  OpenTreeMenu(String, String, Bool, @core.Point)
  CloseTreeMenu
  CopyTreeRelativePath
  CopyTreeAbsolutePath
  RequestDeleteTreeItem
  CancelDeleteTreeItem
  ConfirmDeleteTreeItem
  TreePathCopied(String, @services.ServiceTaskResult[Unit])
  TreeItemDeleted(String, Bool, @services.ServiceTaskResult[Unit])
  VaultRestored(@services.ServiceTaskResult[String?])
  VaultRootSaved(@services.ServiceTaskResult[Unit])
  VaultNoteCreated(String, @services.ServiceTaskResult[Unit])
  DirectoryPicked(@services.ServiceTaskResult[String])
  VaultListed(
    String,
    @services.ServiceTaskResult[Array[@services.DirectoryEntry]],
  )
  VaultFolderListed(
    String,
    @services.ServiceTaskResult[Array[@services.DirectoryEntry]],
  )
  OpenDialogResult(@services.ServiceTaskResult[String])
  FileRead(String, @services.ServiceTaskResult[String])
  SaveDialogResult(Int32, @services.ServiceTaskResult[String])
  SaveAsDialogResult(Int32, @services.ServiceTaskResult[String])
  SaveChecked(Int32, String, @services.ServiceTaskResult[String])
  OverwriteFile
  ReloadFile
  FileReloaded(Int32, String, @services.ServiceTaskResult[String])
  FileWritten(Int32, String, String, @services.ServiceTaskResult[Unit])
}
