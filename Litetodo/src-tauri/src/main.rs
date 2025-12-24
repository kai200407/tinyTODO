#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    id: Option<i64>,
    title: String,
    description: Option<String>,
    completed: bool,
    priority: String, // low, medium, high
    due_date: Option<String>,
    created_at: String,
}

struct DbState(Mutex<Connection>);

fn init_db(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            completed INTEGER NOT NULL DEFAULT 0,
            priority TEXT NOT NULL DEFAULT 'medium',
            due_date TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;
    Ok(())
}

fn get_db_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tinytodo")
        .join("todos.db")
}

#[tauri::command]
async fn get_todos(state: State<'_, DbState>) -> Result<Vec<Todo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, title, description, completed, priority, due_date, created_at FROM todos ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;

    let todos = stmt
        .query_map([], |row| {
            Ok(Todo {
                id: Some(row.get(0)?),
                title: row.get(1)?,
                description: row.get(2)?,
                completed: row.get::<_, i32>(3)? == 1,
                priority: row.get(4)?,
                due_date: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?
        .into_iter()
        .flatten()
        .collect();

    Ok(todos)
}

#[tauri::command]
async fn add_todo(
    title: String,
    description: Option<String>,
    priority: String,
    due_date: Option<String>,
    state: State<'_, DbState>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO todos (title, description, priority, due_date) VALUES (?1, ?2, ?3, ?4)",
        params![title, description, priority, due_date],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
async fn update_todo(
    id: i64,
    title: Option<String>,
    description: Option<String>,
    completed: Option<bool>,
    priority: Option<String>,
    due_date: Option<String>,
    state: State<'_, DbState>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(title) = title {
        conn.execute("UPDATE todos SET title = ?1 WHERE id = ?2", params![title, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(description) = description {
        conn.execute(
            "UPDATE todos SET description = ?1 WHERE id = ?2",
            params![description, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(completed) = completed {
        conn.execute(
            "UPDATE todos SET completed = ?1 WHERE id = ?2",
            params![if completed { 1 } else { 0 }, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(priority) = priority {
        conn.execute(
            "UPDATE todos SET priority = ?1 WHERE id = ?2",
            params![priority, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(due_date) = due_date {
        conn.execute(
            "UPDATE todos SET due_date = ?1 WHERE id = ?2",
            params![due_date, id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
async fn delete_todo(id: i64, state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM todos WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_path = get_db_path();
    let db_dir = db_path.parent().unwrap();
    std::fs::create_dir_all(db_dir).unwrap();

    let conn = Connection::open(db_path).unwrap();
    init_db(&conn).unwrap();

    tauri::Builder::default()
        .manage(DbState(Mutex::new(conn)))
        .invoke_handler(tauri::generate_handler![
            get_todos,
            add_todo,
            update_todo,
            delete_todo
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
