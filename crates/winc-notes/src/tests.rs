use std::fs;
use std::path::Path;

use super::*;

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

#[test]
fn aliases_headings_and_embeds_all_count_as_references() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "b.md", "# B\n");
    write(
        root,
        "a.md",
        "看 [[b]] 和 [[B|别名]]\n还有 [[b#小节]]、[[b#^块]]、![[b]]\n和 [[不存在]]\n",
    );

    let index = LinkIndex::build(root);
    let note = root.join("b.md");
    let backlinks = index.backlinks(&note);

    // 第 0 行两条，第 1 行三条；`[[不存在]]` 不算。
    assert_eq!(backlinks.len(), 5);
    assert!(backlinks.iter().all(|link| link.rel == "a.md"));
    assert_eq!(backlinks[0].line, 0);
    assert_eq!(backlinks[2].line, 1);
    assert!(backlinks.iter().any(|link| link.embed));
    assert_eq!(index.backlink_notes(&note), 1);
}

#[test]
fn a_note_is_not_its_own_backlink() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "b.md", "[[b]] 指向自己\n");

    let index = LinkIndex::build(root);
    assert!(index.backlinks(&root.join("b.md")).is_empty());
}

#[test]
fn links_inside_obsidian_state_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "b.md", "# B\n");
    write(root, ".obsidian/plugin.md", "[[b]]\n");
    write(root, ".trash/old.md", "[[b]]\n");

    let index = LinkIndex::build(root);
    assert!(index.backlinks(&root.join("b.md")).is_empty());
}

#[test]
fn a_nested_note_can_be_linked_by_name_or_by_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "sub/b.md", "# B\n");
    write(root, "by-name.md", "[[b]]\n");
    write(root, "by-path.md", "[[sub/b]]\n");

    let index = LinkIndex::build(root);
    let note = root.join("sub/b.md");
    let rels: Vec<&str> = index
        .backlinks(&note)
        .iter()
        .map(|link| link.rel.as_str())
        .collect();
    assert_eq!(rels, ["by-name.md", "by-path.md"]);
    assert_eq!(index.backlink_notes(&note), 2);
}

#[test]
fn occurrences_carry_the_line_and_snippet() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "b.md", "# B\n");
    write(root, "a.md", "第一行\n  见 [[b|别名]] 这里  \n");

    let index = LinkIndex::build(root);
    let found = index.occurrences_of("b");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].text, "见 [[b|别名]] 这里");
    assert_eq!(found[0].raw, "b|别名");
    assert_eq!(found[0].target, "b");
}

#[test]
fn a_chinese_note_name_is_normalized_without_slicing_mid_character() {
    // 回归：以前按字节切 `.md` 后缀，中文名会在字符中间 panic。
    assert_eq!(normalize_target("Obsidian 兼容"), "obsidian 兼容");
    assert_eq!(normalize_target("Obsidian 兼容.md"), "obsidian 兼容");
    assert_eq!(normalize_target("双向链接.MD"), "双向链接");
    assert_eq!(normalize_target("./目录/笔记.md"), "目录/笔记");
}

#[test]
fn roaming_never_returns_the_current_or_empty_note() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "a.md", "# A\n");
    write(root, "b.md", "# B\n");
    write(root, "c.md", "# C\n");
    write(root, "empty.md", "");

    let current = root.join("a.md");
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..200 {
        let picked = pick_note(root, Some(&current), seed).unwrap();
        assert_ne!(picked, current);
        assert_ne!(picked.file_name().unwrap(), "empty.md");
        seen.insert(picked);
    }
    // 200 次抽样应当覆盖到另外两篇。
    assert_eq!(seen.len(), 2);
}

#[test]
fn roaming_returns_none_when_only_the_current_note_exists() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "a.md", "# A\n");
    assert!(pick_note(root, Some(&root.join("a.md")), 7).is_none());
}

#[test]
fn older_notes_are_picked_more_often() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "old.md", "# old\n");
    write(root, "new.md", "# new\n");
    // 把 old.md 的修改时间改到 100 天前，权重远大于新笔记。
    let old = fs::File::options()
        .write(true)
        .open(root.join("old.md"))
        .unwrap();
    old.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(100 * 86_400))
        .unwrap();
    drop(old);

    let mut old_hits = 0;
    for seed in 0..400 {
        if pick_note(root, None, seed).unwrap().file_name().unwrap() == "old.md" {
            old_hits += 1;
        }
    }
    assert!(old_hits > 300, "old.md 被抽中 {old_hits} 次，权重没有生效");
}
