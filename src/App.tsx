import { useEffect, useState } from 'react';
import { useTodoStore } from './store/todoStore';
import { Trash2, Bell, BellOff, CheckCircle, Circle } from 'lucide-react';
import { format } from 'date-fns';

function App() {
    const { todos, fetchTodos, addTodo, toggleTodo, deleteTodo } = useTodoStore();
    const [input, setInput] = useState('');
    const [reminder, setReminder] = useState('');

    useEffect(() => {
        fetchTodos();
    }, []);

    const handleAdd = async () => {
        if (!input.trim()) return;

        let reminderTimestamp: number | undefined = undefined;
        if (reminder) {
            reminderTimestamp = Math.floor(new Date(reminder).getTime() / 1000);
        }

        await addTodo(input, reminderTimestamp);
        setInput('');
        setReminder('');
    };

    return (
        <div className="min-h-screen bg-gray-50 text-gray-900 p-8 font-sans">
            <div className="max-w-2xl mx-auto bg-white rounded-xl shadow-lg overflow-hidden">

                {/* Header */}
                <div className="bg-blue-600 p-6">
                    <h1 className="text-2xl font-bold text-white">Lite Todo</h1>
                    <p className="text-blue-100 text-sm mt-1">高性能 / 低内存 / 极致体验</p>
                </div>

                {/* Input Area */}
                <div className="p-6 border-b border-gray-100 bg-gray-50/50">
                    <div className="flex flex-col gap-3">
                        <input
                            type="text"
                            value={input}
                            onChange={(e) => setInput(e.target.value)}
                            placeholder="添加一个新的待办事项..."
                            className="w-full px-4 py-3 rounded-lg border border-gray-200 focus:outline-none focus:ring-2 focus:ring-blue-500 transition-all"
                            onKeyDown={(e) => e.key === 'Enter' && handleAdd()}
                        />

                        <div className="flex gap-3">
                            <input
                                type="datetime-local"
                                value={reminder}
                                onChange={(e) => setReminder(e.target.value)}
                                className="px-4 py-2 rounded-lg border border-gray-200 text-sm text-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            />
                            <button
                                onClick={handleAdd}
                                className="ml-auto px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white font-medium rounded-lg transition-colors"
                            >
                                添加任务
                            </button>
                        </div>
                    </div>
                </div>

                {/* Todo List */}
                <div className="divide-y divide-gray-100 max-h-[60vh] overflow-y-auto">
                    {todos.length === 0 && (
                        <div className="p-8 text-center text-gray-400">
                            暂无待办事项，享受你的闲暇时光吧！
                        </div>
                    )}

                    {todos.map((todo) => (
                        <div key={todo.id} className="group flex items-center p-4 hover:bg-gray-50 transition-colors">
                            <button
                                onClick={() => toggleTodo(todo.id)}
                                className="flex-shrink-0 text-gray-400 hover:text-blue-600 transition-colors"
                            >
                                {todo.completed ? (
                                    <CheckCircle className="w-6 h-6 text-green-500" />
                                ) : (
                                    <Circle className="w-6 h-6" />
                                )}
                            </button>

                            <div className="ml-4 flex-1">
                                <p className={`text-base ${todo.completed ? 'text-gray-400 line-through' : 'text-gray-800'}`}>
                                    {todo.title}
                                </p>
                                {todo.reminder_time && (
                                    <div className="flex items-center gap-1 mt-1 text-xs text-orange-500">
                                        <Bell className="w-3 h-3" />
                                        {format(new Date(todo.reminder_time * 1000), 'yyyy/MM/dd HH:mm')}
                                        {todo.is_notified && <span className="text-gray-400 ml-1">(已提醒)</span>}
                                    </div>
                                )}
                            </div>

                            <button
                                onClick={() => deleteTodo(todo.id)}
                                className="opacity-0 group-hover:opacity-100 p-2 text-gray-300 hover:text-red-500 hover:bg-red-50 rounded-full transition-all"
                            >
                                <Trash2 className="w-5 h-5" />
                            </button>
                        </div>
                    ))}
                </div>
            </div>
        </div>
    );
}

export default App;
