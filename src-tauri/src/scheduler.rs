use crate::database::Database;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::Manager;
use tauri_plugin_notification::NotificationExt;

pub fn start_scheduler(app_handle: tauri::AppHandle) {
    // 将 app_handle 克隆一份传入线程
    let handle = app_handle.clone();
    
    thread::spawn(move || {
        loop {
            // 实例化数据库连接 (SQLite 连接开销极小，可以每次循环创建，或者使用连接池)
            // 为了代码简单且线程安全，这里每次通过路径重新连接是安全的
            let db = Database::new(&handle);

            match db.get_due_reminders() {
                Ok(todos) => {
                    for todo in todos {
                        if let Some(id) = todo.id {
                            // 1. 发送系统通知
                            let _ = handle.notification()
                                .builder()
                                .title("任务提醒")
                                .body(&todo.title)
                                .show();
                            
                            // 2. 标记数据库为已提醒
                            let _ = db.mark_as_notified(id);

                            // 3. 可选：发送事件给前端刷新 UI
                            let _ = handle.emit("refresh-todos", ());
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Scheduler Error: {}", e);
                }
            }

            // 休眠 2 秒，降低 CPU 占用
            thread::sleep(Duration::from_secs(2));
        }
    });
}
