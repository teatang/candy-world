//! Candy World（糖果世界）Rust 核心库入口：
//! 组装 Tauri 插件、初始化 SQLite 数据库与应用状态、注册前后端 IPC 命令。

pub mod agent;
pub mod commands;
pub mod db;
pub mod error;
pub mod keyring_store;
pub mod llm;
pub mod models;
pub mod sculta_engine;
pub mod templates;

use crate::commands::AppState;
use crate::db::Database;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::Manager;

/// 启动 Candy World 桌面应用
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 使用 Tauri 标准跨平台应用数据目录存放 SQLite 与 GLB 缓存
            let data_dir = app.path().app_data_dir().expect("无法解析系统应用数据目录");
            std::fs::create_dir_all(&data_dir).expect("创建应用数据目录失败");

            let db_path = data_dir.join("candy_world.sqlite3");
            let db = Arc::new(Database::open(&db_path).expect("初始化 SQLite 数据库失败"));

            app.manage(AppState {
                db,
                data_dir,
                active_runs: Arc::new(Mutex::new(HashMap::new())),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::create_project,
            commands::get_project_detail,
            commands::update_project_meta,
            commands::delete_project,
            commands::list_templates,
            commands::run_sculta_code,
            commands::activate_version,
            commands::delete_version,
            commands::export_model_file,
            commands::cancel_active_run,
            commands::send_agent_prompt,
            commands::list_llm_providers,
            commands::upsert_llm_provider,
            commands::delete_llm_provider,
            commands::test_llm_provider,
            commands::get_agent_settings,
            commands::save_agent_settings,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Candy World Tauri 应用失败");
}
