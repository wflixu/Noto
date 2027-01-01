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
test "opening a file adds a clean active tab" {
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
    @app.FileWritten(
      edited.active_tab().id,
      "/tmp/demo.md",
      saved_text,
      @services.Success(()),
    ),
    fake.services(),
  )
  inspect(saved.dirty(), content="false")
  inspect(saved.document_label(), content="demo.md")
}

///|
test "opening a file keeps a dirty tab and adds the new file in another tab" {
  let fake = @services.FakeAppServices::new()
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let (choosing, _) = @app.update_with_services(
    edited,
    @app.OpenFile,
    fake.services(),
  )
  assert_true(choosing.tab_count() == 1)
  assert_true(choosing.status_line().contains("示例文档"))
  let (next, _) = @app.update_with_services(
    choosing,
    @app.FileRead("/tmp/notes/new.md", @services.Success("新文件")),
    fake.services(),
  )
  inspect(next.tab_count(), content="2")
  inspect(next.active_tab_index(), content="1")
  inspect(next.source(), content="新文件")
  inspect(next.dirty(), content="false")
  let back = @app.update(next, @app.SelectTab(0))
  inspect(back.source(), content="# 正文")
  inspect(back.dirty(), content="true")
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
test "creating a new document adds a tab without closing or replacing a dirty one" {
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let next = @app.update(edited, @app.NewFile)
  inspect(next.tab_count(), content="2")
  inspect(next.active_tab_index(), content="1")
  inspect(next.source(), content="")
  inspect(next.dirty(), content="false")
  let back = @app.update(next, @app.SelectTab(0))
  inspect(back.source(), content="# 正文")
  inspect(back.dirty(), content="true")
}

///|
test "an untitled document writes to the path chosen in the save dialog" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (next, _) = @app.update_with_services(
    model,
    @app.SaveDialogResult(
      model.active_tab().id,
      @services.Success("/tmp/notes/new.md"),
    ),
    fake.services(),
  )
  assert_true(next.status_line().contains("正在保存"))
  let (saved, _) = @app.update_with_services(
    next,
    @app.FileWritten(
      next.active_tab().id,
      "/tmp/notes/new.md",
      "正文",
      @services.Success(()),
    ),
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
    @app.SaveAsDialogResult(
      choosing.active_tab().id,
      @services.Success("/tmp/notes/copy.md"),
    ),
    fake.services(),
  )
  assert_true(writing.status_line().contains("正在保存"))
  let (saved, _) = @app.update_with_services(
    writing,
    @app.FileWritten(
      writing.active_tab().id,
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
    @app.SaveChecked(
      edited.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("外部新内容"),
    ),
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
    @app.SaveChecked(
      edited.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("正文"),
    ),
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
      model.active_tab().id,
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
    @app.SaveChecked(
      model.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("外部新内容"),
    ),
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
    @app.SaveChecked(
      edited.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("外部新内容"),
    ),
    fake.services(),
  )
  let (next, _) = @app.update_with_services(
    conflicted,
    @app.FileReloaded(
      conflicted.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("外部新内容"),
    ),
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
  // The read starts immediately; the current tab keeps its own status and the
  // linked note gets a new tab when the read completes.
  inspect(next.tab_count(), content="2")
  assert_true(next.status_line().contains("已打开"))
}

///|
test "command click opens a linked note in a new tab and keeps a dirty tab" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "见 [[笔记]]")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (next, _) = @app.update_with_services(
    edited,
    @app.CommandClick(6),
    fake.services(),
  )
  assert_true(next.dirty())
  assert_true(next.tab_count() == 2)
  let (linked, _) = @app.update_with_services(
    next,
    @app.FileRead("/tmp/notes/笔记.md", @services.Success("链接目标")),
    fake.services(),
  )
  inspect(linked.tab_count(), content="3")
  inspect(linked.source(), content="链接目标")
  let back = @app.update(linked, @app.SelectTab(linked.active_tab_index() - 1))
  assert_true(back.dirty())
  inspect(back.source(), content="# 见 [[笔记]]")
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
test "reloading a document resets its undo history" {
  let fake = @services.FakeAppServices::new()
  let model = loaded_model(fake, "/tmp/notes/demo.md", "正文")
  let edited = @app.update(model, @app.ApplyCommand(@editor.heading(1)))
  let (reloaded, _) = @app.update_with_services(
    edited,
    @app.FileReloaded(
      edited.active_tab().id,
      "/tmp/notes/demo.md",
      @services.Success("磁盘内容"),
    ),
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
  assert_true(listed.vault_folders().length() == 0)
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
  assert_true(
    match opened.vault_folder("/vault/开发") {
      Some(folder) => folder.expanded && folder.entries.length() == 0
      None => false
    },
  )
  let children : Array[@services.DirectoryEntry] = [
    { name: "子目录", path: "/vault/开发/子目录", is_directory: true, },
    { name: "笔记.md", path: "/vault/开发/笔记.md", is_directory: false, },
  ]
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultFolderListed("/vault/开发", @services.Success(children)),
    fake.services(),
  )
  assert_true(
    match listed.vault_folder("/vault/开发") {
      Some(folder) => folder.entries.length() == 2
      None => false
    },
  )
  let (collapsed, _) = @app.update_with_services(
    listed,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  assert_true(
    match collapsed.vault_folder("/vault/开发") {
      Some(folder) => !folder.expanded && folder.entries.length() == 2
      None => false
    },
  )
}

///|
test "nested vault folders expand recursively" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (opened, _) = @app.update_with_services(
    model,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  let children : Array[@services.DirectoryEntry] = [
    { name: "子目录", path: "/vault/开发/子目录", is_directory: true, },
    { name: "笔记.md", path: "/vault/开发/笔记.md", is_directory: false, },
  ]
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultFolderListed("/vault/开发", @services.Success(children)),
    fake.services(),
  )
  let (nested_open, _) = @app.update_with_services(
    listed,
    @app.ToggleVaultFolder("/vault/开发/子目录"),
    fake.services(),
  )
  let nested_entries : Array[@services.DirectoryEntry] = [
    {
      name: "深层.md",
      path: "/vault/开发/子目录/深层.md",
      is_directory: false,
    },
  ]
  let (nested_listed, _) = @app.update_with_services(
    nested_open,
    @app.VaultFolderListed(
      "/vault/开发/子目录",
      @services.Success(nested_entries),
    ),
    fake.services(),
  )
  inspect(nested_listed.vault_folders().length(), content="2")
  assert_true(
    match nested_listed.vault_folder("/vault/开发/子目录") {
      Some(folder) => folder.expanded && folder.entries.length() == 1
      None => false
    },
  )
  assert_true(
    match nested_listed.vault_folder("/vault/开发") {
      Some(folder) => folder.expanded && folder.entries.length() == 2
      None => false
    },
  )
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
  inspect(opening.tab_count(), content="1")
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
test "opening a vault file keeps the dirty tab and opens another tab" {
  let fake = @services.FakeAppServices::new()
  let edited = @app.update(
    @app.Model::from_markdown("正文"),
    @app.ApplyCommand(@editor.heading(1)),
  )
  let (opening, _) = @app.update_with_services(
    edited,
    @app.OpenVaultFile("/vault/开发/笔记.md"),
    fake.services(),
  )
  assert_true(opening.dirty())
  inspect(opening.tab_count(), content="1")
  let (next, _) = @app.update_with_services(
    opening,
    @app.FileRead("/vault/开发/笔记.md", @services.Success("# 笔记")),
    fake.services(),
  )
  inspect(next.tab_count(), content="2")
  inspect(next.source(), content="# 笔记")
  let back = @app.update(next, @app.SelectTab(0))
  inspect(back.source(), content="# 正文")
  assert_true(back.dirty())
}

///|
test "a saved vault is restored at startup" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (restored, _) = @app.update_with_services(
    model,
    @app.VaultRestored(@services.Success(Some("/vault"))),
    fake.services(),
  )
  assert_true(restored.vault_root() == Some("/vault"))
  assert_true(restored.status_line().contains("已加载上次的知识库"))
  let (listed, _) = @app.update_with_services(
    restored,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  inspect(listed.vault_entries().length(), content="4")
}

///|
test "no saved vault keeps the sample workspace" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (restored, _) = @app.update_with_services(
    model,
    @app.VaultRestored(@services.Success(None)),
    fake.services(),
  )
  assert_true(restored.vault_root() == None)
  assert_true(restored.vault_entries().length() == 0)
  assert_true(restored.status_line().contains("示例文档"))
}

///|
test "a vault settings write failure is surfaced" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (next, _) = @app.update_with_services(
    model,
    @app.VaultRootSaved(
      @services.Failure(
        @services.ServiceError::new(
          code="denied",
          message="settings write failed",
        ),
      ),
    ),
    fake.services(),
  )
  assert_true(next.status_line().contains("无法保存知识库设置"))
  assert_true(next.status_line().contains("settings write failed"))
}

///|
test "selecting a vault folder highlights it and targets new notes" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (listed, _) = @app.update_with_services(
    model,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let (selected, _) = @app.update_with_services(
    listed,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  assert_true(selected.selected_folder() == Some("/vault/开发"))
  let (creating, _) = @app.update_with_services(
    selected,
    @app.NewFile,
    fake.services(),
  )
  assert_true(creating.tab_count() == 1)
  inspect(creating.source(), content="正文")
  let (created, _) = @app.update_with_services(
    creating,
    @app.VaultNoteCreated("/vault/开发/未命名.md", @services.Success(())),
    fake.services(),
  )
  inspect(created.source(), content="")
  inspect(created.document_label(), content="未命名.md")
  assert_true(created.selected_folder() == None)
  assert_true(created.status_line().contains("已新建笔记"))
}

///|
test "opening a vault file clears the selected folder" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (selected, _) = @app.update_with_services(
    model,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  assert_true(selected.selected_folder() == Some("/vault/开发"))
  let (loaded, _) = @app.update_with_services(
    selected,
    @app.FileRead("/vault/开发/笔记.md", @services.Success("# 笔记")),
    fake.services(),
  )
  inspect(loaded.source(), content="# 笔记")
  assert_true(loaded.selected_folder() == None)
}

///|
test "creating a vault note opens a new tab and keeps a dirty tab" {
  let fake = @services.FakeAppServices::new()
  let model = @app.Model::from_markdown("正文")
  let (listed, _) = @app.update_with_services(
    model,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let edited = @app.update(listed, @app.ApplyCommand(@editor.heading(1)))
  let (creating, _) = @app.update_with_services(
    edited,
    @app.NewFile,
    fake.services(),
  )
  assert_true(creating.tab_count() == 1)
  assert_true(creating.dirty())
  let (next, _) = @app.update_with_services(
    creating,
    @app.VaultNoteCreated("/vault/未命名.md", @services.Success(())),
    fake.services(),
  )
  inspect(next.tab_count(), content="2")
  inspect(next.source(), content="")
  inspect(next.document_label(), content="未命名.md")
  let back = @app.update(next, @app.SelectTab(0))
  inspect(back.source(), content="# 正文")
  assert_true(back.dirty())
}

///|
fn single_file_model(
  fake : @services.FakeAppServices,
  path : String,
  text : String,
) -> @app.Model {
  let loaded = loaded_model(fake, path, text)
  // `loaded_model` starts from the built-in sample tab; drop that clean
  // placeholder so the opened file is the only tab.
  @app.update(loaded, @app.CloseTab(0))
}

///|
test "switching tabs preserves each document's edits, caret, mode and undo history" {
  let fake = @services.FakeAppServices::new()
  let first = single_file_model(fake, "/tmp/notes/first.md", "第一")
  inspect(first.tab_count(), content="1")
  let first_edited = @app.update(first, @app.ApplyCommand(@editor.heading(1)))
  let first_positioned = @app.update(first_edited, @app.Select(2, None))
  let first_in_source_mode = @app.update(
    first_positioned,
    @app.ToggleSourceMode,
  )
  let (second, _) = @app.update_with_services(
    first_in_source_mode,
    @app.FileRead("/tmp/notes/second.md", @services.Success("第二")),
    fake.services(),
  )
  inspect(second.tab_count(), content="2")
  inspect(second.active_tab_index(), content="1")
  inspect(second.source(), content="第二")
  let second_edited = @app.update(second, @app.ApplyCommand(@editor.heading(2)))
  let second_positioned = @app.update(second_edited, @app.Select(1, None))
  let back = @app.update(second_positioned, @app.SelectTab(0))
  inspect(back.source(), content="# 第一")
  inspect(back.caret(), content="2")
  inspect(back.in_source_mode(), content="true")
  assert_true(back.dirty())
  let forward = @app.update(back, @app.SelectTab(1))
  inspect(forward.source(), content="## 第二")
  inspect(forward.caret(), content="1")
  inspect(forward.in_source_mode(), content="false")
  assert_true(forward.dirty())
  let undone_second = @app.update(forward, @app.Undo)
  inspect(undone_second.source(), content="第二")
  inspect(undone_second.dirty(), content="false")
  let redone_second = @app.update(undone_second, @app.Redo)
  inspect(redone_second.source(), content="## 第二")
  assert_true(redone_second.dirty())
  let first_again = @app.update(redone_second, @app.SelectTab(0))
  inspect(first_again.source(), content="# 第一")
  inspect(first_again.caret(), content="2")
  inspect(first_again.in_source_mode(), content="true")
  let undone_first = @app.update(first_again, @app.Undo)
  inspect(undone_first.source(), content="第一")
  inspect(undone_first.dirty(), content="false")
}

///|
test "closing tabs activates a neighbor, keeps the last tab, and blocks dirty tabs" {
  let fake = @services.FakeAppServices::new()
  let first = single_file_model(fake, "/tmp/notes/a.md", "A")
  let (second, _) = @app.update_with_services(
    first,
    @app.FileRead("/tmp/notes/b.md", @services.Success("B")),
    fake.services(),
  )
  let (third, _) = @app.update_with_services(
    second,
    @app.FileRead("/tmp/notes/c.md", @services.Success("C")),
    fake.services(),
  )
  inspect(third.tab_count(), content="3")
  inspect(third.active_tab_index(), content="2")
  // Make the middle tab dirty.
  let on_middle = @app.update(third, @app.SelectTab(1))
  let dirty_middle = @app.update(
    on_middle,
    @app.ApplyCommand(@editor.heading(1)),
  )
  let blocked = @app.update(dirty_middle, @app.CloseTab(1))
  inspect(blocked.tab_count(), content="3")
  inspect(blocked.active_tab_index(), content="1")
  inspect(blocked.source(), content="# B")
  assert_true(blocked.status_line().contains("无法关闭"))
  assert_true(blocked.status_line().contains("请先保存"))
  // Closing the dirty tab while another tab is active is blocked too, without
  // stealing focus from the active tab.
  let on_last = @app.update(dirty_middle, @app.SelectTab(2))
  let blocked_again = @app.update(on_last, @app.CloseTab(1))
  inspect(blocked_again.tab_count(), content="3")
  inspect(blocked_again.active_tab_index(), content="2")
  inspect(blocked_again.source(), content="C")
  assert_true(blocked_again.status_line().contains("无法关闭"))
  // Closing the first (clean) tab shifts the active index with the remaining tabs.
  let after_first = @app.update(blocked_again, @app.CloseTab(0))
  inspect(after_first.tab_count(), content="2")
  inspect(after_first.active_tab_index(), content="1")
  inspect(after_first.source(), content="C")
  // Closing the active last tab activates the preceding tab.
  let after_last = @app.update(after_first, @app.CloseTab(1))
  inspect(after_last.tab_count(), content="1")
  inspect(after_last.active_tab_index(), content="0")
  inspect(after_last.source(), content="# B")
  assert_true(after_last.dirty())
  // The only remaining tab never closes.
  let kept = @app.update(after_last, @app.CloseTab(0))
  inspect(kept.tab_count(), content="1")
  inspect(kept.source(), content="# B")
  assert_true(kept.status_line().contains("至少保留一个标签页"))
}

///|
test "save and write results stay bound to the tab that started them" {
  let fake = @services.FakeAppServices::new()
  let first = single_file_model(fake, "/tmp/notes/first.md", "第一")
  let first_id = first.active_tab().id
  let first_edited = @app.update(first, @app.ApplyCommand(@editor.heading(1)))
  let (second, _) = @app.update_with_services(
    first_edited,
    @app.FileRead("/tmp/notes/second.md", @services.Success("第二")),
    fake.services(),
  )
  inspect(second.active_tab_index(), content="1")
  let (checked, _) = @app.update_with_services(
    second,
    @app.SaveChecked(
      first_id,
      "/tmp/notes/first.md",
      @services.Success("第一"),
    ),
    fake.services(),
  )
  // The disk check belongs to the first tab even though the second tab is active.
  inspect(checked.active_tab_index(), content="1")
  inspect(checked.source(), content="第二")
  inspect(checked.dirty(), content="false")
  let first_writing = @app.update(checked, @app.SelectTab(0))
  assert_true(first_writing.status_line().contains("正在保存"))
  assert_true(first_writing.dirty())
  // Simulate the write callback arriving while the other tab is active.
  let (written, _) = @app.update_with_services(
    checked,
    @app.FileWritten(
      first_id,
      "/tmp/notes/first.md",
      "# 第一",
      @services.Success(()),
    ),
    fake.services(),
  )
  inspect(written.active_tab_index(), content="1")
  inspect(written.source(), content="第二")
  assert_true(!written.dirty())
  let first_saved = @app.update(written, @app.SelectTab(0))
  inspect(first_saved.source(), content="# 第一")
  inspect(first_saved.document_label(), content="first.md")
  inspect(first_saved.dirty(), content="false")
  inspect(first_saved.status_line().contains("已保存"), content="true")
  // A stale callback for a closed tab is ignored rather than touching another tab.
  let (closed, _) = @app.update_with_services(
    first_saved,
    @app.CloseTab(0),
    fake.services(),
  )
  let (stale, _) = @app.update_with_services(
    closed,
    @app.FileWritten(
      first_id,
      "/tmp/notes/first.md",
      "旧写入",
      @services.Success(()),
    ),
    fake.services(),
  )
  inspect(stale.tab_count(), content="1")
  inspect(stale.source(), content="第二")
  inspect(stale.dirty(), content="false")
}

///|
test "opening an already open path activates its tab and preserves local edits" {
  let fake = @services.FakeAppServices::new()
  let first = single_file_model(fake, "/tmp/notes/first.md", "第一")
  let edited_first = @app.update(first, @app.ApplyCommand(@editor.heading(1)))
  let (second, _) = @app.update_with_services(
    edited_first,
    @app.FileRead("/tmp/notes/second.md", @services.Success("第二")),
    fake.services(),
  )
  inspect(second.tab_count(), content="2")
  let (reopened, _) = @app.update_with_services(
    second,
    @app.FileRead(
      "/tmp/notes/first.md",
      @services.Success("磁盘版本不应覆盖本地修改"),
    ),
    fake.services(),
  )
  inspect(reopened.tab_count(), content="2")
  inspect(reopened.active_tab_index(), content="0")
  inspect(reopened.source(), content="# 第一")
  assert_true(reopened.dirty())
  assert_true(reopened.status_line().contains("未保存"))
}

///|
test "the tree context menu copies relative and full paths" {
  let fake = @services.FakeAppServices::new()
  let model = @app.update_with_services(
    @app.Model::from_markdown("正文"),
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let listed = model.0
  let point = @core.Point::new(x=120.0, y=180.0)
  let (menu, _) = @app.update_with_services(
    listed,
    @app.OpenTreeMenu("/vault/首页.md", "首页.md", false, point),
    fake.services(),
  )
  assert_true(menu.tree_menu() is Some(_))
  let (copying, _) = @app.update_with_services(
    menu,
    @app.CopyTreeRelativePath,
    fake.services(),
  )
  inspect(fake.clipboard_text(), content="首页.md")
  assert_true(copying.status_line().contains("正在复制路径"))
  assert_true(copying.tree_menu() == None)
  let (copied, _) = @app.update_with_services(
    copying,
    @app.TreePathCopied("已复制相对路径", @services.Success(())),
    fake.services(),
  )
  assert_true(copied.status_line().contains("已复制相对路径"))
  let (menu_again, _) = @app.update_with_services(
    copied,
    @app.OpenTreeMenu("/vault/开发", "开发", true, point),
    fake.services(),
  )
  let (copying_full, _) = @app.update_with_services(
    menu_again,
    @app.CopyTreeAbsolutePath,
    fake.services(),
  )
  inspect(fake.clipboard_text(), content="/vault/开发")
  let (failed, _) = @app.update_with_services(
    copying_full,
    @app.TreePathCopied(
      "已复制完整路径",
      @services.Failure(
        @services.ServiceError::new(code="denied", message="pasteboard denied"),
      ),
    ),
    fake.services(),
  )
  assert_true(failed.status_line().contains("复制路径失败"))
  assert_true(failed.status_line().contains("pasteboard denied"))
}

///|
test "tree context menu closes and canceling delete keeps the item" {
  let fake = @services.FakeAppServices::new()
  let (listed, _) = @app.update_with_services(
    @app.Model::from_markdown("正文"),
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let (menu, _) = @app.update_with_services(
    listed,
    @app.OpenTreeMenu(
      "/vault/首页.md",
      "首页.md",
      false,
      @core.Point::new(x=10.0, y=20.0),
    ),
    fake.services(),
  )
  let (closed, _) = @app.update_with_services(
    menu,
    @app.CloseTreeMenu,
    fake.services(),
  )
  assert_true(closed.tree_menu() == None)
  let (menu_again, _) = @app.update_with_services(
    closed,
    @app.OpenTreeMenu(
      "/vault/首页.md",
      "首页.md",
      false,
      @core.Point::new(x=10.0, y=20.0),
    ),
    fake.services(),
  )
  let (requested, _) = @app.update_with_services(
    menu_again,
    @app.RequestDeleteTreeItem,
    fake.services(),
  )
  assert_true(requested.tree_menu() == None)
  let pending = match requested.pending_delete() {
    Some(target) => target
    None => panic()
  }
  inspect(pending.path, content="/vault/首页.md")
  inspect(pending.name, content="首页.md")
  inspect(pending.is_directory, content="false")
  let (cancelled, _) = @app.update_with_services(
    requested,
    @app.CancelDeleteTreeItem,
    fake.services(),
  )
  assert_true(cancelled.pending_delete() == None)
  assert_true(cancelled.status_line().contains("已取消删除"))
  inspect(cancelled.vault_entries().length(), content="4")
  inspect(cancelled.tab_count(), content="1")
}

///|
test "confirming tree delete is blocked while the open tab is dirty" {
  let fake = @services.FakeAppServices::new()
  let opened = single_file_model(fake, "/vault/首页.md", "首页正文")
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let edited = @app.update(listed, @app.ApplyCommand(@editor.heading(1)))
  assert_true(edited.dirty())
  let (menu, _) = @app.update_with_services(
    edited,
    @app.OpenTreeMenu(
      "/vault/首页.md",
      "首页.md",
      false,
      @core.Point::new(x=10.0, y=20.0),
    ),
    fake.services(),
  )
  let (blocked, _) = @app.update_with_services(
    menu,
    @app.RequestDeleteTreeItem,
    fake.services(),
  )
  assert_true(blocked.pending_delete() == None)
  assert_true(blocked.status_line().contains("无法删除"))
  assert_true(blocked.status_line().contains("请先保存"))
  inspect(blocked.tab_count(), content="1")
  inspect(blocked.source(), content="# 首页正文")
  inspect(blocked.vault_entries().length(), content="4")
}

///|
test "confirming tree delete closes clean tabs and removes the tree entry" {
  let fake = @services.FakeAppServices::new()
  let opened = single_file_model(fake, "/vault/首页.md", "首页正文")
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let (selected, _) = @app.update_with_services(
    listed,
    @app.ToggleVaultFolder("/vault/开发"),
    fake.services(),
  )
  let (menu, _) = @app.update_with_services(
    selected,
    @app.OpenTreeMenu(
      "/vault/首页.md",
      "首页.md",
      false,
      @core.Point::new(x=10.0, y=20.0),
    ),
    fake.services(),
  )
  let (requested, _) = @app.update_with_services(
    menu,
    @app.RequestDeleteTreeItem,
    fake.services(),
  )
  let (confirming, _) = @app.update_with_services(
    requested,
    @app.ConfirmDeleteTreeItem,
    fake.services(),
  )
  assert_true(confirming.pending_delete() == None)
  assert_true(confirming.status_line().contains("正在删除"))
  let (deleted, _) = @app.update_with_services(
    confirming,
    @app.TreeItemDeleted("/vault/首页.md", false, @services.Success(())),
    fake.services(),
  )
  inspect(deleted.vault_entries().length(), content="3")
  assert_true(
    deleted.vault_entries().every(entry => entry.path != "/vault/首页.md"),
  )
  inspect(deleted.tab_count(), content="1")
  inspect(deleted.source(), content="")
  inspect(deleted.document_label(), content="未命名")
  assert_true(deleted.status_line().contains("已删除 首页.md"))
  assert_true(deleted.selected_folder() == Some("/vault/开发"))
}

///|
test "a failed tree delete keeps the document, tab, and tree entry" {
  let fake = @services.FakeAppServices::new()
  let opened = single_file_model(fake, "/vault/首页.md", "首页正文")
  let (listed, _) = @app.update_with_services(
    opened,
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let (confirming, _) = @app.update_with_services(
    listed,
    @app.ConfirmDeleteTreeItem,
    fake.services(),
  )
  let (deleted, _) = @app.update_with_services(
    confirming,
    @app.TreeItemDeleted(
      "/vault/首页.md",
      false,
      @services.Failure(
        @services.ServiceError::new(code="denied", message="permission denied"),
      ),
    ),
    fake.services(),
  )
  assert_true(deleted.status_line().contains("删除失败"))
  assert_true(deleted.status_line().contains("permission denied"))
  inspect(deleted.vault_entries().length(), content="4")
  inspect(deleted.tab_count(), content="1")
  inspect(deleted.source(), content="首页正文")
}

///|
test "folder deletion explains that only files are supported here" {
  let fake = @services.FakeAppServices::new()
  let (listed, _) = @app.update_with_services(
    @app.Model::from_markdown("正文"),
    @app.VaultListed("/vault", @services.Success(vault_entries())),
    fake.services(),
  )
  let (menu, _) = @app.update_with_services(
    listed,
    @app.OpenTreeMenu(
      "/vault/开发",
      "开发",
      true,
      @core.Point::new(x=10.0, y=20.0),
    ),
    fake.services(),
  )
  let (blocked, _) = @app.update_with_services(
    menu,
    @app.RequestDeleteTreeItem,
    fake.services(),
  )
  assert_true(blocked.pending_delete() == None)
  assert_true(blocked.tree_menu() == None)
  assert_true(
    blocked.status_line().contains("暂不支持在 Noto 中删除文件夹"),
  )
  inspect(blocked.vault_entries().length(), content="4")
}
