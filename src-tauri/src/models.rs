use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: Option<i64>,
    pub title: String,
    pub completed: bool,
    // 存储为 Unix Timestamp (i64)，如果为 null 则表示无提醒
    pub reminder_time: Option<i64>, 
    // 是否已经提醒过，防止重复弹窗
    pub is_notified: bool,
    pub created_at: i64,
}
