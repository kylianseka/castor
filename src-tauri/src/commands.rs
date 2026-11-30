#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri désérialise les arguments des commandes et injecte State par valeur"
)]

use std::sync::{Mutex, MutexGuard};

use chrono::{Local, NaiveDate, Utc};
use rusqlite::Connection;
use shared::{
    Context, ContextId, LocalResource, NewTask, OpenReport, ResourceId, ResourceKind, Task, TaskId,
    TasksChanged, TodayView, event,
};
use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::{capture_window, db, launcher, quick_capture};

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

#[tauri::command]
pub fn get_today(state: State<'_, AppState>) -> AppResult<TodayView> {
    let today = local_today();
    let conn = state.db()?;
    db::today::expire_stale_frog(&conn, today)?;
    Ok(TodayView {
        frog: db::today::get_frog(&conn, today)?,
        tasks: db::today::list_due_today(&conn, today)?,
    })
}

#[tauri::command]
pub fn set_frog(app: AppHandle, state: State<'_, AppState>, id: TaskId) -> AppResult<Task> {
    let task = {
        let mut conn = state.db()?;
        db::today::set_frog(&mut conn, id, local_today())?
    };
    notify_tasks_changed(&app, task.context_id)?;
    Ok(task)
}

#[tauri::command]
pub fn clear_frog(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let cleared = db::today::clear_frog(&*state.db()?, local_today())?;
    match cleared {
        Some(task) => notify_tasks_changed(&app, task.context_id),
        None => Ok(()),
    }
}

/// Crée une tâche depuis la saisie rapide, puis referme la fenêtre de capture.
#[tauri::command]
pub fn capture_task(app: AppHandle, state: State<'_, AppState>, input: String) -> AppResult<Task> {
    let task = {
        let conn = state.db()?;
        let contexts = db::contexts::list(&conn)?;
        let new_task =
            quick_capture::build_new_task(&input, Local::now().naive_local(), &contexts)?;
        db::tasks::create(&conn, &new_task, Utc::now())?
    };
    notify_tasks_changed(&app, task.context_id)?;
    capture_window::hide(&app)?;
    Ok(task)
}

#[tauri::command]
pub fn hide_capture_window(app: AppHandle) -> AppResult<()> {
    capture_window::hide(&app)
}

/// Lie un dossier ou un fichier choisi dans le sélecteur natif ; `None` si annulé.
/// `async` car le sélecteur est bloquant et ne doit pas geler le thread principal.
#[tauri::command]
pub async fn link_resource(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: TaskId,
    kind: ResourceKind,
) -> AppResult<Option<LocalResource>> {
    let Some(path) = launcher::pick(&app, kind)? else {
        return Ok(None);
    };
    let (resource, context_id) = {
        let conn = state.db()?;
        let resource = db::resources::create(&conn, task_id, kind, &path)?;
        (resource, db::tasks::get(&conn, task_id)?.context_id)
    };
    notify_tasks_changed(&app, context_id)?;
    Ok(Some(resource))
}

/// Repointe un lien cassé : le sélecteur s'ouvre sur le même type de ressource.
#[tauri::command]
pub async fn relink_resource(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ResourceId,
) -> AppResult<Option<LocalResource>> {
    let kind = db::resources::get(&*state.db()?, id)?.kind;
    let Some(path) = launcher::pick(&app, kind)? else {
        return Ok(None);
    };
    let (resource, context_id) = {
        let conn = state.db()?;
        let resource = db::resources::update_path(&conn, id, &path)?;
        let context_id = db::tasks::get(&conn, resource.task_id)?.context_id;
        (resource, context_id)
    };
    notify_tasks_changed(&app, context_id)?;
    Ok(Some(resource))
}

#[tauri::command]
pub fn unlink_resource(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ResourceId,
) -> AppResult<()> {
    let context_id = {
        let conn = state.db()?;
        let task_id = db::resources::delete(&conn, id)?;
        db::tasks::get(&conn, task_id)?.context_id
    };
    notify_tasks_changed(&app, context_id)
}

#[tauri::command]
pub fn open_resource(app: AppHandle, state: State<'_, AppState>, id: ResourceId) -> AppResult<()> {
    let resource = db::resources::get(&*state.db()?, id)?;
    launcher::open(&app, &resource)
}

/// Ouvre d'un coup toutes les ressources de la tâche (son « espace de travail »).
#[tauri::command]
pub fn open_task_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: TaskId,
) -> AppResult<OpenReport> {
    let resources = db::resources::list_for_task(&*state.db()?, task_id)?;
    if resources.is_empty() {
        return Err(AppError::Validation(
            "aucun dossier ni fichier n'est lié à cette tâche".to_owned(),
        ));
    }
    launcher::open_all(&app, &resources)
}

/// « Aujourd'hui » au sens de l'utilisateur : la date locale, pas la date UTC.
fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

/// Prévient toutes les fenêtres (principale, et plus tard la capture rapide)
/// qu'elles doivent recharger les tâches du contexte.
fn notify_tasks_changed(app: &AppHandle, context_id: ContextId) -> AppResult<()> {
    app.emit(event::TASKS_CHANGED, TasksChanged { context_id })
        .map_err(|err| AppError::Event(err.to_string()))
}
