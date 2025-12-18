import time
import threading
from plyer import notification
import database

def check_reminders_loop():
    while True:
        try:
            due_items = database.get_due_reminders()
            for item in due_items:
                todo_id = item[0]
                title = item[1]
                
                # 发送系统通知
                try:
                    notification.notify(
                        title='任务提醒',
                        message=title,
                        app_name='LiteTodo',
                        timeout=10
                    )
                except Exception as e:
                    print(f"Notification failed: {e}")

                # 标记为已提醒
                database.mark_as_notified(todo_id)
            
        except Exception as e:
            print(f"Scheduler error: {e}")
        
        # 每 2 秒检查一次，省 CPU
        time.sleep(2)

def start_scheduler():
    thread = threading.Thread(target=check_reminders_loop, daemon=True)
    thread.start()
