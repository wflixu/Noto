//! 现场在状态文件中的写法和读法。

use std::path::PathBuf;

use super::aux_layout::{aux_json, read_aux};
use super::chosen::{chosen_json, read_chosen};
use super::places::read_views;
use super::{
    Json, Session, Tab, panes_json, read_panes, window_frame, window_json,
};

/// 返回现场 `session` 在状态文件中的写法。
pub(super) fn session_json(session: &Session) -> Json {
    let path = |p: &PathBuf| Json::String(p.to_string_lossy().into_owned());
    let tab = |tab: &Tab| match tab {
        Tab::File(file) => path(file),
        Tab::Untitled(name) => Json::object(vec![("untitled", Json::String(name.clone()))]),
    };
    let mut items = vec![("files", Json::Array(session.tabs.iter().map(tab).collect()))];
    if !session.folder.as_os_str().is_empty() {
        items.insert(0, ("folder", path(&session.folder)));
    }
    if let Some(active) = session.active {
        items.push(("active", Json::Number(active as f64)));
    }
    if !session.bookmarks.is_empty() {
        let files = session.bookmarks.iter().map(|(file, lines)| {
            let lines = lines.iter().map(|&l| Json::Number(l as f64)).collect();
            (file.to_string_lossy().into_owned(), Json::Array(lines))
        });
        items.push(("bookmarks", Json::Object(files.collect())));
    }
    if !session.folds.is_empty() {
        let files = session.folds.iter().map(|(file, blocks)| {
            let pair = |&(start, end): &(usize, usize)| {
                Json::Array(vec![Json::Number(start as f64), Json::Number(end as f64)])
            };
            let blocks = blocks.iter().map(pair).collect();
            (file.to_string_lossy().into_owned(), Json::Array(blocks))
        });
        items.push(("folds", Json::Object(files.collect())));
    }
    if !session.outline.is_empty() {
        let files = session.outline.iter().map(|(file, symbols)| {
            let symbols = symbols.iter().cloned().map(Json::String).collect();
            (file.to_string_lossy().into_owned(), Json::Array(symbols))
        });
        items.push(("outline", Json::Object(files.collect())));
    }
    if !session.folders.is_empty() {
        let folders = session.folders.iter().map(&path);
        items.push(("folders", Json::Array(folders.collect())));
    }
    if session.readonly_all {
        items.push(("readOnlyAll", Json::Bool(true)));
    }
    if !session.readonly.is_empty() {
        let files = session.readonly.iter().map(&path);
        items.push(("readOnly", Json::Array(files.collect())));
    }
    items.extend(chosen_json(&session.languages).map(|json| ("languages", json)));
    items.extend(chosen_json(&session.encodings).map(|json| ("encodings", json)));
    if let Some(name) = &session.name {
        items.push(("name", Json::String(name.clone())));
    }
    if let Some(project) = &session.project {
        items.push(("project", path(project)));
    }
    // 展开是默认状态，不写。
    if session.sidebar_hidden {
        items.push(("sidebarHidden", Json::Bool(true)));
    }
    if let Some(frame) = &session.window {
        items.push(("window", window_json(frame)));
    }
    if let Some(panes) = &session.panes {
        items.push(("panes", panes_json(panes)));
    }
    if let Some(aux) = &session.aux {
        items.push(("aux", aux_json(aux)));
    }
    Json::object(items)
}

/// 读出状态文件中的一个现场；`folder` 是它所属的目录，没有打开目录的窗口的现场为空路径。
///
/// 早先各目录的现场里记的阅读位置放进 `earlier`，由调用方并入 `places`。
pub(super) fn read_session(
    value: &Json,
    folder: PathBuf,
    earlier: &mut Vec<(PathBuf, (usize, f32))>,
) -> Option<Session> {
    let s = value.as_object()?;
    let tabs: Vec<Tab> = s
        .get("files")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(read_tab)
        .collect();
    let active = s
        .get("active")
        .and_then(Json::as_number)
        .filter(|n| *n >= 0.0 && n.fract() == 0.0)
        .map(|n| n as usize)
        .filter(|&i| i < tabs.len());
    let bookmarks = s
        .get("bookmarks")
        .and_then(Json::as_object)
        .map(|files| {
            files
                .iter()
                .filter(|(path, _)| !path.is_empty())
                .map(|(path, lines)| {
                    let lines = lines
                        .as_array()
                        .unwrap_or_default()
                        .iter()
                        .filter_map(Json::as_number)
                        .filter(|n| *n >= 0.0 && n.fract() == 0.0)
                        .map(|n| n as usize)
                        .collect();
                    (PathBuf::from(path), lines)
                })
                .filter(|(_, lines): &(PathBuf, Vec<usize>)| !lines.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let folds = s
        .get("folds")
        .and_then(Json::as_object)
        .map(|files| {
            let line = |n: &Json| {
                let n = n.as_number().filter(|n| *n >= 0.0 && n.fract() == 0.0)?;
                Some(n as usize)
            };
            let block = |pair: &Json| match pair.as_array()? {
                [start, end] => Some((line(start)?, line(end)?)),
                _ => None,
            };
            files
                .iter()
                .filter(|(path, _)| !path.is_empty())
                .map(|(path, blocks)| {
                    let blocks = blocks.as_array().unwrap_or_default();
                    let blocks = blocks.iter().filter_map(block);
                    (PathBuf::from(path), blocks.filter(|(s, e)| s < e).collect())
                })
                .filter(|(_, blocks): &(PathBuf, Vec<(usize, usize)>)| !blocks.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let outline = s
        .get("outline")
        .and_then(Json::as_object)
        .map(|files| {
            files
                .iter()
                .filter(|(path, _)| !path.is_empty())
                .map(|(path, symbols)| {
                    let symbols = symbols
                        .as_array()
                        .unwrap_or_default()
                        .iter()
                        .filter_map(Json::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect();
                    (PathBuf::from(path), symbols)
                })
                .filter(|(_, symbols): &(PathBuf, Vec<String>)| !symbols.is_empty())
                .collect()
        })
        .unwrap_or_default();
    // 早先各目录的现场里记的阅读位置：并入 `places`。
    for key in ["pdfPlaces", "bookPlaces"] {
        earlier.extend(read_views(s.get(key)));
    }
    let folders = (s
        .get("folders")
        .and_then(Json::as_array)
        .into_iter()
        .flatten())
    .filter_map(Json::as_str)
    .map(PathBuf::from)
    .collect();
    let readonly = (s
        .get("readOnly")
        .and_then(Json::as_array)
        .into_iter()
        .flatten())
    .filter_map(Json::as_str)
    .map(PathBuf::from)
    .collect();
    Some(Session {
        folder,
        tabs,
        active,
        bookmarks,
        outline,
        folds,
        folders,
        readonly,
        languages: read_chosen(s, "languages"),
        encodings: read_chosen(s, "encodings"),
        readonly_all: s.get("readOnlyAll").and_then(Json::as_bool) == Some(true),
        name: s.get("name").and_then(Json::as_str).map(str::to_owned),
        project: s.get("project").and_then(Json::as_str).map(PathBuf::from),
        sidebar_hidden: (s.get("sidebarHidden").and_then(Json::as_bool)).unwrap_or(false),
        window: (s.get("window").and_then(Json::as_object)).and_then(window_frame),
        panes: s.get("panes").and_then(read_panes),
        aux: read_aux(s),
    })
}

/// 读出现场中的一个标签：已保存的文件写成路径字符串，未保存过的新文件写成
/// `{"untitled": 备份文件名}`。
fn read_tab(value: &Json) -> Option<Tab> {
    if let Some(path) = value.as_str() {
        return (!path.is_empty()).then(|| Tab::File(PathBuf::from(path)));
    }
    let name = value.as_object()?.get("untitled")?.as_str()?;
    (!name.is_empty()).then(|| Tab::Untitled(name.to_owned()))
}
