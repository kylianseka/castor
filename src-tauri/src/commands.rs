#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri désérialise les arguments des commandes et injecte State par valeur"
)]

use std::sync::{Mutex, MutexGuard};

use chrono::{Local, NaiveDate, Utc};
use rusqlite::Connection;
use serde::Serialize;
use shared::{
    AppSettings, Context, ContextId, ContextInput, FocusSnapshot, FolderOpener, LocalResource,
    NewTask, OpenReport, ResourceId, ResourceKind, Task, TaskId, TasksChanged, TodayView, event,
};
use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::focus::{self, FocusSession, FocusState};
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

    pub fn db(&self) -> AppResult<MutexGuard<'_, Connection>> {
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

/// Nombre maximal de tâches proposées par la palette Ctrl+K.
const PALETTE_TASK_LIMIT: u32 = 500;

#[tauri::command]
pub fn list_open_tasks(state: State<'_, AppState>) -> AppResult<Vec<Task>> {
    db::tasks::list_open(&*state.db()?, PALETTE_TASK_LIMIT)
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
    let (resource, settings) = {
        let conn = state.db()?;
        (db::resources::get(&conn, id)?, db::settings::get(&conn)?)
    };
    launcher::open(&app, &resource, &settings)
}

/// Ouvre d'un coup toutes les ressources de la tâche (son « espace de travail »).
#[tauri::command]
pub fn open_task_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: TaskId,
) -> AppResult<OpenReport> {
    let (resources, settings) = {
        let conn = state.db()?;
        (
            db::resources::list_for_task(&conn, task_id)?,
            db::settings::get(&conn)?,
        )
    };
    if resources.is_empty() {
        return Err(AppError::Validation(
            "aucun dossier ni fichier n'est lié à cette tâche".to_owned(),
        ));
    }
    launcher::open_all(&app, &resources, &settings)
}

#[tauri::command]
pub fn create_context(
    app: AppHandle,
    state: State<'_, AppState>,
    input: ContextInput,
) -> AppResult<Context> {
    let context = db::contexts::create(&*state.db()?, &input)?;
    emit(&app, event::CONTEXTS_CHANGED, ())?;
    Ok(context)
}

#[tauri::command]
pub fn update_context(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ContextId,
    input: ContextInput,
) -> AppResult<Context> {
    let context = db::contexts::update(&*state.db()?, id, &input)?;
    emit(&app, event::CONTEXTS_CHANGED, ())?;
    Ok(context)
}

/// Supprime le contexte et ses tâches (cascade) : le frontend recharge les deux.
#[tauri::command]
pub fn delete_context(app: AppHandle, state: State<'_, AppState>, id: ContextId) -> AppResult<()> {
    db::contexts::delete(&*state.db()?, id)?;
    emit(&app, event::CONTEXTS_CHANGED, ())
}

#[tauri::command]
pub fn count_context_tasks(state: State<'_, AppState>, id: ContextId) -> AppResult<u32> {
    db::contexts::count_tasks(&*state.db()?, id)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    db::settings::get(&*state.db()?)
}

/// Enregistre les réglages. Le nouveau raccourci est activé avant l'écriture en base,
/// et rétabli si celle-ci échoue : réglage stocké et raccourci actif restent alignés.
#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> AppResult<AppSettings> {
    let mut wanted = settings;
    wanted.capture_shortcut = capture_window::normalize_shortcut(&wanted.capture_shortcut)?;
    if wanted.folder_opener == FolderOpener::VsCode && wanted.vscode_path.is_none() {
        wanted.vscode_path =
            launcher::detect_vscode().and_then(|path| path.to_str().map(str::to_owned));
    }

    let conn = state.db()?;
    let previous = db::settings::get(&conn)?;
    capture_window::replace_shortcut(&app, &previous.capture_shortcut, &wanted.capture_shortcut)?;
    let saved = match db::settings::update(&conn, &wanted) {
        Ok(saved) => saved,
        Err(err) => {
            capture_window::replace_shortcut(
                &app,
                &wanted.capture_shortcut,
                &previous.capture_shortcut,
            )?;
            return Err(err);
        }
    };
    drop(conn);
    emit(&app, event::SETTINGS_CHANGED, saved.clone())?;
    Ok(saved)
}

/// Sélecteur de `Code.exe` ; `None` si annulé. `async` car le sélecteur est bloquant.
#[tauri::command]
pub async fn pick_vscode_path(app: AppHandle) -> AppResult<Option<String>> {
    Ok(launcher::pick_executable(&app)?.and_then(|path| path.to_str().map(str::to_owned)))
}

/// Démarre un focus sur la tâche (remplace le focus en cours) et affiche la barre.
#[tauri::command]
pub fn start_focus(
    app: AppHandle,
    state: State<'_, AppState>,
    focus_state: State<'_, FocusState>,
    task_id: TaskId,
) -> AppResult<FocusSnapshot> {
    let (task, settings, done) = {
        let conn = state.db()?;
        (
            db::tasks::get(&conn, task_id)?,
            db::settings::get(&conn)?,
            db::pomodoro::count_for_task(&conn, task_id)?,
        )
    };
    let session = FocusSession::start(
        &task,
        settings.pomodoro_work_minutes,
        settings.pomodoro_break_minutes,
        done,
    );
    let snapshot = session.snapshot();
    *focus_state.lock()? = Some(session);
    focus::broadcast(&app, Some(snapshot.clone()))?;
    focus::show_bar(&app)?;
    if settings.focus_opens_workspace && !task.resources.is_empty() {
        // Un dossier déplacé ne doit pas empêcher le focus de démarrer : on le signale.
        let report = launcher::open_all(&app, &task.resources, &settings)?;
        if !report.missing.is_empty() {
            eprintln!("[focus] introuvable(s) : {}", report.missing.join(", "));
        }
    }
    Ok(snapshot)
}

#[tauri::command]
pub fn pause_focus(app: AppHandle, focus_state: State<'_, FocusState>) -> AppResult<()> {
    update_focus(&app, &focus_state, |session| session.set_paused(true))
}

#[tauri::command]
pub fn resume_focus(app: AppHandle, focus_state: State<'_, FocusState>) -> AppResult<()> {
    update_focus(&app, &focus_state, |session| session.set_paused(false))
}

#[tauri::command]
pub fn skip_break(app: AppHandle, focus_state: State<'_, FocusState>) -> AppResult<()> {
    update_focus(&app, &focus_state, FocusSession::skip_break)
}

/// Arrête le focus, masque la barre et ramène la fenêtre principale.
#[tauri::command]
pub fn stop_focus(app: AppHandle, focus_state: State<'_, FocusState>) -> AppResult<()> {
    focus_state.lock()?.take();
    focus::broadcast(&app, None)?;
    focus::hide_bar(&app)?;
    focus::restore_main(&app)
}

#[tauri::command]
pub fn get_focus_state(focus_state: State<'_, FocusState>) -> AppResult<Option<FocusSnapshot>> {
    Ok(focus_state.lock()?.as_ref().map(FocusSession::snapshot))
}

/// Réduit l'application à la barre de focus.
#[tauri::command]
pub fn show_focus_bar(app: AppHandle) -> AppResult<()> {
    focus::show_bar(&app)
}

/// Quitte la barre pour la fenêtre principale ; le minuteur continue.
#[tauri::command]
pub fn expand_focus(app: AppHandle) -> AppResult<()> {
    focus::hide_bar(&app)?;
    focus::restore_main(&app)?;
    emit(&app, event::FOCUS_EXPANDED, ())
}

fn update_focus(
    app: &AppHandle,
    focus_state: &FocusState,
    change: impl FnOnce(&mut FocusSession),
) -> AppResult<()> {
    let snapshot = {
        let mut guard = focus_state.lock()?;
        let Some(session) = guard.as_mut() else {
            return Err(AppError::Validation("aucun focus en cours".to_owned()));
        };
        change(session);
        session.snapshot()
    };
    focus::broadcast(app, Some(snapshot))
}

/// « Aujourd'hui » au sens de l'utilisateur : la date locale, pas la date UTC.
fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

/// Prévient toutes les fenêtres (principale, et plus tard la capture rapide)
/// qu'elles doivent recharger les tâches du contexte.
fn notify_tasks_changed(app: &AppHandle, context_id: ContextId) -> AppResult<()> {
    emit(app, event::TASKS_CHANGED, TasksChanged { context_id })
}

fn emit<T: Serialize + Clone>(app: &AppHandle, name: &str, payload: T) -> AppResult<()> {
    app.emit(name, payload)
        .map_err(|err| AppError::Event(err.to_string()))
}
