use crate::database::Database;
use crate::models::Todo;
use tauri::{AppHandle, command};

#[command]
pub fn get_todos(app_handle: AppHandle) -> Result<Vec<Todo>, String> {
    let db = Database::new(&app_handle);
    db.get_todos().map_err(|e| e.to_string())
}

#[command]
pub fn add_todo(app_handle: AppHandle, title: String, reminder_time: Option<i64>) -> Result<(), String> {
    let db = Database::new(&app_handle);
    db.add_todo(&title, reminder_time).map_err(|e| e.to_string())
}

#[command]
pub fn toggle_todo(app_handle: AppHandle, id: i64) -> Result<(), String> {
    let db = Database::new(&app_handle);
    db.toggle_todo(id).map_err(|e| e.to_string())
}

#[command]
pub fn delete_todo(app_handle: AppHandle, id: i64) -> Result<(), String> {
    let db = Database::new(&app_handle);
    db.delete_todo(id).map_err(|e| e.to_string())
}
