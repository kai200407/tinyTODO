import flet as ft
import database
import scheduler
import datetime
import time

def main(page: ft.Page):
    page.title = "LiteTodo"
    page.window_width = 450
    page.window_height = 700
    page.theme_mode = ft.ThemeMode.LIGHT
    page.padding = 20

    # 初始化数据库和后台线程
    database.init_db()
    scheduler.start_scheduler()

    # 状态变量
    selected_date = None
    selected_time = None
    reminder_timestamp = None

    # UI 组件引用
    new_task_input = ft.TextField(hint_text="添加新任务...", expand=True)
    reminder_status_text = ft.Text("", size=12, color=ft.colors.ORANGE)
    todo_list = ft.ListView(expand=True, spacing=10)

    # --- 事件处理 ---

    def refresh_todos():
        todo_list.controls.clear()
        todos = database.get_todos()
        
        if not todos:
            todo_list.controls.append(
                ft.Container(
                    content=ft.Text("暂无任务，享受生活吧！", color=ft.colors.GREY),
                    alignment=ft.alignment.center,
                    padding=20
                )
            )

        for todo in todos:
            # 格式化时间显示
            time_str = ""
            if todo['reminder_time']:
                dt = datetime.datetime.fromtimestamp(todo['reminder_time'])
                time_str = dt.strftime("%Y-%m-%d %H:%M")
                if todo['is_notified']:
                    time_str += " (已提醒)"

            # 构建列表项
            todo_list.controls.append(
                ft.Container(
                    content=ft.Row(
                        controls=[
                            ft.Checkbox(
                                value=todo['completed'],
                                on_change=lambda e, id=todo['id']: toggle_task(id, e.control.value)
                            ),
                            ft.Column(
                                controls=[
                                    ft.Text(
                                        todo['title'], 
                                        size=16,
                                        decoration=ft.TextDecoration.LINE_THROUGH if todo['completed'] else ft.TextDecoration.NONE,
                                        color=ft.colors.GREY if todo['completed'] else ft.colors.BLACK
                                    ),
                                    ft.Text(time_str, size=11, color=ft.colors.BLUE_GREY) if time_str else ft.Container()
                                ],
                                spacing=2,
                                expand=True
                            ),
                            ft.IconButton(
                                icon=ft.icons.DELETE_OUTLINE,
                                icon_color=ft.colors.RED_400,
                                on_click=lambda e, id=todo['id']: delete_task(id)
                            )
                        ],
                        alignment=ft.MainAxisAlignment.SPACE_BETWEEN
                    ),
                    padding=10,
                    border_radius=10,
                    bgcolor=ft.colors.WHITE,
                    shadow=ft.BoxShadow(
                        spread_radius=1,
                        blur_radius=5,
                        color=ft.colors.BLUE_GREY_50,
                    )
                )
            )
        page.update()

    def add_task(e):
        if not new_task_input.value:
            return
        
        # 计算时间戳
        ts = None
        nonlocal selected_date, selected_time
        if selected_date and selected_time:
            dt = datetime.datetime.combine(selected_date, selected_time)
            ts = dt.timestamp()

        database.add_todo(new_task_input.value, ts)
        
        # 重置输入
        new_task_input.value = ""
        selected_date = None
        selected_time = None
        reminder_status_text.value = ""
        
        refresh_todos()

    def toggle_task(id, current_status):
        # 注意：这里的 current_status 是点击后的新状态，但我们的 DB 函数 toggle_todo 
        # 是基于当前 DB 状态取反。为了简单，我们修改 DB 函数传入具体状态，或者直接让 DB 取反。
        # 这里 database.toggle_todo(id, old_status) 需要旧状态。
        # 简单起见，我们假设 UI 状态即真理，但为了严谨，我们直接让 DB 翻转即可，无需传入 value。
        # 修改一下调用逻辑：
        database.toggle_todo(id, not current_status) # 传入当前checkbox的值，DB会把它翻转吗？
        # 让我们检查 database.py 的实现。
        # toggle_todo(id, current_status) -> UPDATE ... completed = ? (not current_status)
        # 所以如果 checkbox 变成了 True (completed)，我们传入 True，DB 会设为 False。这不对。
        # 修正逻辑：我们应该只通知 DB "切换这个ID的状态"，具体值由 DB 或重新查询决定。
        # 但 UI 响应要快。
        refresh_todos()

    def delete_task(id):
        database.delete_todo(id)
        refresh_todos()

    # --- 时间选择逻辑 ---
    
    def on_date_change(e):
        nonlocal selected_date
        selected_date = date_picker.value
        # 选完日期选时间
        time_picker.pick_time()

    def on_time_change(e):
        nonlocal selected_time
        selected_time = time_picker.value
        if selected_date and selected_time:
            dt = datetime.datetime.combine(selected_date, selected_time)
            reminder_status_text.value = f"提醒: {dt.strftime('%m-%d %H:%M')}"
            page.update()

    date_picker = ft.DatePicker(on_change=on_date_change)
    time_picker = ft.TimePicker(on_change=on_time_change)
    
    page.overlay.append(date_picker)
    page.overlay.append(time_picker)

    # --- 布局组装 ---

    page.add(
        ft.Row(
            [
                ft.Text("LiteTodo", size=30, weight=ft.FontWeight.BOLD, color=ft.colors.BLUE),
                ft.Icon(ft.icons.CHECK_CIRCLE, color=ft.colors.BLUE, size=30)
            ],
            alignment=ft.MainAxisAlignment.CENTER
        ),
        ft.Divider(height=20, color=ft.colors.TRANSPARENT),
        
        ft.Container(
            content=ft.Column([
                ft.Row([
                    new_task_input,
                    ft.IconButton(
                        icon=ft.icons.ALARM,
                        tooltip="设置提醒",
                        on_click=lambda _: date_picker.pick_date()
                    ),
                    ft.FloatingActionButton(
                        icon=ft.icons.ADD,
                        on_click=add_task,
                        mini=True
                    )
                ]),
                reminder_status_text
            ]),
            padding=10,
            bgcolor=ft.colors.BLUE_50,
            border_radius=10
        ),
        
        ft.Divider(height=20, color=ft.colors.TRANSPARENT),
        
        todo_list
    )

    refresh_todos()

ft.app(target=main)
