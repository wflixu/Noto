//! 配置文件：各平台的路径、JSON 解析、范围校验和写回。
//!
//! [`Config`] 是用户编写的用户级配置（各平台的路径见 [`config_path`]），项目级配置见
//! [`Config::load_project`]；[`State`] 是程序维护的运行状态，存在 [`state_path`] 指向的
//! `state.json` 中。写入都先写临时文件并落盘，再改名覆盖。

mod config;
pub mod files;
mod font;
mod json;
mod project;
mod state;
mod version;

pub use config::{
    AutoPair, AutoPairs, AutoSave, BackgroundFit, Backup, BracketGuides, Config, CursorStyle,
    FolderDrop, Imported, NO_TOOL, OutlinePosition, RenderWhitespace, Saved, SearchStyle,
    SmoothCaret, SplitPosition, StartupView, TextWidth, ThemeChoice, TreeSortOrder, VimClipboard,
    VimMapMode, VimMapping, config_path, export_config, import_config, project_config_path,
    themes_dir,
};
pub use font::{FontRequest, font_list, resolve_font, resolve_font_list};
pub use json::Json;
pub use project::{
    PROJECT_EXTENSION, PROJECT_EXTENSIONS, ProjectError, ProjectFolder, ProjectKind, idea_folders,
    is_project_file, parse_project, project_kind, read_project, write_project,
};
pub use state::writer as state_writer;
pub use state::{
    AuxKind, AuxPanel, AuxSearch, AuxSession, BADGE_COLORS, FilePlace, MAX_PLACES, MAX_RECENT,
    MAX_RECENT_FILES, MAX_SESSIONS, PaneNode, RECENT_IN_MENU, Session, SessionPane, SessionPanes,
    State, Tab, WindowFrame, state_path,
};
pub use version::compare_versions;
