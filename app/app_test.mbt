///|
test "selecting a caret updates the editor selection" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.Select(1, None),
  )
  inspect(model.caret(), content="1")
}

///|
test "heading shortcut marks a paragraph and toggles it back" {
  let heading = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  assert_true(heading.source().contains("# "))
  assert_true(heading.source().contains("正文"))
  let paragraph = @app.update(heading, @app.ApplyCommand(@editor.heading(1)))
  inspect(paragraph.source(), content="正文")
}

///|
test "task list shortcut marks a paragraph as a checklist item" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.task_list()),
  )
  assert_true(model.source().contains("- [ ]"))
  assert_true(model.source().contains("正文"))
}

///|
test "code block shortcut marks a paragraph as a fenced block" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.code_block()),
  )
  assert_true(model.source().contains("```"))
  assert_true(model.source().contains("正文"))
}

///|
test "the task toggle flips the current checklist item in source" {
  let model = @app.update(
    @app.Model::from_markdown("- [ ] 待办"),
    @app.Select(7, None),
  )
  let toggled = @app.update(model, @app.ToggleCurrentTask)
  assert_true(toggled.source().contains("[x]"))
  let restored = @app.update(toggled, @app.ToggleCurrentTask)
  assert_true(restored.source().contains("[ ]"))
}

///|
test "bold shortcut wraps selected text and toggles back" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.Select(2, Some(@core.TextRange::new(start=0, end=2))),
  )
  let bold = @app.update(model, @app.ApplyCommand(@editor.bold()))
  inspect(bold.source(), content="**正文**")
  let plain = @app.update(bold, @app.ApplyCommand(@editor.bold()))
  inspect(plain.source(), content="正文")
}

///|
test "italic and inline code shortcuts use standard Markdown markers" {
  let italic_model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.Select(2, Some(@core.TextRange::new(start=0, end=2))),
  )
  let italic = @app.update(italic_model, @app.ApplyCommand(@editor.italic()))
  inspect(italic.source(), content="*正文*")
  let code_model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.Select(2, Some(@core.TextRange::new(start=0, end=2))),
  )
  let code = @app.update(code_model, @app.ApplyCommand(@editor.inline_code()))
  inspect(code.source(), content="`正文`")
}

///|
test "the editor program registers the MVP shortcuts" {
  let commands = @app.program().runtime_commands(
    @app.Model::from_markdown("正文"),
  )
  let shortcuts = commands.map(command => command.command().shortcut_label())
  for
    expected in [
      "Alt+Meta+1", "Alt+Meta+2", "Alt+Meta+3", "Alt+Meta+4", "Alt+Meta+5", "Alt+Meta+6",
      "Alt+Meta+7", "Alt+Meta+8", "Alt+Meta+9", "Meta+b", "Meta+i", "Meta+e", "Meta+l",
      "Shift+Meta+x", "Shift+Meta+i", "Meta+Enter",
    ] {
    assert_true(shortcuts.contains(expected))
  }
}

///|
test "the 4/5/6 block shortcuts match task, bullet, and ordered lists" {
  let commands = @app.program().runtime_commands(
    @app.Model::from_markdown("正文"),
  )
  let expected = [
    ("Alt+Meta+4", "待办清单"),
    ("Alt+Meta+5", "无序列表"),
    ("Alt+Meta+6", "有序列表"),
  ]
  for item in expected {
    let (shortcut, label) = item
    let mut found = false
    for command in commands {
      if command.command().shortcut_label() == shortcut &&
        command.command().label == label {
        found = true
      }
    }
    assert_true(found)
  }
}
