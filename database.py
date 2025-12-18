import sqlite3
import time
import os

DB_FILE = "todos.db"

def get_connection():
    return sqlite3.connect(DB_FILE)

def init_db():
    conn = get_connection()
    cursor = conn.cursor()
    cursor.execute("""
        CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            completed BOOLEAN NOT NULL DEFAULT 0,
            reminder_time REAL,
            is_notified BOOLEAN NOT NULL DEFAULT 0,
            created_at REAL NOT NULL
        )
    """)
    conn.commit()
    conn.close()

def add_todo(title, reminder_time=None):
    conn = get_connection()
    cursor = conn.cursor()
    created_at = time.time()
    cursor.execute(
        "INSERT INTO todos (title, completed, reminder_time, is_notified, created_at) VALUES (?, 0, ?, 0, ?)",
        (title, reminder_time, created_at)
    )
    conn.commit()
    conn.close()

def get_todos():
    conn = get_connection()
    cursor = conn.cursor()
    # 按创建时间倒序
    cursor.execute("SELECT id, title, completed, reminder_time, is_notified FROM todos ORDER BY created_at DESC")
    rows = cursor.fetchall()
    conn.close()
    
    todos = []
    for row in rows:
        todos.append({
            "id": row[0],
            "title": row[1],
            "completed": bool(row[2]),
            "reminder_time": row[3],
            "is_notified": bool(row[4])
        })
    return todos

def toggle_todo(todo_id, current_status):
    conn = get_connection()
    cursor = conn.cursor()
    cursor.execute("UPDATE todos SET completed = ? WHERE id = ?", (not current_status, todo_id))
    conn.commit()
    conn.close()

def delete_todo(todo_id):
    conn = get_connection()
    cursor = conn.cursor()
    cursor.execute("DELETE FROM todos WHERE id = ?", (todo_id,))
    conn.commit()
    conn.close()

# --- 调度器使用 ---

def get_due_reminders():
    conn = get_connection()
    cursor = conn.cursor()
    now = time.time()
    # 查找：有提醒时间 且 时间已到 且 未提醒 且 未完成
    cursor.execute("""
        SELECT id, title FROM todos 
        WHERE reminder_time IS NOT NULL 
        AND reminder_time <= ? 
        AND is_notified = 0 
        AND completed = 0
    """, (now,))
    rows = cursor.fetchall()
    conn.close()
    return rows

def mark_as_notified(todo_id):
    conn = get_connection()
    cursor = conn.cursor()
    cursor.execute("UPDATE todos SET is_notified = 1 WHERE id = ?", (todo_id,))
    conn.commit()
    conn.close()
