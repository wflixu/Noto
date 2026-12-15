//! 在 `PATH` 中查找程序的测试：只考虑绝对路径的目录、Windows 上按 `PATHEXT` 补扩展名。

use super::*;
#[cfg(unix)]
use crate::test_util::scratch;
#[cfg(unix)]
use crate::tools::format::tests::fake_tool;

/// 验证 `PATH` 中相对路径的目录被忽略：其含义随当前目录而变，可能指向项目自带的同名程序。
/// 查找与清单给出相同的结果。
#[cfg(unix)] // 用不带扩展名的脚本冒充工具；Windows 上程序要带 PATHEXT 中的扩展名
#[test]
fn relative_path_directories_are_ignored() {
    let root = scratch("relative-path");
    let bin = root.join("bin");
    let tool = fake_tool(&bin, "prettier", "cat");
    // 从当前目录出发、指向同一目录的相对路径。
    let cwd = std::env::current_dir().unwrap();
    let up = "../".repeat(cwd.components().count() - 1);
    let relative = Path::new(&up).join(bin.strip_prefix("/").unwrap());
    assert!(relative.join("prettier").is_file());
    let cases = [
        (std::env::join_paths([&relative]).unwrap(), None),
        (std::env::join_paths([&relative, &bin]).unwrap(), Some(tool)),
    ];
    for (path, expected) in cases {
        assert_eq!(find_in_path("prettier", Some(&path)), expected, "{path:?}");
        let shell = Shell::with_vars(vec![("PATH".into(), path.clone())]);
        assert_eq!(shell.peek("prettier"), Some(expected.clone()), "{path:?}");
        assert_eq!(shell.find("prettier"), expected, "{path:?}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn windows_finds_the_path_variable_whatever_its_case() {
    let vars: Vars = vec![
        ("Other".into(), "x".into()),
        ("Path".into(), "C:\\Git\\cmd".into()),
    ];
    assert_eq!(path_value(&vars, true), Some(OsStr::new("C:\\Git\\cmd")));
    assert_eq!(path_value(&vars, false), None);
}

#[test]
fn windows_programs_are_looked_up_with_their_extensions() {
    assert_eq!(
        windows_names("prettier", ".COM;.EXE;.BAT;.CMD;.VBS"),
        [
            "prettier.com",
            "prettier.exe",
            "prettier.bat",
            "prettier.cmd",
            "prettier.vbs"
        ]
    );
    assert_eq!(windows_names("x", ";;EXE;.Cmd"), ["x.cmd"]);
    // 其他系统上就是程序名本身。
    if cfg!(not(windows)) {
        assert_eq!(file_names("prettier", None), ["prettier"]);
    }
}

