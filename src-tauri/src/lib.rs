mod commands;
mod database;
mod models;
mod scheduler;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // 初始化数据库
            let db = database::Database::new(app.handle());
            db.init().expect("Database init failed");
            
            // 启动后台调度器
            scheduler::start_scheduler(app.handle().clone());
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_todos,
            commands::add_todo,
            commands::toggle_todo,
            commands::delete_todo
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
