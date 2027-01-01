///|
/// 往返语料：未编辑区域（CRLF、Frontmatter、公式、Mermaid、HTML、任务列表）
/// 在单点编辑后必须逐字节保持不变；源码是唯一事实，不依赖 Markdown 重新序列化。
fn roundtrip_source() -> (String, String, String) {
  let prefix = "---\r\n" +
    "title: 往返\r\n" +
    "tags: [a, b]\r\n" +
    "---\r\n" +
    "\r\n" +
    "# 原始标题\r\n" +
    "\r\n"
  let target = "第一段正文。"
  let suffix = "\r\n" +
    "\r\n" +
    "$$E = mc^2$$\r\n" +
    "\r\n" +
    "```mermaid\r\n" +
    "flowchart LR\r\n" +
    "  A --> B\r\n" +
    "```\r\n" +
    "\r\n" +
    "<div class=\"note\">\r\n" +
    "原始 HTML\r\n" +
    "</div>\r\n" +
    "\r\n" +
    "- [ ] 待办\r\n" +
    "- [x] 已完成"
  (prefix, target, suffix)
}

///|
test "unmodified markdown round-trips byte for byte" {
  let (prefix, target, suffix) = roundtrip_source()
  let source = prefix + target + suffix
  let session = @richtext.MarkdownDocumentSession::new(source)
  assert_true(session.source() == source)
}

///|
test "typing inside a paragraph preserves CRLF and every untouched region" {
  let (prefix, target, suffix) = roundtrip_source()
  let source = prefix + target + suffix
  let session = @richtext.MarkdownDocumentSession::new(source)
  let start = prefix.to_array().length() + 1
  let expected = prefix + "第X一段正文。" + suffix
  let transaction = @richtext.MarkdownEditTransaction::from_edit(
    source,
    expected,
    start,
    deleted="",
    replacement="X",
    caret=start + 1,
    selection=None,
    reason=@richtext.TextInput,
  )
  let next = session.apply(transaction)
  assert_true(next.source() == expected)
  assert_true(next.source().has_prefix(prefix + "第X"))
  assert_true(next.source().has_suffix("已完成"))
}

///|
test "a heading command keeps surrounding bytes untouched" {
  let (prefix, target, suffix) = roundtrip_source()
  let source = prefix + target + suffix
  let session = @richtext.MarkdownDocumentSession::new(source)
  let offset = prefix.to_array().length() + 1
  let result = @richtext.markdown_editor_apply_command_at(
    source,
    @richtext.Heading(1),
    Some({ caret: offset, selection: None, }),
  )
  let expected = prefix + "# " + target + suffix
  assert_true(result.source == expected)
  let transaction = @richtext.MarkdownEditTransaction::from_edit_result(
    source,
    result,
    reason=@richtext.CommandEdit,
  )
  let next = session.apply(transaction)
  assert_true(next.source() == expected)
}
