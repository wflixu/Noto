//! 命令行参数的解析与用法说明，入口是 [`parse`] 与 [`usage`]。
//!
//! 不带参数时恢复上次的现场；给出目录或文件时打开它们，多个文件以第一个文件所在的目录作为项目。
//! 命令行上的 `文件:行[:列]` 跳到指定位置，行号和列号从 1 起。`-w`、`--wait` 在给出的文件的标签
//! 全部关闭后退出，供外部程序作为编辑器调用；`-` 读取标准输入；`-n`、`--new-instance` 不转交正在运行的 winc，由当前进程新建实例；`-a`、`--add` 把
//! 本机目录加到当前窗口的项目中。

use std::ffi::OsString;
use std::path::PathBuf;

use noto_editor::goto::{self, TargetPos};
use noto_i18n::t;

/// 命令行上要打开的一项目录或文件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// 目录或文件的路径。
    pub path: PathBuf,
    /// `文件:行[:列]` 等写法中的位置，打开后选中该处；未指定时为 `None`。
    pub pos: Option<TargetPos>,
}

impl Target {
    /// 创建不带位置的目标。
    pub fn path(path: PathBuf) -> Self {
        Self { path, pos: None }
    }
}

/// 解析后的命令行参数。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    /// 要打开的目录和文件，顺序与命令行一致。
    pub targets: Vec<Target>,
    /// `-a`、`--add`：把 `targets` 中的本机目录加到当前窗口的项目中。
    pub add: bool,
    /// `-w`、`--wait`：所有给出的文件的标签关闭后才退出。
    pub wait: bool,
    /// 是否读取标准输入（`-`）。
    pub stdin: bool,
    /// 是否只显示用法（`-h`、`--help`）。
    pub help: bool,
    /// 是否只显示版本号（`-v`、`--version`）。
    pub version: bool,
    /// `-n`、`--new-instance`：不交给正在运行的 winc，由当前进程新建实例；也不接收之后启动的
    /// winc 交来的目录和文件。
    pub new_instance: bool,
    /// 由命令行启动脚本（`bin/winc`、`bin/noto.cmd`）启动：窗口进程需要转到后台，命令才能立即返回
    /// （见 [`crate::shell_command::detach`]）。
    pub launcher: bool,
}

impl Args {
    /// 是否为一次性的临时打开（`--wait` 或读取标准输入）。
    ///
    /// 临时打开不恢复上次的现场，也不修改已保存的现场。
    pub fn one_off(&self) -> bool {
        self.wait || self.stdin
    }
}

/// 解析命令行参数（不含程序名）。
///
/// `-h`、`--help`、`-v`、`--version` 立即返回，不检查其后的参数。
///
/// # Errors
///
/// 出现无法识别的选项，或使用 `--wait` 但没有给出文件、也没有读取
/// 标准输入时，返回面向用户的错误说明（含用法）。
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut options = true;
    let mut distro = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if options {
            match arg.to_str() {
                Some("--") => {
                    options = false;
                    continue;
                }
                Some("-a" | "--add") => {
                    parsed.add = true;
                    continue;
                }
                Some("-w" | "--wait") => {
                    parsed.wait = true;
                    continue;
                }
                Some("-n" | "--new-instance") => {
                    parsed.new_instance = true;
                    continue;
                }
                // 一些工具按 `-g 文件:行[:列]` 调用编辑器；位置本来就写在参数里，标记无需处理。
                Some("-g" | "--goto") => continue,
                // 启动脚本传入的标记，不列入用法说明。
                Some(LAUNCHER_FLAG) => {
                    parsed.launcher = true;
                    continue;
                }
                // WSL 中的启动脚本传入发行版名称，不列入用法说明。
                Some("--wsl") => {
                    let Some(name) = args.next() else {
                        let message = t!("cmd-cli-wsl-needs-name");
                        return Err(format!("{message}\n\n{}", usage()));
                    };
                    distro = Some(name.to_string_lossy().into_owned());
                    continue;
                }
                Some("-") => {
                    parsed.stdin = true;
                    continue;
                }
                Some("-h" | "--help") => {
                    parsed.help = true;
                    return Ok(parsed);
                }
                Some("-v" | "--version") => {
                    parsed.version = true;
                    return Ok(parsed);
                }
                Some(flag) if flag.starts_with('-') => {
                    let message = t!("cmd-cli-unknown-option", flag = flag);
                    return Err(format!("{message}\n\n{}", usage()));
                }
                _ => {}
            }
        }
        // 系统打开 `winc://` 链接时把整个链接作为参数传进来（Windows、Linux）。
        let text = arg.to_string_lossy();
        let scheme = text.split_once("://").map(|(scheme, _)| scheme);
        if scheme.is_some_and(|s| s.eq_ignore_ascii_case(LINK_SCHEME)) {
            let Some(target) = link(&text) else {
                return Err(t!("cmd-cli-bad-link", link = text.as_ref()).to_owned());
            };
            parsed.targets.push(target);
            continue;
        }
        parsed.targets.push(target(arg));
    }
    if let Some(distro) = &distro {
        for target in &mut parsed.targets {
            let path = std::mem::take(&mut target.path);
            target.path = noto_editor::wsl::from_distro(distro, path);
        }
    }
    if parsed.add {
        if parsed.one_off() {
            return Err(t!("cmd-cli-add-conflicting-option").to_owned());
        }
        if parsed.targets.is_empty() {
            return Err(format!("{}\n\n{}", t!("cmd-cli-add-needs-folder"), usage()));
        }
    }
    let waits_for = !parsed.targets.is_empty();
    if parsed.wait && !waits_for && !parsed.stdin {
        return Err(format!("{}\n\n{}", t!("cmd-cli-wait-needs-file"), usage()));
    }
    Ok(parsed)
}

/// 命令行启动脚本传给程序的标记，见 [`Args::launcher`]。
pub const LAUNCHER_FLAG: &str = "--launcher";

/// 返回去掉启动脚本标记后的参数（`--` 之后的同名参数是文件名，保留）。
///
/// 窗口进程转到后台时使用：新进程收到这些参数，不会再次转移。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn without_launcher_flag(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut options = true;
    args.into_iter()
        .filter(|arg| {
            if arg == "--" {
                options = false;
            }
            !(options && arg == LAUNCHER_FLAG)
        })
        .collect()
}

/// 检查 `--add` 的路径是本机目录。
///
/// # Errors
///
/// `--add` 的路径不是本机目录时，返回面向用户的说明。
pub fn check_inputs(args: &Args) -> Result<(), String> {
    if args.add
        && let Some(target) = args.targets.iter().find(|target| {
            target.pos.is_some() || !noto_backend::fs::is_dir(&target.path)
        })
    {
        let path = target.path.display().to_string();
        return Err(t!("cmd-cli-add-not-folder", path = path).to_owned());
    }
    Ok(())
}

/// 返回命令行用法说明。
pub fn usage() -> String {
    t!("cmd-cli-usage").to_owned()
}

/// 路径 `path` 是否以分隔符结尾（`新目录/`）：这样写的是目录，不存在时不新建同名的文件。
pub(crate) fn names_folder(path: &std::path::Path) -> bool {
    let text = path.as_os_str().to_string_lossy();
    text.ends_with('/') || (cfg!(windows) && text.ends_with('\\'))
}

/// 打开文件或目录的链接的前缀，链接为 `winc://file/<绝对路径>[:行[:列]]`。
pub const LINK_SCHEME: &str = "winc";

/// 把 `winc://file/<绝对路径>[:位置]` 链接解析为要打开的 [`Target`]，位置的写法见 [`goto`]。
///
/// 路径按百分号编码解码；查询（`?`）忽略，路径末尾没有位置时片段可以是行号锚点（`#L10-L20`）。
/// Windows 路径写作 `winc://file/C:/目录/文件`。不是这种链接、路径不是绝对路径、是网络路径或
/// 解码后不是 UTF-8 时返回 `None`。
pub fn link(url: &str) -> Option<Target> {
    let (scheme, rest) = url.split_once("://")?;
    let rest = rest.strip_prefix("file")?;
    if !scheme.eq_ignore_ascii_case(LINK_SCHEME) || !rest.starts_with('/') {
        return None;
    }
    let (rest, fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let path = percent_decode(&rest[..rest.find('?').unwrap_or(rest.len())])?;
    // `/C:/…` 是 Windows 盘符路径，去掉开头的斜杠。
    let path = match path.as_bytes() {
        [b'/', drive, b':', ..] if drive.is_ascii_alphabetic() => path[1..].to_owned(),
        _ => path,
    };
    // 链接可以来自网页：不接受以两个分隔符开头的网络路径和设备路径（`//主机/共享`、
    // `\\?\…`），在 Windows 上查看它们是否存在就会向那台主机发起连接和身份验证。
    if noto_backend::names_host(&path) {
        return None;
    }
    let mut target = target(OsString::from(path));
    target.pos = target.pos.or_else(|| goto::parse_anchor(fragment));
    target.path.is_absolute().then_some(target)
}

/// 解码百分号编码（`%20` 为空格）；编码不完整或结果不是 UTF-8 时返回 `None`。
fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'%' {
            let hex = std::str::from_utf8(tail.get(..2)?).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            rest = &tail[2..];
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

/// 返回把 `target` 交给另一个 winc 进程时的参数：绝对路径，有位置时在后面写上位置（见
/// [`TargetPos::suffix`]）。
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub fn argument(target: &Target) -> OsString {
    let mut arg = OsString::from(crate::instance::absolute(&target.path));
    if let Some(pos) = target.pos {
        arg.push(pos.suffix());
    }
    arg
}

/// 把一个命令行参数解析为 [`Target`]，识别末尾的位置（写法见 [`goto`]）。
///
/// 仅当整个参数作为路径不存在、末尾是位置且前面的路径非空时才拆分，因此名字本身带冒号和数字的
/// 已有文件仍按原名打开。
#[allow(
    clippy::disallowed_methods,
    reason = "只访问本机：命令行参数是本机路径"
)]
fn target(arg: OsString) -> Target {
    let arg = match arg.to_str().and_then(unquoted).filter(|_| cfg!(windows)) {
        Some(path) => OsString::from(path),
        None => arg,
    };
    let whole = Target::path(PathBuf::from(&arg));
    let Some(text) = arg.to_str() else {
        return whole;
    };
    if whole.path.exists() {
        return whole;
    }
    match goto::split_position(text) {
        (path, Some(pos)) => Target {
            path: PathBuf::from(path),
            pos: Some(pos),
        },
        (_, None) => whole,
    }
}

/// 返回被 Windows 的命令行规则吃掉结尾反斜杠的路径 `text` 原来的写法；不是这种情况时返回
/// `None`。
///
/// 资源管理器把 `%V` 换成路径放在引号里传入；路径是盘符根目录时写成 `"C:\"`，其中的 `\"`
/// 按规则是一个引号，程序收到的是 `C:"`。引号不能出现在 Windows 的文件名里，结尾有引号的
/// 只能是这种情况。
fn unquoted(text: &str) -> Option<String> {
    let path = text.strip_suffix('"')?;
    (!path.is_empty() && !path.contains('"')).then(|| format!("{path}\\"))
}

#[cfg(test)]
mod tests;
