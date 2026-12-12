//! 文件开头的 YAML front matter（`---` 之间的「键: 值」）：显示成一张两列的属性表，
//! 左边是键、右边是值。
//!
//! 支持 `键: 值`、`键:` 后跟缩进的 `- 列表项`，以及成对的引号。嵌套映射等更复杂的写法
//! 返回 `None`，由调用方退回成代码块显示原文。

use super::{Align, Block, Inline, Style};

/// 把 front matter 排成一张两列的表（每行一个属性）；有不支持的写法时返回 `None`。
pub(super) fn table(text: &str) -> Option<Block> {
    let mut rows: Vec<Vec<Inline>> = Vec::new();
    // 当前键在 `rows` 里的位置：跟在它下面的 `- 列表项` 加到它的值上。
    let mut current: Option<usize> = None;

    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let trimmed = line.trim_start();

        // 列表项：加到上一个键的值后面。
        if let Some(item) = trimmed.strip_prefix("- ") {
            if line.starts_with([' ', '\t']) {
                let at = current?;
                let item = unquote(item.trim());
                if item.is_empty() {
                    continue;
                }
                let value = &mut rows[at][1];
                if !value.text.is_empty() {
                    value.push("、", Style::default());
                }
                value.push(&item, Style::default());
                continue;
            }
            return None;
        }

        // 缩进的不是列表项：嵌套映射，交给代码块显示。
        if line.starts_with([' ', '\t']) {
            return None;
        }

        let (key, value) = line.split_once(':')?;
        let key = key.trim();
        if key.is_empty() || key.contains(char::is_whitespace) {
            return None;
        }
        current = Some(rows.len());
        rows.push(vec![cell(key), cell(&unquote(value.trim()))]);
    }

    if rows.is_empty() {
        return None;
    }
    Some(Block::Table(vec![Align::None; 2], rows, false))
}

/// 去掉值两侧成对的引号。
fn unquote(value: &str) -> String {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(value)
        .to_owned()
}

fn cell(text: &str) -> Inline {
    let mut inline = Inline::default();
    if !text.is_empty() {
        inline.push(text, Style::default());
    }
    inline
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(block: &Block) -> Vec<(String, String)> {
        let Block::Table(_, rows, false) = block else {
            panic!("应当是一张表");
        };
        rows.iter()
            .map(|row| (row[0].text.clone(), row[1].text.clone()))
            .collect()
    }

    #[test]
    fn simple_pairs_become_rows() {
        let block = table("title: 我的笔记\nstatus: '草稿'\n").unwrap();
        assert_eq!(
            rows(&block),
            vec![
                ("title".to_owned(), "我的笔记".to_owned()),
                ("status".to_owned(), "草稿".to_owned())
            ]
        );
    }

    #[test]
    fn a_list_under_a_key_is_joined() {
        let block = table("tags:\n  - 设计\n  - 测试\ncount: 2\n").unwrap();
        assert_eq!(
            rows(&block),
            vec![
                ("tags".to_owned(), "设计、测试".to_owned()),
                ("count".to_owned(), "2".to_owned())
            ]
        );
    }

    #[test]
    fn nested_mappings_fall_back_to_a_code_block() {
        assert!(table("meta:\n  author: 我\n").is_none());
    }
}
