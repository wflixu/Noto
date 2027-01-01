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
      "Shift+Meta+X", "Shift+Meta+I", "Meta+Enter", "Meta+o", "Meta+s", "Meta+n",
      "Shift+Meta+S",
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

///|
test "opening a file replaces the document and clears the dirty state" {
  let fake = @services.FakeAppServices::new()
  let model = @app.update(
    @app.Model::from_markdown("旧内容"),
    @app.Select(2, None),
  )
  let (opened, _) = @app.update_with_services(
    model,
    @app.FileRead("/tmp/notes/demo.md", @services.Success("# 新标题")),
    fake.services(),
  )
  inspect(opened.source(), content="# 新标题")
  inspect(opened.dirty(), content="false")
  inspect(opened.document_label(), content="demo.md")
  inspect(opened.caret(), content="0")
}

///|
test "a completed save marks the document clean" {
  let fake = @services.FakeAppServices::new()
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  inspect(edited.dirty(), content="true")
  let saved_text = edited.source()
  let (saved, _) = @app.update_with_services(
    edited,
    @app.FileWritten("/tmp/demo.md", saved_text, @services.Success(())),
    fake.services(),
  )
  inspect(saved.dirty(), content="false")
  inspect(saved.document_label(), content="demo.md")
}

///|
test "opening a file is blocked while there are unsaved changes" {
  let fake = @services.FakeAppServices::new()
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let (next, _) = @app.update_with_services(
    edited,
    @app.OpenFile,
    fake.services(),
  )
  assert_true(next.status_line().contains("请先保存"))
  assert_true(next.dirty())
}

///|
test "a new document starts empty, clean, and without old history" {
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let undone = @app.update(edited, @app.Undo)
  assert_true(!undone.dirty())
  let fresh = @app.update(undone, @app.NewFile)
  inspect(fresh.source(), content="")
  inspect(fresh.dirty(), content="false")
  inspect(fresh.document_label(), content="未命名")
  assert_true(fresh.status_line().contains("新建文档"))
  let redone = @app.update(fresh, @app.Redo)
  inspect(redone.source(), content="")
  let undone_fresh = @app.update(fresh, @app.Undo)
  inspect(undone_fresh.source(), content="")
}

///|
test "creating a new document is blocked while there are unsaved changes" {
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let next = @app.update(edited, @app.NewFile)
  assert_true(next.source() == edited.source())
  assert_true(next.status_line().contains("请先保存"))
  assert_true(next.dirty())
}

///|
test "an untitled document writes to the path chosen in the save dialog" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (next, _) = @app.update_with_services(
    model,
    @app.SaveDialogResult(@services.Success("/tmp/notes/new.md")),
    fake.services(),
  )
  assert_true(next.status_line().contains("正在保存"))
  let (saved, _) = @app.update_with_services(
    next,
    @app.FileWritten("/tmp/notes/new.md", "正文", @services.Success(())),
    fake.services(),
  )
  inspect(saved.document_label(), content="new.md")
  inspect(saved.dirty(), content="false")
}

///|
test "save as writes to the chosen path and adopts it as the document path" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "正文")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (choosing, _) = @app.update_with_services(
    edited,
    @app.SaveAsFile,
    fake.services(),
  )
  assert_true(choosing.status_line().contains("正在选择保存位置"))
  let (writing, _) = @app.update_with_services(
    choosing,
    @app.SaveAsDialogResult(@services.Success("/tmp/notes/copy.md")),
    fake.services(),
  )
  assert_true(writing.status_line().contains("正在保存"))
  let (saved, _) = @app.update_with_services(
    writing,
    @app.FileWritten(
      "/tmp/notes/copy.md",
      writing.source(),
      @services.Success(()),
    ),
    fake.services(),
  )
  inspect(saved.document_label(), content="copy.md")
  inspect(saved.dirty(), content="false")
  inspect(saved.source(), content="# 正文")
}

///|
test "block shortcuts leave the caret at the end of the transformed line" {
  let cases = [
    (@editor.heading(1), "正文", "# 正文", 4),
    (@editor.task_list(), "正文", "- [ ] 正文", 8),
    (@editor.bullet_list(), "正文", "- 正文", 4),
    (@editor.ordered_list(), "正文", "1. 正文", 5),
    (@editor.quote(), "正文", "> 正文", 4),
    (@editor.code_block(), "正文", "```\n正文\n```", 6),
  ]
  for item in cases {
    let (command, source, expected_source, expected_caret) = item
    let model = @app.update(
      @app.Model::from_markdown(source),
      @app.Select(0, None),
    )
    let next = @app.update(model, @app.ApplyCommand(command))
    assert_true(next.source() == expected_source)
    assert_true(next.caret() == expected_caret)
  }
}

///|
test "clicking a checklist checkbox toggles it from the checkbox offset" {
  let model = @app.Model::from_markdown("- [ ] 待办")
  let checked = @app.update(model, @app.ToggleTaskAt(6))
  inspect(checked.source(), content="- [x] 待办")
  let unchecked = @app.update(checked, @app.ToggleTaskAt(6))
  inspect(unchecked.source(), content="- [ ] 待办")
}

///|
test "clicking a non-task prefix keeps the source unchanged" {
  let model = @app.Model::from_markdown("- 列表")
  let next = @app.update(model, @app.ToggleTaskAt(2))
  inspect(next.source(), content="- 列表")
}

///|
fn loaded_model(
  fake : @services.FakeAppServices,
  path : String,
  text : String,
) -> @app.Model {
  let (model, _) = @app.update_with_services(
    @app.Model::from_markdown(""),
    @app.FileRead(path, @services.Success(text)),
    fake.services(),
  )
  model
}

///|
test "saving an opened document checks the disk before writing" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "正文")
  let (next, _) = @app.update_with_services(
    model,
    @app.SaveFile,
    fake.services(),
  )
  assert_true(next.status_line().contains("正在检查磁盘"))
  assert_true(!next.has_conflict())
}

///|
test "saving is blocked when the file changed on disk" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "磁盘旧内容")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (next, _) = @app.update_with_services(
    edited,
    @app.SaveChecked("/tmp/notes/demo.md", @services.Success("外部新内容")),
    fake.services(),
  )
  assert_true(next.has_conflict())
  assert_true(next.source() == edited.source())
  assert_true(next.status_line().contains("外部修改"))
}

///|
test "saving proceeds when the disk still matches the saved baseline" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "正文")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (next, _) = @app.update_with_services(
    edited,
    @app.SaveChecked("/tmp/notes/demo.md", @services.Success("正文")),
    fake.services(),
  )
  assert_true(!next.has_conflict())
  assert_true(next.status_line().contains("正在保存"))
}

///|
test "saving to another path that already has content is treated as a conflict" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("新文档")
  let (next, _) = @app.update_with_services(
    model,
    @app.SaveChecked(
      "/tmp/notes/existing.md",
      @services.Success("已有内容"),
    ),
    fake.services(),
  )
  assert_true(next.has_conflict())
  assert_true(next.source() == "新文档")
}

///|
test "overwrite saves after a conflict and clears the conflict flag" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "磁盘旧内容")
  let (conflicted, _) = @app.update_with_services(
    model,
    @app.SaveChecked("/tmp/notes/demo.md", @services.Success("外部新内容")),
    fake.services(),
  )
  assert_true(conflicted.has_conflict())
  let (next, _) = @app.update_with_services(
    conflicted,
    @app.OverwriteFile,
    fake.services(),
  )
  assert_true(!next.has_conflict())
  assert_true(next.status_line().contains("正在保存"))
}

///|
test "reloading replaces local edits with the disk version" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "磁盘旧内容")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (conflicted, _) = @app.update_with_services(
    edited,
    @app.SaveChecked("/tmp/notes/demo.md", @services.Success("外部新内容")),
    fake.services(),
  )
  let (next, _) = @app.update_with_services(
    conflicted,
    @app.FileRead("/tmp/notes/demo.md", @services.Success("外部新内容")),
    fake.services(),
  )
  inspect(next.source(), content="外部新内容")
  inspect(next.dirty(), content="false")
  assert_true(!next.has_conflict())
}

///|
test "source mode toggles on and off" {
  let model = @app.Model::from_markdown("正文")
  let on = @app.update(model, @app.ToggleSourceMode)
  assert_true(on.in_source_mode())
  let off = @app.update(on, @app.ToggleSourceMode)
  assert_true(!off.in_source_mode())
}

///|
test "wiki links resolve through the noto scheme" {
  let session = @editor.new_session("见 [[笔记]]")
  let resolved = @editor.link_target_at(session, @editor.select(4, None))
  assert_true(resolved == Some("noto-wiki:笔记"))
  assert_true(@editor.wiki_target("noto-wiki:笔记") == Some("笔记"))
  assert_true(@editor.wiki_target("https://example.com") == None)
}

///|
test "command click opens the linked note next to the current document" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "见 [[笔记]]")
  let (next, _) = @app.update_with_services(
    model,
    @app.CommandClick(4),
    fake.services(),
  )
  assert_true(next.status_line().contains("正在打开"))
  assert_true(next.status_line().contains("笔记"))
}

///|
test "command click is blocked while there are unsaved changes" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "见 [[笔记]]")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (next, _) = @app.update_with_services(
    edited,
    @app.CommandClick(6),
    fake.services(),
  )
  assert_true(next.status_line().contains("请先保存"))
}

///|
test "undo and redo restore a block command" {
  let model = @app.Model::from_markdown("正文")
  let heading = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  inspect(heading.source(), content="# 正文")
  let undone = @app.update(heading, @app.Undo)
  inspect(undone.source(), content="正文")
  let redone = @app.update(undone, @app.Redo)
  inspect(redone.source(), content="# 正文")
}

///|
test "undo restores typed text and the caret before it" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.Select(2, None),
  )
  let typed = @app.update(
    model,
    @app.Edit(@editor.text_input_transaction("正文", "正文a", 3)),
  )
  inspect(typed.source(), content="正文a")
  let undone = @app.update(typed, @app.Undo)
  inspect(undone.source(), content="正文")
  inspect(undone.caret(), content="2")
}

///|
test "consecutive typing merges into one undo step" {
  let model = @app.Model::from_markdown("")
  let first = @app.update(
    model,
    @app.Edit(@editor.text_input_transaction("", "a", 1)),
  )
  let second = @app.update(
    first,
    @app.Edit(@editor.text_input_transaction("a", "ab", 2)),
  )
  inspect(second.source(), content="ab")
  let undone = @app.update(second, @app.Undo)
  inspect(undone.source(), content="")
}

///|
test "a new edit clears the redo stack" {
  let model = @app.Model::from_markdown("正文")
  let heading = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let undone = @app.update(heading, @app.Undo)
  let edited = @app.update(undone, @app.ApplyCommand(@editor.quote()))
  let redone = @app.update(edited, @app.Redo)
  inspect(redone.source(), content=edited.source())
}

///|
test "undo does nothing without history" {
  let model = @app.Model::from_markdown("正文")
  inspect(@app.update(model, @app.Undo).source(), content="正文")
}

///|
test "loading a document resets the undo history" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "正文")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (reloaded, _) = @app.update_with_services(
    edited,
    @app.FileRead("/tmp/notes/demo.md", @services.Success("磁盘内容")),
    fake.services(),
  )
  let undone = @app.update(reloaded, @app.Undo)
  inspect(undone.source(), content="磁盘内容")
}

///|
test "sidebar and inspector visibility toggle independently" {
  let model = @app.Model::from_markdown("正文")
  assert_true(model.sidebar_visible())
  assert_true(model.inspector_visible())
  let no_sidebar = @app.update(model, @app.ToggleSidebar)
  assert_true(!no_sidebar.sidebar_visible())
  assert_true(no_sidebar.inspector_visible())
  let no_panels = @app.update(no_sidebar, @app.ToggleInspector)
  assert_true(!no_panels.sidebar_visible())
  assert_true(!no_panels.inspector_visible())
  let restored = @app.update(no_panels, @app.ToggleSidebar)
  assert_true(restored.sidebar_visible())
}

///|
test "inspector switches between document and graph tabs" {
  let model = @app.Model::from_markdown("正文")
  assert_true(!model.showing_graph())
  let graph = @app.update(model, @app.ShowGraphInspector)
  assert_true(graph.showing_graph())
  assert_true(graph.inspector_visible())
  let hidden = @app.update(graph, @app.ToggleInspector)
  assert_true(!hidden.inspector_visible())
  assert_true(hidden.showing_graph())
  let shown = @app.update(hidden, @app.ShowGraphInspector)
  assert_true(shown.inspector_visible())
  let doc = @app.update(shown, @app.ShowDocumentInspector)
  assert_true(!doc.showing_graph())
  assert_true(doc.inspector_visible())
}

///|
test "setting an explicit source mode is idempotent" {
  let model = @app.Model::from_markdown("正文")
  let source = @app.update(model, @app.SetSourceMode(true))
  assert_true(source.in_source_mode())
  let still_source = @app.update(source, @app.SetSourceMode(true))
  assert_true(still_source.in_source_mode())
  let rendered = @app.update(still_source, @app.SetSourceMode(false))
  assert_true(!rendered.in_source_mode())
}

///|
test "a new document keeps the shell layout preferences" {
  let model = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ToggleSidebar,
  )
  let hidden_inspector = @app.update(model, @app.ToggleInspector)
  let graph = @app.update(hidden_inspector, @app.ShowGraphInspector)
  assert_true(!graph.sidebar_visible())
  assert_true(graph.inspector_visible())
  assert_true(graph.showing_graph())
  let fresh = @app.update(graph, @app.NewFile)
  assert_true(fresh.source() == "")
  assert_true(!fresh.sidebar_visible())
  assert_true(fresh.inspector_visible())
  assert_true(fresh.showing_graph())
}

///|
fn vault_entries() -> Array[@services.DirectoryEntry] {
  [
    { name: "开发", path: "/vault/开发", is_directory: true, },
    { name: "阅读", path: "/vault/阅读", is_directory: true, },
    { name: "首页.md", path: "/vault/首页.md", is_directory: false, },
    { name: "图片.PNG", path: "/vault/图片.PNG", is_directory: false, },
  ]
}

///|
test "picking a vault folder lists its markdown entries" {
  let fake = @services.FakeAppServices::new()
  fake.set_directory_selection(Some("/vault"))
  let model = @app.Model::from_markdown("正文")
  let (picking, _) = @app.update_with_services(
    model,
    @app.PickVaultFolder,
    fake.services(),
  )
  assert_true(picking.status_line().contains("正在选择知识库文件夹"))
  let (picked, _) = @app.update_with_services(
    picking,
    @app.DirectoryPicked(@services.Success("/vault")),
    fake.services(),
  )
  assert_true(picked.vault_root() == Some("/vault"))
  assert_true(picked.status_line().contains("已打开知识库"))
  let (listed, _) = @app.update_with_services(
    picked,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  inspect(listed.vault_entries().length(), content="4")
  assert_true(listed.expanded_folder() == None)
}

///|
test "a vault folder expands, lists children, and collapses" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (opened, _) = @app.update_with_services(
    model,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  assert_true(opened.expanded_folder() == Some("/vault/开发"))
  let children : Array[@services.DirectoryEntry] = [
    { name: "子目录", path: "/vault/开发/子目录", is_directory: true, },
    { name: "笔记.md", path: "/vault/开发/笔记.md", is_directory: false, },
  ]
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultFolderListed("/vault/开发", @services.Success(children)),
    fake.services(),
  )
  inspect(listed.expanded_entries().length(), content="2")
  let (collapsed, _) = @app.update_with_services(
    listed,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  assert_true(collapsed.expanded_folder() == None)
  inspect(collapsed.expanded_entries().length(), content="0")
}

///|
test "opening a vault file loads it and derives the vault root" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (opening, _) = @app.update_with_services(
    model,
    @app.OpenVaultFile("/vault/开发/笔记.md"),
    fake.services(),
  )
  assert_true(opening.status_line().contains("正在打开"))
  let (loaded, _) = @app.update_with_services(
    opening,
    @app.FileRead(
      "/vault/开发/笔记.md",
      @services.Success("# 新笔记\n\n内容"),
    ),
    fake.services(),
  )
  inspect(loaded.source(), content="# 新笔记\n\n内容")
  inspect(loaded.document_label(), content="笔记.md")
  assert_true(loaded.vault_root() == Some("/vault/开发"))
  inspect(loaded.vault_entries().length(), content="0")
}

///|
test "opening a vault file is blocked while there are unsaved changes" {
  let fake = @services.FakeAppServices::new()
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let (next, _) = @app.update_with_services(
    edited,
    @app.OpenVaultFile("/vault/开发/笔记.md"),
    fake.services(),
  )
  assert_true(next.source() == edited.source())
  assert_true(next.status_line().contains("请先保存"))
}
