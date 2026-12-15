//! 路径的显示与比较：相对写法，以及 Windows 网络路径的识别。

use std::borrow::Cow;
use std::path::Path;

/// 是否 `path` 以两个路径分隔符开头：Windows 的网络路径（`\\主机\共享`）和设备路径（`\\?\…`）。
///
/// 来自链接、文档内容的路径是这种形式时不应访问：Windows 上查看它是否存在就会向那台主机发起
/// 连接和身份验证。
pub fn names_host(path: &str) -> bool {
    let separator = |c: char| c == '/' || c == '\\';
    path.chars().take(2).filter(|c| separator(*c)).count() == 2
}

/// 返回 `path` 的显示写法。
///
/// 不构成有效 UTF-8 的字节显示为替换字符，结果只用于显示。
pub fn native_lossy(path: &Path) -> Cow<'_, str> {
    path.to_string_lossy()
}

/// 返回 `path` 相对于目录 `root` 的写法；不在 `root` 之下时返回 `None`，就是 `root` 本身时为空
/// 字符串。
pub fn relative_lossy(path: &Path, root: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    Some(relative.to_string_lossy().into_owned())
}
