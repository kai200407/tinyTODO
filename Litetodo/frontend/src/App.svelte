<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { Todo } from './types/todo';

  let todos = $state<Todo[]>([]);
  let showAddModal = $state(false);
  let searchQuery = $state('');

  let newTodo = $state({
    title: '',
    description: '',
    priority: 'medium' as 'low' | 'medium' | 'high',
    due_date: ''
  });

  onMount(async () => {
    await loadTodos();
  });

  async function loadTodos() {
    try {
      todos = await invoke<Todo[]>('get_todos');
    } catch (e) {
      console.error('Failed to load todos:', e);
    }
  }

  async function addTodo() {
    if (!newTodo.title.trim()) return;

    try {
      await invoke('add_todo', {
        title: newTodo.title,
        description: newTodo.description || null,
        priority: newTodo.priority,
        dueDate: newTodo.due_date || null
      });
      newTodo = { title: '', description: '', priority: 'medium', due_date: '' };
      showAddModal = false;
      await loadTodos();
    } catch (e) {
      console.error('Failed to add todo:', e);
    }
  }

  async function toggleTodo(todo: Todo) {
    try {
      await invoke('update_todo', {
        id: todo.id,
        completed: !todo.completed
      });
      await loadTodos();
    } catch (e) {
      console.error('Failed to update todo:', e);
    }
  }

  async function deleteTodo(id: number) {
    try {
      await invoke('delete_todo', { id });
      await loadTodos();
    } catch (e) {
      console.error('Failed to delete todo:', e);
    }
  }

  const filteredTodos = $derived(
    todos.filter(t =>
      t.title.toLowerCase().includes(searchQuery.toLowerCase()) ||
      t.description?.toLowerCase().includes(searchQuery.toLowerCase())
    )
  );

  const stats = $derived({
    total: todos.length,
    completed: todos.filter(t => t.completed).length,
    pending: todos.filter(t => !t.completed).length
  });
</script>

<div class="app">
  <header class="header">
    <h1 class="title">TinyTodo</h1>
    <div class="stats">
      <span class="stat">{stats.pending} pending</span>
      <span class="stat">{stats.completed} done</span>
    </div>
  </header>

  <div class="search-bar">
    <input type="text" placeholder="Search todos..." bind:value={searchQuery} class="search-input" />
    <button class="btn-add" onclick={() => showAddModal = true}>+</button>
  </div>

  <div class="todo-list">
    {#each filteredTodos as todo (todo.id)}
      <div class="todo-item" class:completed={todo.completed}>
        <div class="todo-left">
          <input
            type="checkbox"
            class="checkbox"
            checked={todo.completed}
            onchange={() => toggleTodo(todo)}
          />
          <div class="todo-content">
            <div class="todo-title">{todo.title}</div>
            {#if todo.description}
              <div class="todo-desc">{todo.description}</div>
            {/if}
            <div class="todo-meta">
              <span class="priority priority-{todo.priority}">{todo.priority}</span>
              {#if todo.due_date}
                <span class="due-date">{todo.due_date}</span>
              {/if}
            </div>
          </div>
        </div>
        <button class="btn-delete" onclick={() => deleteTodo(todo.id!)}>&times;</button>
      </div>
    {:else}
      <div class="empty">No todos yet. Add one to get started!</div>
    {/each}
  </div>
</div>

{#if showAddModal}
  <div class="modal-overlay" onclick={(e) => e.target === e.currentTarget && (showAddModal = false)}>
    <div class="modal">
      <h2>Add New Todo</h2>
      <div class="form-group">
        <input type="text" placeholder="Title *" bind:value={newTodo.title} class="input" />
      </div>
      <div class="form-group">
        <textarea placeholder="Description" bind:value={newTodo.description} class="textarea"></textarea>
      </div>
      <div class="form-group">
        <select bind:value={newTodo.priority} class="select">
          <option value="low">Low Priority</option>
          <option value="medium">Medium Priority</option>
          <option value="high">High Priority</option>
        </select>
      </div>
      <div class="form-group">
        <input type="date" bind:value={newTodo.due_date} class="input" />
      </div>
      <div class="modal-actions">
        <button class="btn-cancel" onclick={() => showAddModal = false}>Cancel</button>
        <button class="btn-primary" onclick={addTodo}>Add Todo</button>
      </div>
    </div>
  </div>
{/if}

<style>
  :global(:root) {
    --bg: #ffffff;
    --text: #1a1a1a;
    --text-muted: #999;
    --border: #e5e5e5;
    --primary: #007aff;
    --danger: #ff3b30;
    --success: #34c759;
    --warning: #ff9500;
  }

  :global(body) {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background: #f5f5f5;
  }

  .app {
    width: 100%;
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--bg);
  }

  .header {
    padding: 20px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
  }

  .title {
    margin: 0 0 10px 0;
    font-size: 24px;
    font-weight: 600;
    color: var(--text);
  }

  .stats {
    display: flex;
    gap: 15px;
  }

  .stat {
    font-size: 13px;
    color: var(--text-muted);
  }

  .search-bar {
    display: flex;
    gap: 10px;
    padding: 15px 20px;
    border-bottom: 1px solid var(--border);
  }

  .search-input {
    flex: 1;
    padding: 10px 15px;
    border: 1px solid var(--border);
    border-radius: 8px;
    font-size: 14px;
    outline: none;
  }

  .search-input:focus {
    border-color: var(--primary);
  }

  .btn-add {
    width: 40px;
    height: 40px;
    border: none;
    background: var(--primary);
    color: white;
    border-radius: 8px;
    font-size: 24px;
    cursor: pointer;
  }

  .todo-list {
    flex: 1;
    overflow-y: auto;
    padding: 10px 20px;
  }

  .todo-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 15px;
    margin-bottom: 8px;
    background: #fafafa;
    border-radius: 8px;
    border: 1px solid var(--border);
  }

  .todo-item.completed {
    opacity: 0.6;
  }

  .todo-left {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    flex: 1;
  }

  .checkbox {
    width: 20px;
    height: 20px;
    margin-top: 2px;
    cursor: pointer;
    accent-color: var(--primary);
  }

  .todo-content {
    flex: 1;
  }

  .todo-title {
    font-size: 15px;
    font-weight: 500;
    color: var(--text);
  }

  .todo-item.completed .todo-title {
    text-decoration: line-through;
  }

  .todo-desc {
    font-size: 13px;
    color: var(--text-muted);
    margin-top: 4px;
  }

  .todo-meta {
    display: flex;
    gap: 8px;
    margin-top: 6px;
  }

  .priority {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 4px;
    text-transform: uppercase;
  }

  .priority-low { background: #e8f5e9; color: #2e7d32; }
  .priority-medium { background: #fff3e0; color: #e65100; }
  .priority-high { background: #ffebee; color: #c62828; }

  .due-date {
    font-size: 11px;
    color: var(--text-muted);
  }

  .btn-delete {
    width: 28px;
    height: 28px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 20px;
    cursor: pointer;
    border-radius: 4px;
  }

  .btn-delete:hover {
    background: #ffebee;
    color: var(--danger);
  }

  .empty {
    text-align: center;
    color: var(--text-muted);
    margin-top: 60px;
  }

  .modal-overlay {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0,0,0,0.4);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    background: var(--bg);
    padding: 24px;
    border-radius: 12px;
    width: 350px;
    box-shadow: 0 10px 40px rgba(0,0,0,0.1);
  }

  .modal h2 {
    margin: 0 0 20px 0;
    font-size: 18px;
    color: var(--text);
  }

  .form-group {
    margin-bottom: 15px;
  }

  .input, .textarea, .select {
    width: 100%;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    font-size: 14px;
    font-family: inherit;
    box-sizing: border-box;
    outline: none;
  }

  .textarea {
    min-height: 80px;
    resize: vertical;
  }

  .input:focus, .textarea:focus, .select:focus {
    border-color: var(--primary);
  }

  .modal-actions {
    display: flex;
    gap: 10px;
    margin-top: 20px;
  }

  .btn-cancel {
    flex: 1;
    padding: 10px;
    border: 1px solid var(--border);
    background: transparent;
    border-radius: 8px;
    cursor: pointer;
  }

  .btn-primary {
    flex: 1;
    padding: 10px;
    border: none;
    background: var(--primary);
    color: white;
    border-radius: 8px;
    cursor: pointer;
  }
</style>
