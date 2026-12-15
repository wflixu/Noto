//! 右键菜单的测试：菜单项编号、快捷键的显示，以及菜单项随点击目标变化。

use super::*;

const SAVED_FILE: TabFileActions = TabFileActions {
    save: true,
    save_as: true,
    opened: true,
    copy: true,
    relative: true,
    reveal: true,
};

#[test]
fn menus_show_the_key_for_where_they_open() {
    crate::keymap::install(crate::keymap::Preset::VsCode, &Default::default());
    let text = |c: MenuCommand, context| {
        c.shortcut(context)
            .map(|s| s.label(crate::keymap::Os::CURRENT))
    };
    if cfg!(target_os = "macos") {
        assert_eq!(
            text(MenuCommand::CopyPath, Context::Tree).as_deref(),
            Some("⌥⌘C")
        );
        assert_eq!(
            text(MenuCommand::CopyRelativePath, Context::Other).as_deref(),
            Some("⌥⇧⌘C")
        );
        assert_eq!(
            text(MenuCommand::Delete, Context::Tree).as_deref(),
            Some("⌘⌫")
        );
        assert_eq!(
            text(MenuCommand::Rename, Context::Tree).as_deref(),
            Some("↩")
        );
        assert_eq!(
            text(MenuCommand::Close, Context::Other).as_deref(),
            Some("⌘W")
        );
        assert_eq!(
            text(MenuCommand::Copy, Context::Editor).as_deref(),
            Some("⌘C")
        );
        assert_eq!(
            text(MenuCommand::Format, Context::Editor).as_deref(),
            Some("⌥⇧F")
        );
        assert_eq!(
            text(MenuCommand::FindReferences, Context::Editor).as_deref(),
            Some("⇧F12")
        );
    }
    // 两步组合键无法显示；右键菜单中的「新建文件…」不是 `⌘N`，也不显示。
    assert_eq!(text(MenuCommand::FormatSelection, Context::Editor), None);
    assert_eq!(text(MenuCommand::NewFile, Context::Tree), None);
}

#[test]
fn menus_depend_on_what_was_clicked() {
    use MenuCommand::*;
    let commands = |menu: Vec<MenuEntry>| -> Vec<(MenuCommand, bool)> {
        menu.into_iter()
            .filter_map(|e| match e {
                MenuEntry::Item(c, enabled) | MenuEntry::Alternate(c, enabled) => {
                    Some((c, enabled))
                }
                MenuEntry::Separator | MenuEntry::Submenu(..) | MenuEntry::Grid(_) => None,
            })
            .collect()
    };

    // 根目录不能复制、改名、删除，没有相对路径，但可以粘贴；文件没有「在目录中查找」。
    let root: Vec<_> = commands(tree_menu(None, true, false))
        .into_iter()
        .map(|(c, _)| c)
        .collect();
    assert_eq!(
        root,
        [
            NewFile,
            NewFolder,
            OpenWithDefaultApp,
            Reveal,
            FindInFolder,
            TreeFilter,
            Paste,
            CopyPath
        ]
    );
    let file: Vec<_> = commands(tree_menu(Some(EntryKind::File), false, false))
        .into_iter()
        .map(|(c, _)| c)
        .collect();
    assert!(file.contains(&OpenInNewWindow));
    assert!(!file.contains(&FindInFolder) && file.contains(&Delete) && file.contains(&Copy));
    assert!(file.contains(&Cut) && !file.contains(&CopyImage));
    // 图片文件在「复制」之后有「复制图片」；目录即使名字像图片也没有。
    let image: Vec<_> = commands(tree_menu(Some(EntryKind::File), false, true))
        .into_iter()
        .map(|(c, _)| c)
        .collect();
    let at = image.iter().position(|c| *c == Copy).unwrap();
    assert_eq!(image.get(at + 1), Some(&CopyImage));
    let dir = commands(tree_menu(Some(EntryKind::Dir), false, true));
    assert!(dir.contains(&(OpenInNewWindow, true)));
    assert!(!dir.iter().any(|(c, _)| *c == CopyImage));
    assert!(
        commands(tree_menu(Some(EntryKind::Dir), true, false))
            .contains(&(FindInFolder, true))
    );
    // 多选：正好两个文件时才能比较，没有文件时「打开」灰显。
    assert!(commands(tree_selection_menu(2)).contains(&(CompareFiles, true)));
    assert!(
        !commands(tree_selection_menu(3))
            .iter()
            .any(|(c, _)| *c == CompareFiles)
    );
    assert!(commands(tree_selection_menu(0)).contains(&(OpenFiles, false)));
    // 剪贴板中没有文件或图片时「粘贴」灰显。
    assert!(
        commands(tree_menu(Some(EntryKind::File), false, false)).contains(&(Paste, false))
    );
    // 只有一个未命名的标签：关闭其他、关闭右侧、路径相关的命令都灰显。
    let only = commands(tab_menu(
        (0, 0),
        1,
        1,
        TabFileActions::default(),
        false,
        true,
    ));
    for command in [
        CloseOthers,
        CloseRight,
        CloseSaved,
        CopyPath,
        CopyRelativePath,
        CopyFileName,
        OpenWithDefaultApp,
        Reveal,
        RevealInTree,
    ] {
        assert!(only.contains(&(command, false)), "{command:?}");
    }
    assert!(only.contains(&(Close, true)) && only.contains(&(CloseAll, true)));

    // 最后一个标签没有右侧，第一个没有左侧。
    let saved_tabs = |span, selected| commands(tab_menu(span, selected, 3, SAVED_FILE, true, true));
    let last = saved_tabs((2, 2), 1);
    assert!(last.contains(&(CloseRight, false)) && last.contains(&(CloseOthers, true)));
    assert!(last.contains(&(CloseLeft, true)));
    assert!(saved_tabs((0, 0), 1).contains(&(CloseLeft, false)));
    // 选中了全部标签时没有「其他」；选中的不相邻时有。
    assert!(saved_tabs((0, 2), 3).contains(&(CloseOthers, false)));
    assert!(saved_tabs((0, 2), 2).contains(&(CloseOthers, true)));

    // 可编辑的文件菜单项全部可用；只读的文件只能复制、复制代码引用，以及转到定义、查找引用。
    assert_eq!(
        commands(editor_menu(true, false, false, false, true, false)),
        [
            (GoToDefinition, true),
            (FindReferences, true),
            (AddBookmark, true),
            (RemoveBookmark, false),
            (ListBookmarks, true),
            (Format, true),
            (Fix, true),
            (Cut, true),
            (Copy, true),
            (Paste, true),
            (CopyReference, true)
        ]
    );
    assert_eq!(
        commands(editor_menu(false, false, false, false, false, false)),
        [
            (GoToDefinition, true),
            (FindReferences, true),
            (AddBookmark, true),
            (RemoveBookmark, false),
            (ListBookmarks, true),
            (Format, false),
            (Fix, false),
            (Cut, false),
            (Copy, true),
            (Paste, false),
            (CopyReference, true)
        ]
    );
    // 有选区时多一项「格式化选中部分」。
    assert_eq!(
        commands(editor_menu(true, true, true, false, true, false))[6],
        (FormatSelection, true)
    );
    // 「比较」子菜单：有选区时比较选中部分；没有存到磁盘上的文件不能与已保存的版本比较；
    // 仓库中的文件还可以与分支比较。
    let compare = |menu: Vec<MenuEntry>| {
        let found = menu.into_iter().find_map(|e| match e {
            MenuEntry::Submenu(_, entries) => Some(entries),
            _ => None,
        });
        commands(found.unwrap())
    };
    assert_eq!(
        compare(editor_menu(true, false, false, false, true, false)),
        [(CompareWithClipboard, true), (CompareWithSaved, true)]
    );
    assert_eq!(
        compare(editor_menu(false, true, false, false, false, false)),
        [
            (CompareSelectionWithClipboard, true),
            (CompareWithSaved, false)
        ]
    );
    assert_eq!(
        compare(editor_menu(true, false, false, false, true, true)),
        [
            (CompareWithClipboard, true),
            (CompareWithSaved, true),
            (CompareWithBranch, true)
        ]
    );
    // 光标所在行已有书签时只能删除，不能重复添加。
    let marked = commands(editor_menu(true, false, true, false, true, false));
    assert!(marked.contains(&(AddBookmark, false)));
    assert!(marked.contains(&(RemoveBookmark, true)));
}

#[test]
fn a_tag_on_a_commit_can_still_copy_its_name_while_git_is_busy() {
    use crate::app::git::branch::TagOp;
    let actions = CommitActions {
        enabled: false,
        undo: false,
        push: false,
        on_head: None,
        child: false,
        parent: false,
        changes: false,
        in_log: true,
        web: false,
    };
    let menu = log_commit_menu(actions, "main", Vec::new(), &["v1"]);
    let tag = menu.iter().find_map(|entry| match entry {
        MenuEntry::Submenu(_, items)
            if matches!(
                items.first(),
                Some(MenuEntry::Item(MenuCommand::LogTag(..), _))
            ) =>
        {
            Some(items)
        }
        _ => None,
    });
    let enabled: Vec<_> = (tag.unwrap().iter())
        .filter(|entry| matches!(entry, MenuEntry::Item(_, true)))
        .collect();
    let copy = MenuEntry::Item(MenuCommand::LogTag(TagOp::CopyName, 0), true);
    assert_eq!(enabled, [&copy]);
}
