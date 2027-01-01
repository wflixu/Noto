///|
/// Noto Editor Adapter: the only Noto layer that imports the MoUI rich-text
/// Markdown engine. The MVP surface deliberately stays small: session +
/// selection + source commands + the controlled editor view.
pub using @richtext {
  type MarkdownDocumentSession,
  type MarkdownEditTransaction,
  type MarkdownEditorSelection,
  type MarkdownEditorCommand,
  type MarkdownEditHistory,
}

///|
/// 维基链接的宿主前缀：引擎不内置前缀，由 Noto 注入，`[[目标]]` 解析后统一走这一种链接形状。
pub const WIKI_SCHEME : String = "noto-wiki:"

///|
fn noto_palette() -> @richtext.MarkdownRichTextPalette {
  let base = @richtext.MarkdownRichTextPalette::light()
  {
    ..base,
    link: @core.Color::from_argb(0xFF864515),
    inline_code_background: @core.Color::from_argb(0xFFF1EBDF),
    code_background: @core.Color::from_argb(0xFFF1EBDF),
    code_language_text: @core.Color::from_argb(0xFF6C6254),
    quote_text: @core.Color::from_argb(0xFF494136),
    quote_background: @core.Color::from_argb(0xFFF3EDE3),
    quote_border: @core.Color::from_argb(0xFFC9BBA5),
    table_background: @core.Color::from_argb(0xFFFFFDF8),
    table_border: @core.Color::from_argb(0xFFE0D8CA),
    table_header_background: @core.Color::from_argb(0xFFF2ECDF),
    front_matter_background: @core.Color::from_argb(0xFFF1EBDF),
    front_matter_text: @core.Color::from_argb(0xFF6C6254),
  }
}

///|
pub fn new_session(source : String) -> @richtext.MarkdownDocumentSession {
  @richtext.MarkdownDocumentSession::new(source)
  .with_wiki_links(Some(@richtext.MarkdownWikiLinkOptions::new(WIKI_SCHEME)))
  .with_rich_text_palette(Some(noto_palette()))
}

///|
/// 返回选区（或光标）处的链接目标；维基链接已带 [`WIKI_SCHEME`] 前缀。
pub fn link_target_at(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
) -> String? {
  session.target_at(selection).link_target
}

///|
/// 把带前缀的链接目标还原成 `[[...]]` 里的原始目标；不是维基链接时返回 `None`。
pub fn wiki_target(resolved : String) -> String? {
  if resolved.has_prefix(WIKI_SCHEME) {
    let chars = resolved.to_array()
    Some(String::from_array(chars[WIKI_SCHEME.length():]))
  } else {
    None
  }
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
  history~ : @richtext.MarkdownEditHistory? = None,
  selection_before~ : @richtext.MarkdownEditorSelection? = None,
  at_ms~ : Int64 = 0,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  let next_selection : @richtext.MarkdownEditorSelection = {
    caret: transaction.caret,
    selection: transaction.selection,
  }
  let next_session = session.apply(transaction)
  match (history, selection_before) {
    (Some(history), Some(before)) =>
      record_history(
        history,
        transaction.previous_source,
        transaction.source,
        transaction_kind(transaction, before),
        before,
        next_selection,
        at_ms,
      )
    _ => ()
  }
  (next_session, next_selection)
}

///|
/// 撤销历史按整篇源码成对记录，引擎自己负责合并连续输入与校验过期条目。
pub fn new_history() -> @richtext.MarkdownEditHistory {
  @richtext.MarkdownEditHistory::new()
}

///|
/// 构造一次“键入”事务，供调用方（例如测试）模拟输入。
pub fn text_input_transaction(
  before : String,
  after : String,
  caret : Int32,
) -> @richtext.MarkdownEditTransaction {
  @richtext.MarkdownEditTransaction::from_sources(
    before,
    after,
    caret~,
    selection=None,
    reason=@richtext.TextInput,
  )
}

///|
fn record_history(
  history : @richtext.MarkdownEditHistory,
  before : String,
  after : String,
  kind : @richtext.MarkdownEditKind,
  selection_before : @richtext.MarkdownEditorSelection,
  selection_after : @richtext.MarkdownEditorSelection,
  at_ms : Int64,
) -> Unit {
  history.record(
    before~,
    after~,
    kind~,
    at_ms~,
    selection_before=Some(selection_before),
    selection_after=Some(selection_after),
  )
}

///|
/// 按事务形状与编辑前的光标判断这次输入能否并入连续输入组；其余一律按独立撤销步处理。
fn transaction_kind(
  transaction : @richtext.MarkdownEditTransaction,
  selection_before : @richtext.MarkdownEditorSelection,
) -> @richtext.MarkdownEditKind {
  let inserted = transaction.replacement.to_array().length()
  let removed = transaction.deleted.to_array().length()
  match transaction.reason {
    @richtext.TextInput =>
      if removed == 0 && inserted == 1 {
        @richtext.Insert
      } else if removed == 1 &&
        inserted == 0 &&
        selection_before.selection is None {
        if selection_before.caret == transaction.edit_range.end {
          @richtext.Backspace
        } else if selection_before.caret == transaction.edit_range.start {
          @richtext.ForwardDelete
        } else {
          @richtext.Other
        }
      } else {
        @richtext.Other
      }
    _ => @richtext.Other
  }
}

///|
fn apply_outcome(
  session : @richtext.MarkdownDocumentSession,
  current : String,
  outcome : @richtext.MarkdownEditOutcome,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  let next : @richtext.MarkdownEditorSelection = match outcome.selection {
    Some(selection) => selection
    None => { caret: outcome.caret, selection: None, }
  }
  let transaction = @richtext.MarkdownEditTransaction::from_sources(
    current,
    outcome.source,
    caret=next.caret,
    selection=next.selection,
    reason=@richtext.ReplaceEdit,
  )
  // 撤销 / 重做本身不再记录进历史。
  apply_transaction(session, transaction)
}

///|
pub fn undo(
  session : @richtext.MarkdownDocumentSession,
  history : @richtext.MarkdownEditHistory,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection)? {
  let current = session.source()
  match history.undo(source=current) {
    Some(outcome) => Some(apply_outcome(session, current, outcome))
    None => None
  }
}

///|
pub fn redo(
  session : @richtext.MarkdownDocumentSession,
  history : @richtext.MarkdownEditHistory,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection)? {
  let current = session.source()
  match history.redo(source=current) {
    Some(outcome) => Some(apply_outcome(session, current, outcome))
    None => None
  }
}

///|
fn after_result(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  before : String,
  result : @richtext.MarkdownEditorEditResult,
  history~ : @richtext.MarkdownEditHistory? = None,
  at_ms~ : Int64 = 0,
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
  apply_transaction(
    session,
    transaction,
    history~,
    selection_before=Some(selection),
    at_ms~,
  )
}

///|
pub fn apply_command(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  command : @richtext.MarkdownEditorCommand,
  history~ : @richtext.MarkdownEditHistory? = None,
  at_ms~ : Int64 = 0,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection) {
  let before = session.source()
  let result = @richtext.markdown_editor_apply_command_at(
    before,
    command,
    Some(selection),
  )
  let result = normalize_block_command_result(command, result)
  after_result(session, selection, before, result, history~, at_ms~)
}

///|
pub fn toggle_current_task(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  history~ : @richtext.MarkdownEditHistory? = None,
  at_ms~ : Int64 = 0,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection)? {
  let before = session.source()
  match @richtext.markdown_editor_toggle_current_task(before, selection) {
    Some(result) =>
      Some(after_result(session, selection, before, result, history~, at_ms~))
    None => None
  }
}

///|
pub fn toggle_task_at(
  session : @richtext.MarkdownDocumentSession,
  selection : @richtext.MarkdownEditorSelection,
  content_offset : Int32,
  history~ : @richtext.MarkdownEditHistory? = None,
  at_ms~ : Int64 = 0,
) -> (@richtext.MarkdownDocumentSession, @richtext.MarkdownEditorSelection)? {
  let before = session.source()
  match @richtext.markdown_editor_toggle_task_at(before, content_offset) {
    Some(result) =>
      Some(after_result(session, selection, before, result, history~, at_ms~))
    None => None
  }
}

///|
fn block_command_line_end(source : String, offset : Int32) -> Int32 {
  let chars = source.to_array()
  let mut end = if offset < 0 {
    0
  } else if offset > chars.length() {
    chars.length()
  } else {
    offset
  }
  while end < chars.length() && chars[end] != '\n' && chars[end] != '\r' {
    end = end + 1
  }
  end
}

///|
/// A block shortcut should leave the caret after the transformed content so
/// typing continues the heading/list/quote/code line instead of landing
/// before its Markdown marker or before existing text.
fn normalize_block_command_result(
  command : @richtext.MarkdownEditorCommand,
  result : @richtext.MarkdownEditorEditResult,
) -> @richtext.MarkdownEditorEditResult {
  match command {
    @richtext.Heading(_)
    | @richtext.Paragraph
    | @richtext.BulletList
    | @richtext.TaskList
    | @richtext.OrderedList
    | @richtext.Quote
    | @richtext.CodeBlock => {
      let caret = match result.selection {
        Some(range) => range.end
        None => block_command_line_end(result.source, result.caret)
      }
      { ..result, caret, selection: None, }
    }
    _ => result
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
  on_prefix_click~ : (Int32) -> Msg,
  on_command_click~ : (Int32) -> Msg,
  source_mode~ : Bool,
  base_dir~ : String? = None,
) -> @core.View[Msg] {
  let engine = @richtext.controlled_markdown_session_editor(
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
    base_dir~,
    corner_radius=0.0,
    source_mode~,
    on_selection_change=Some(on_selection_change),
    on_prefix_click=Some(on_prefix_click),
    on_command_click=Some(on_command_click),
    accepts_tab_input=true,
    visible_viewport_height=size.height,
    visible_overscan=320.0,
  )
  selection_controlled_editor(engine, selection, session, on_transaction)
}

///|
/// The engine node computes its caret from the controlled `selection` when it
/// paints and reports text-input state, but the runtime keeps its own
/// `TextControlStateContext` for keyboard and IME events. After an app-level
/// command changes the selection, that runtime control still holds the caret
/// from the previous interaction. Until MoUI offers a public way to write a
/// controlled selection back into a live control, this node makes the model
/// the source of truth for every event that reaches the engine: it inlines
/// the leaf engine node and injects the current controlled selection into the
/// event context before delegating. Composition is left untouched so IME
/// state stays owned by the control.
priv struct ControlledSelectionEditorNode[Msg] {
  engine : @core.View[Msg]
  session : @richtext.MarkdownDocumentSession
  selection : @richtext.MarkdownEditorSelection
  on_transaction : (@richtext.MarkdownEditTransaction) -> Msg
}

///|
fn sync_editor_event_context(
  ctx : @core.ViewEventContext,
  selection : @richtext.MarkdownEditorSelection,
) -> @core.ViewEventContext {
  match ctx.text_control.composition {
    Some(_) => ctx
    None =>
      {
        ..ctx,
        text_control: {
          ..ctx.text_control,
          caret: selection.caret,
          selection: selection.selection,
        },
      }
  }
}

///|
fn[Msg] selection_controlled_editor(
  engine : @core.View[Msg],
  selection : @richtext.MarkdownEditorSelection,
  session : @richtext.MarkdownDocumentSession,
  on_transaction : (@richtext.MarkdownEditTransaction) -> Msg,
) -> @core.View[Msg] {
  let node = ControlledSelectionEditorNode::{
    engine,
    session,
    selection,
    on_transaction,
  }
  @core.View::from_node(
    node,
    event=(node, ctx) => {
      node.engine.event(sync_editor_event_context(ctx, node.selection))
    },
    capture_event=(node, ctx) => {
      node.engine.capture_event(sync_editor_event_context(ctx, node.selection))
    },
    text_command=(node, ctx, intent, paste_text) => {
      node.engine.text_command_result(
        sync_editor_event_context(ctx, node.selection),
        intent,
        paste_text~,
      )
    },
    semantics_actions=node => {
      [
        @core.ViewSemanticsActionHandler::set_text((_ctx, next_source) => {
          @core.ViewSemanticsActionResult::message(
            (node.on_transaction)(
              @richtext.MarkdownEditTransaction::from_sources(
                node.session.source(),
                next_source,
                caret=next_source.to_array().length(),
                selection=None,
              ),
            ),
          )
        }),
      ]
    },
  )
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn identity(
  self,
) {
  self.engine.identity()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn declaration(
  self,
) {
  self.engine.declaration()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn layout(
  self,
  ctx,
) {
  self.engine.layout(ctx)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn paint(
  self,
  ctx,
) {
  self.engine.paint(ctx)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn text_input_state(
  self,
  ctx,
) {
  self.engine.text_input_state(ctx)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn semantics(
  self,
) {
  self.engine.semantics()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn focusable(
  self,
) {
  self.engine.accepts_focus()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn keyboard_policy(
  self,
) {
  self.engine.keyboard_policy()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn pointer_cursor(
  self,
) {
  self.engine.pointer_cursor()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn flex_weight(
  self,
) {
  self.engine.flex_weight()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn child_constraints(
  self,
  constraints,
) {
  self.engine.child_constraints(constraints)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn child_environment(
  self,
  environment,
) {
  self.engine.child_environment(environment)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn child_style(
  self,
  style,
) {
  self.engine.child_style(style)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn place_overlays(
  self,
  ctx,
) {
  self.engine.place_overlays(ctx)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn platform_views(
  self,
  ctx,
) {
  self.engine.platform_views(ctx)
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn drag_declaration(
  self,
) {
  self.engine.drag_declaration()
}

///|
impl[Msg] @core.ViewNode for ControlledSelectionEditorNode[Msg] with fn focus_trap(
  self,
) {
  self.engine.traps_focus()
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
