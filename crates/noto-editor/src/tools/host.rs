//! 路径所在的主机：本机，或 Windows 上的某个 WSL 发行版。
//!
//! 在路径所在的主机上运行的程序使用该主机上的路径写法；WSL 的换算见 [`crate::wsl`]。

use std::path::PathBuf;

/// 在 Unix 主机（含 WSL 发行版）上按 `PATH` 查找参数中各程序的 `sh` 脚本，参数从 `$1` 起。
///
/// 每个程序输出一行：[`FOUND`] 加上 `command -v` 的结果，找不到时为空。一个进程查完一批，
/// 不必为每个程序各启动一次 shell。
pub(crate) const FIND_PROGRAMS: &str =
    r#"for n do printf 'noto-found:%s\n' "$(command -v -- "$n" 2>/dev/null)"; done"#;

/// [`FIND_PROGRAMS`] 输出的结果行的前缀：登录脚本可能先输出别的内容。
const FOUND: &str = "noto-found:";

/// 从 [`FIND_PROGRAMS`] 的输出中依次取出 `count` 个程序的路径；`accept` 不接受的结果（别名、
/// 函数、内建命令等）按找不到处理。结果行数不符时无法确定各行对应的程序，返回 `None`。
pub(crate) fn found_programs(
    output: &[u8],
    count: usize,
    accept: impl Fn(&str) -> bool,
) -> Option<Vec<Option<PathBuf>>> {
    let text = String::from_utf8_lossy(output);
    let found: Vec<_> = (text.lines())
        .filter_map(|line| line.strip_prefix(FOUND))
        .map(|path| {
            Some(path.trim())
                .filter(|path| accept(path))
                .map(PathBuf::from)
        })
        .collect();
    (found.len() == count).then_some(found)
}
