//! 诊断条目使用的位置与级别类型。
//!
//! 运行命令得到的诊断用它描述位置和级别。

use std::ops::Range as CharRange;

use ropey::Rope;

/// 位置的列所用的编码。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PositionEncoding {
    /// 按 Unicode 标量计列，与编辑器的字符偏移一致。
    Utf32,
    /// 按 UTF-16 代码单元计列。
    #[default]
    Utf16,
}

/// 行和列，从 0 起。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    /// 行号。
    pub line: usize,
    /// 以 [`PositionEncoding`] 计算的列。
    pub character: usize,
}

/// 诊断的半开范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagnosticRange {
    /// 起点。
    pub start: Position,
    /// 终点。
    pub end: Position,
}

impl PositionEncoding {
    /// 将字符偏移转换为位置。落在 CRLF 中间或超出全文时返回 `None`。
    pub fn position(self, text: &Rope, offset: usize) -> Option<Position> {
        if offset > text.len_chars()
            || (offset > 0
                && text.get_char(offset) == Some('\n')
                && text.get_char(offset - 1) == Some('\r'))
        {
            return None;
        }
        let line = text.char_to_line(offset);
        let start = text.line_to_char(line);
        let character = match self {
            Self::Utf32 => offset - start,
            Self::Utf16 => text.char_to_utf16_cu(offset) - text.char_to_utf16_cu(start),
        };
        Some(Position { line, character })
    }

    /// 将位置转换为字符偏移。列超出行尾时取行尾，代理对中间的位置无效。
    ///
    /// 行号不小于总行数时取全文末尾。
    pub fn offset(self, text: &Rope, pos: Position) -> Option<usize> {
        if pos.line >= text.len_lines() {
            return Some(text.len_chars());
        }
        let start = text.try_line_to_char(pos.line).ok()?;
        let line = text.get_line(pos.line)?;
        let mut end = start + line.len_chars();
        if end > start && text.get_char(end - 1) == Some('\n') {
            end -= 1;
        }
        if end > start && text.get_char(end - 1) == Some('\r') {
            end -= 1;
        }
        match self {
            Self::Utf32 => Some(start + pos.character.min(end - start)),
            Self::Utf16 => {
                let base = text.char_to_utf16_cu(start);
                let units = base + pos.character.min(text.char_to_utf16_cu(end) - base);
                let offset = text.utf16_cu_to_char(units);
                (text.char_to_utf16_cu(offset) == units).then_some(offset)
            }
        }
    }

    /// 将范围转换为字符范围。
    pub fn char_range(self, text: &Rope, range: DiagnosticRange) -> Option<CharRange<usize>> {
        let start = self.offset(text, range.start)?;
        let end = self.offset(text, range.end)?;
        (range.start <= range.end && start <= end).then_some(start..end)
    }
}

/// 一条诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// 诊断范围。
    pub range: DiagnosticRange,
    /// 级别。
    pub severity: Option<Severity>,
    /// 诊断说明。
    pub message: String,
    /// 诊断来源。
    pub source: Option<String>,
    /// 诊断编号的显示文本。
    pub code: Option<String>,
    /// 诊断的附加标记。
    pub tags: DiagnosticTags,
}

/// 诊断的附加标记。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DiagnosticTags {
    /// 范围内的代码未被使用。
    pub unnecessary: bool,
    /// 范围内的代码已弃用。
    pub deprecated: bool,
}

/// 诊断级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// 错误。
    Error,
    /// 警告。
    Warning,
    /// 信息。
    Information,
    /// 提示。
    Hint,
}
