///|
/// Noto Editor Adapter: the only Noto layer that imports the MoUI rich-text
/// Markdown engine. The MVP surface deliberately stays small: session +
/// selection + source commands + the controlled editor view.
pub using @richtext {
  type MarkdownDocumentSession,
  type MarkdownEditTransaction,
  type MarkdownEditorSelection,
  type MarkdownEditorCommand,
}

///|
pub fn new_session(source : String) -> @richtext.MarkdownDocumentSession {
  @richtext.MarkdownDocumentSession::new(source)
}

///|
pub fn source(session : @richtext.MarkdownDocumentSession) -> String {
  session.source()
}

///|
pub fn select(
  caret : Int32,
  range : @core.TextRange?,
) -> @richtext.MarkdownEditorSelection {
  { caret, selection: range, }
}

///|
pub fn apply_transaction(
  session : @richtext.MarkdownDocumentSession,
  transaction : @richtext.MarkdownEditTransaction,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  (
    session.apply(transaction),
    { caret: transaction.caret, selection: transaction.selection, },
  )
}

///|
fn after_result(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  before : String,
  result : @richtext.MarkdownEditorEditResult,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  if result.source == before &&
    result.caret == selection.caret &&
    result.selection == selection.selection {
    return (session, selection)
  }
  let transaction = @richtext.MarkdownEditTransaction::from_edit_result(
    before,
    result,
    reason=@richtext.CommandEdit,
  )
  apply_transaction(session, transaction)
}

///|
pub fn apply_command(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  command : @richtext.MarkdownEditorCommand,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  let before = session.source()
  let result = @richtext.markdown_editor_apply_command_at(
    before,
    command,
    Some(selection),
  )
  after_result(session, selection, before, result)
}

///|
pub fn toggle_current_task(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection)? {
  let before = session.source()
  match @richtext.markdown_editor_toggle_current_task(before, selection) {
    Some(result) => Some(after_result(session, selection, before, result))
    None => None
  }
}

///|
pub fn heading(level : Int32) -> @richtext.MarkdownEditorCommand {
  @richtext.Heading(level)
}

///|
pub fn code_block() -> @richtext.MarkdownEditorCommand {
  @richtext.CodeBlock
}

///|
pub fn task_list() -> @richtext.MarkdownEditorCommand {
  @richtext.TaskList
}

///|
pub fn[Msg] editor_view(
  session~ : @richtext.MarkdownDocumentSession,
  selection~ : @richtext.MarkdownEditorSelection,
  on_transaction~ : (@richtext.MarkdownEditTransaction) -> Msg,
  on_selection_change~ : (Int32, @core.TextRange?) -> Msg,
  placeholder~ : String,
  size~ : @core.Size,
  font~ : @core.FontSpec,
  foreground~ : @core.Color,
  placeholder_color~ : @core.Color,
  background~ : @core.Brush,
  cursor_color~ : @core.Color,
) -> @core.View[Msg] {
  @richtext.controlled_markdown_session_editor(
    session~,
    selection~,
    on_transaction~,
    placeholder~,
    size~,
    font~,
    foreground~,
    placeholder_color~,
    background~,
    border=None,
    focused_border=None,
    cursor_color~,
    corner_radius=0.0,
    on_selection_change=Some(on_selection_change),
    accepts_tab_input=true,
    visible_viewport_height=size.height,
    visible_overscan=320.0,
  )
}

///|
pub fn selection_caret(selection : @richtext.MarkdownEditorSelection) -> Int32 {
  selection.caret
}

///|
pub fn bold() -> @richtext.MarkdownEditorCommand {
  @richtext.Bold
}

///|
pub fn italic() -> @richtext.MarkdownEditorCommand {
  @richtext.Italic
}

///|
pub fn inline_code() -> @richtext.MarkdownEditorCommand {
  @richtext.Code
}

///|
pub fn strikethrough() -> @richtext.MarkdownEditorCommand {
  @richtext.Strikethrough
}

///|
pub fn link() -> @richtext.MarkdownEditorCommand {
  @richtext.Link
}

///|
pub fn image() -> @richtext.MarkdownEditorCommand {
  @richtext.Image
}

///|
pub fn bullet_list() -> @richtext.MarkdownEditorCommand {
  @richtext.BulletList
}

///|
pub fn ordered_list() -> @richtext.MarkdownEditorCommand {
  @richtext.OrderedList
}

///|
pub fn quote() -> @richtext.MarkdownEditorCommand {
  @richtext.Quote
}

///|
pub fn table() -> @richtext.MarkdownEditorCommand {
  @richtext.Table
}

///|
pub fn set_image_metrics_reader(reader : (String) -> Bytes?) -> Unit {
  @richtext.markdown_set_image_metrics_reader(reader)
}
