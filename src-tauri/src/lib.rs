// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(unused_imports, unused_variables, dead_code, unused_mut)]

mod cmds;
mod util;

use env_logger::Env;
use log::info;

pub fn run() {
    env_logger::init_from_env(Env::default().default_filter_or("debug"));
    info!("initializing noto");

    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            cmds::fs::fs_list_dir,
            cmds::fs::fs_read_file_binary,
            cmds::fs::fs_read_file_text,
            cmds::fs::fs_create_file,
            cmds::fs::fs_write_file_binary,
            cmds::fs::fs_write_file_text,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
