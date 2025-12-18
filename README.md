# LiteTodo - High Performance Windows Todo App

A lightweight, low-memory Todo application built with Tauri v2 (Rust) and React.

## Features
- **Low Memory**: Uses Rust background threads for timer logic, avoiding heavy JS event loops.
- **Persistence**: SQLite database (`data.db` stored in `%APPDATA%`).
- **Notifications**: Native Windows system notifications for reminders.
- **Modern UI**: React + TailwindCSS + Lucide Icons.

## Architecture
- **Backend**: Rust (`src-tauri`). Handles DB, System Tray, and Scheduling.
- **Frontend**: React (`src`). Handles UI and State (Zustand).

## Prerequisites
- Rust (latest stable)
- Node.js (v18+)
- VS Code (Recommended)

## Development

1. **Install Dependencies**
   ```bash
   npm install
   ```

2. **Run in Development Mode**
   ```bash
   npm run tauri dev
   ```

## Building for Windows

```bash
npm run tauri build
```
The output `.exe` and `.msi` will be in `src-tauri/target/release/bundle/msi/`.

## Key Files
- `src-tauri/src/scheduler.rs`: The background thread logic.
- `src-tauri/src/database.rs`: SQLite operations.
- `src/store/todoStore.ts`: Frontend state management.
