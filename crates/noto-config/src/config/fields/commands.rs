//! 按语言给出命令的设置：格式化与修复命令（每种语言一条）。

use super::*;

/// 把「语言 → 命令」的对象（`format.commands`、`format.fixCommands`）读入 `out`，无法理解的地方
/// 记入 `problems`，文案中用 `name` 指代这一项。
///
/// 命令去掉首尾空白，空字符串视为没写，自动选择工具。`false` 表示不用工具，读作 [`NO_TOOL`]。
/// 两个键指向同一种语言时（如 `JSON` 和 `json`），按键名排序后靠后的一条生效。
pub(super) fn read_commands(
    value: &Json,
    name: &str,
    out: &mut BTreeMap<String, String>,
    problems: &mut Vec<String>,
) {
    let Some(commands) = value.as_object() else {
        problems.push(t!("config-not-object", name = name));
        return;
    };
    for (language, command) in commands {
        let Some(id) = language_id(language, name, problems) else {
            continue;
        };
        let command = match command.as_str().map(str::trim) {
            Some("") => continue,
            Some(command) => command.to_owned(),
            None if command.as_bool() == Some(false) => NO_TOOL.to_owned(),
            None => {
                problems.push(t!("config-not-string", name = format!("{name}.{language}")));
                continue;
            }
        };
        if out.insert(id, command).is_some() {
            let language = language.as_str();
            problems.push(t!(
                "config-duplicate-language",
                name = name,
                language = language
            ));
        }
    }
}

/// 把「语言 → 命令」写成 JSON 对象，[`NO_TOOL`] 写成 `false`。没有命令时返回 `None`，不写出。
pub(super) fn commands_json(commands: &BTreeMap<String, String>) -> Option<Json> {
    let pairs = commands.iter().map(|(id, command)| {
        let value = match command.as_str() {
            NO_TOOL => Json::Bool(false),
            command => Json::String(command.to_owned()),
        };
        (id.as_str(), value)
    });
    (!commands.is_empty()).then(|| Json::object(pairs))
}

