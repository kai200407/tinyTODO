import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import { Todo } from '../types';
import { listen } from '@tauri-apps/api/event';

interface TodoState {
    todos: Todo[];
    fetchTodos: () => Promise<void>;
    addTodo: (title: string, reminderTime?: number) => Promise<void>;
    toggleTodo: (id: number) => Promise<void>;
    deleteTodo: (id: number) => Promise<void>;
}

export const useTodoStore = create<TodoState>((set, get) => ({
    todos: [],

    fetchTodos: async () => {
        try {
            const todos = await invoke<Todo[]>('get_todos');
            set({ todos });
        } catch (e) {
            console.error('Failed to fetch todos', e);
        }
    },

    addTodo: async (title, reminderTime) => {
        try {
            await invoke('add_todo', { title, reminderTime });
            get().fetchTodos();
        } catch (e) {
            console.error('Failed to add todo', e);
        }
    },

    toggleTodo: async (id) => {
        try {
            await invoke('toggle_todo', { id });
            get().fetchTodos();
        } catch (e) {
            console.error('Failed to toggle todo', e);
        }
    },

    deleteTodo: async (id) => {
        try {
            await invoke('delete_todo', { id });
            get().fetchTodos();
        } catch (e) {
            console.error('Failed to delete todo', e);
        }
    }
}));

// 监听后端发来的刷新事件 (例如定时器触发后)
listen('refresh-todos', () => {
    useTodoStore.getState().fetchTodos();
});
