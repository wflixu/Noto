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
        let picked = pick_note_with_log(root, Some(&current), seed, &OpenLog::default()).unwrap();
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
    assert!(pick_note_with_log(root, Some(&root.join("a.md")), 7, &OpenLog::default()).is_none());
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
        if pick_note_with_log(root, None, seed, &OpenLog::default()).unwrap().file_name().unwrap() == "old.md" {
            old_hits += 1;
        }
    }
    assert!(old_hits > 300, "old.md 被抽中 {old_hits} 次，权重没有生效");
}

#[test]
fn daily_note_path_and_header() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    assert_eq!(daily_relative_path("Daily", (2026, 12, 10)), "Daily/2026-12-10.md");
    assert_eq!(daily_relative_path("/Daily/", (2026, 1, 5)), "Daily/2026-01-05.md");
    assert_eq!(daily_relative_path("", (2026, 12, 10)), "2026-12-10.md");

    let path = ensure_daily_note(root, "Daily", (2026, 12, 10)).unwrap();
    assert_eq!(path, root.join("Daily/2026-12-10.md"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "# 2026-12-10\n\n");

    // 已经存在时不覆盖用户写的内容。
    fs::write(&path, "# 已有内容\n").unwrap();
    let again = ensure_daily_note(root, "Daily", (2026, 12, 10)).unwrap();
    assert_eq!(again, path);
    assert_eq!(fs::read_to_string(&path).unwrap(), "# 已有内容\n");
}

#[test]
fn today_is_a_plausible_date() {
    let (year, month, day) = today_local();
    assert!((2020..=2100).contains(&year));
    assert!((1..=12).contains(&month));
    assert!((1..=31).contains(&day));
}

#[test]
fn open_log_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut log = OpenLog::load(root);
    assert!(log.is_empty());
    log.touch("a.md", 1_000);
    log.touch("sub/b.md", 2_000);
    assert_eq!(log.last_opened("a.md"), Some(1_000));
    log.save(root).unwrap();

    let loaded = OpenLog::load(root);
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded.last_opened("sub/b.md"), Some(2_000));
    assert_eq!(loaded.last_opened("missing.md"), None);
}

#[test]
fn a_note_opened_just_now_loses_to_one_never_opened() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "recent.md", "# recent\n");
    write(root, "old.md", "# old\n");
    // old.md 一年没动过，且从没被打开；recent.md 刚刚打开。
    let file = fs::File::options().write(true).open(root.join("old.md")).unwrap();
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(365 * 86_400))
        .unwrap();
    drop(file);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut log = OpenLog::load(root);
    log.touch("recent.md", now);

    let mut old_hits = 0;
    for seed in 0..400 {
        if pick_note_with_log(root, None, seed, &log).unwrap().file_name().unwrap() == "old.md" {
            old_hits += 1;
        }
    }
    assert!(old_hits > 300, "老笔记被抽中 {old_hits} 次");
}

#[test]
fn tags_are_counted_and_sorted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "a.md", "# 标题\n\n这是一段 #写作 和 #设计/配色 的说明\n");
    write(root, "b.md", "#写作 又来一次，还有个 #测试\n");
    write(root, ".obsidian/x.md", "#不该出现\n");

    let tags = tags(root);
    assert_eq!(
        tags,
        vec![
            ("写作".to_string(), 2),
            ("测试".to_string(), 1),
            ("设计/配色".to_string(), 1)
        ]
    );
}

#[test]
fn heading_marks_and_urls_are_not_tags() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "a.md", "# 一级标题\n## 二级标题\n见 https://x.com/a#frag\n#真标签\n");
    let tags = tags(root);
    assert_eq!(tags, vec![("真标签".to_string(), 1)]);
}

#[test]
fn embedded_note_is_found_by_name_with_title_and_excerpt() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "sub/目标.md", "# 目标笔记\n\n第一行正文\n第二行正文\n第三行\n第四行\n");
    let path = find_note(root, "目标").unwrap();
    assert_eq!(path, root.join("sub/目标.md"));
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(note_title(&text, &path), "目标笔记");
    assert_eq!(note_excerpt(&text, 2, 50), "第一行正文\n第二行正文");
}

#[test]
fn dates_shift_across_month_and_year_boundaries() {
    assert_eq!(shift_date((2026, 12, 31), 1), (2027, 1, 1));
    assert_eq!(shift_date((2026, 1, 1), -1), (2025, 12, 31));
    assert_eq!(shift_date((2024, 3, 1), -1), (2024, 2, 29));
    assert_eq!(shift_date((2026, 12, 12), 0), (2026, 12, 12));
}

#[test]
fn mermaid_graph_lists_edges_between_existing_notes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "甲.md", "# 甲\n\n见 [[乙]] 和 [[丙|别名]]\n");
    write(root, "乙.md", "# 乙\n\n回到 [[甲]]\n");
    write(root, "孤岛.md", "# 孤岛\n\n没人引用\n");

    let graph = mermaid_graph(root, 50);
    assert!(graph.starts_with("graph LR"));
    assert!(graph.contains("[\"甲\"]"), "{graph}");
    assert!(graph.contains("[\"乙\"]"), "{graph}");
    // 没有连线的笔记不画。
    assert!(!graph.contains("孤岛"), "{graph}");
    // 三条边，甲乙互链只记一次。
    assert_eq!(graph.matches("-->").count(), 2, "{graph}");
}

#[test]
fn calendar_math_is_right() {
    assert_eq!(shift_month(2026, 12, 1), (2027, 1));
    assert_eq!(shift_month(2026, 1, -1), (2025, 12));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    // 2026-12-01 是周二。
    assert_eq!(month_start_weekday(2026, 12), 1);
}
