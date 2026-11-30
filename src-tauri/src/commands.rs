#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri désérialise les arguments des commandes et injecte State par valeur"
)]

use std::sync::{Mutex, MutexGuard};

use chrono::Utc;
use rusqlite::Connection;
use shared::{Context, ContextId, NewTask, Task, TaskId, TasksChanged, event};
use tauri::{AppHandle, Emitter, State};

use crate::db;
use crate::error::{AppError, AppResult};

/// État partagé : une seule connexion SQLite, sérialisée par un mutex.
pub struct AppState {
    db: Mutex<Connection>,
}

impl AppState {
    pub fn new(conn: Connection) -> Self {
        Self {
            db: Mutex::new(conn),
        }
    }

    fn db(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.db.lock().map_err(|_| AppError::LockPoisoned)
    }
}

#[tauri::command]
pub fn list_contexts(state: State<'_, AppState>) -> AppResult<Vec<Context>> {
    db::contexts::list(&*state.db()?)
}

#[tauri::command]
pub fn list_tasks(state: State<'_, AppState>, context_id: ContextId) -> AppResult<Vec<Task>> {
    db::tasks::list_by_context(&*state.db()?, context_id)
}

#[tauri::command]
pub fn create_task(app: AppHandle, state: State<'_, AppState>, input: NewTask) -> AppResult<Task> {
    let task = db::tasks::create(&*state.db()?, &input, Utc::now())?;
    notify_tasks_changed(&app, task.context_id)?;
    Ok(task)
}

#[tauri::command]
pub fn toggle_task_completed(
    app: AppHandle,
    state: State<'_, AppState>,
    id: TaskId,
) -> AppResult<Task> {
    let task = db::tasks::toggle_completed(&*state.db()?, id)?;
    notify_tasks_changed(&app, task.context_id)?;
    Ok(task)
}

#[tauri::command]
pub fn delete_task(app: AppHandle, state: State<'_, AppState>, id: TaskId) -> AppResult<()> {
    let context_id = db::tasks::delete(&*state.db()?, id)?;
    notify_tasks_changed(&app, context_id)
}

/// Prévient toutes les fenêtres (principale, et plus tard la capture rapide)
/// qu'elles doivent recharger les tâches du contexte.
fn notify_tasks_changed(app: &AppHandle, context_id: ContextId) -> AppResult<()> {
    app.emit(event::TASKS_CHANGED, TasksChanged { context_id })
        .map_err(|err| AppError::Event(err.to_string()))
}
