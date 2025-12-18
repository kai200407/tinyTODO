use crate::models::Todo;
use rusqlite::{params, Connection, Result};
use std::path::Path;
use chrono::Utc;

pub struct Database {
    db_path: String,
}

impl Database {
    pub fn new(app_handle: &tauri::AppHandle) -> Self {
        // 在 Windows 上，这将解析为 %APPDATA%/com.lite-todo/data.db
        let app_dir = app_handle.path().app_data_dir().unwrap();
        if !app_dir.exists() {
            std::fs::create_dir_all(&app_dir).unwrap();
        }
        let db_path = app_dir.join("data.db").to_str().unwrap().to_string();
        
        let db = Database { db_path };
        db.init().expect("Failed to init database");
        db
    }

    fn connect(&self) -> Result<Connection> {
        Connection::open(&self.db_path)
    }

    pub fn init(&self) -> Result<()> {
        let conn = self.connect()?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS todos (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                completed BOOLEAN NOT NULL DEFAULT 0,
                reminder_time INTEGER,
                is_notified BOOLEAN NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    pub fn get_todos(&self) -> Result<Vec<Todo>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare("SELECT id, title, completed, reminder_time, is_notified, created_at FROM todos ORDER BY created_at DESC")?;
        let todo_iter = stmt.query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                title: row.get(1)?,
                completed: row.get(2)?,
                reminder_time: row.get(3)?,
                is_notified: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;

        let mut todos = Vec::new();
        for todo in todo_iter {
            todos.push(todo?);
        }
        Ok(todos)
    }

    pub fn add_todo(&self, title: &str, reminder_time: Option<i64>) -> Result<()> {
        let conn = self.connect()?;
        let now = Utc::now().timestamp();
        conn.execute(
            "INSERT INTO todos (title, completed, reminder_time, is_notified, created_at) VALUES (?1, 0, ?2, 0, ?3)",
            params![title, reminder_time, now],
        )?;
        Ok(())
    }

    pub fn toggle_todo(&self, id: i64) -> Result<()> {
        let conn = self.connect()?;
        // 切换完成状态
        conn.execute(
            "UPDATE todos SET completed = NOT completed WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    pub fn delete_todo(&self, id: i64) -> Result<()> {
        let conn = self.connect()?;
        conn.execute("DELETE FROM todos WHERE id = ?1", params![id])?;
        Ok(())
    }

    // --- 调度器专用 ---

    // 获取所有到期但未提醒的任务
    pub fn get_due_reminders(&self) -> Result<Vec<Todo>> {
        let conn = self.connect()?;
        let now = Utc::now().timestamp();
        
        // 逻辑：提醒时间 <= 当前时间 AND 未提醒 AND 未完成
        let mut stmt = conn.prepare(
            "SELECT id, title, completed, reminder_time, is_notified, created_at 
             FROM todos 
             WHERE reminder_time IS NOT NULL 
             AND reminder_time <= ?1 
             AND is_notified = 0 
             AND completed = 0"
        )?;
        
        let todo_iter = stmt.query_map(params![now], |row| {
            Ok(Todo {
                id: row.get(0)?,
                title: row.get(1)?,
                completed: row.get(2)?,
                reminder_time: row.get(3)?,
                is_notified: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;

        let mut todos = Vec::new();
        for todo in todo_iter {
            todos.push(todo?);
        }
        Ok(todos)
    }

    // 标记为已提醒
    pub fn mark_as_notified(&self, id: i64) -> Result<()> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE todos SET is_notified = 1 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }
}
