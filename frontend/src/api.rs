//! Wrappers typés autour de `invoke` et `listen` de Tauri.

use std::fmt;

use leptos::logging;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use shared::{
    Context, ContextId, LocalResource, NewTask, OpenReport, ResourceId, ResourceKind, Task, TaskId,
    TasksChanged, TodayView, args, command, event,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "window"], js_name = getCurrentWindow, catch)]
    fn tauri_current_window() -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn tauri_listen(
        event: &str,
        handler: &Closure<dyn FnMut(JsValue)>,
    ) -> Result<JsValue, JsValue>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    TauriUnavailable,
    Serialize(String),
    Backend(String),
    Deserialize(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TauriUnavailable => {
                write!(
                    f,
                    "runtime Tauri introuvable (page ouverte hors de l'application ?)"
                )
            }
            Self::Serialize(detail) => write!(f, "arguments invalides : {detail}"),
            Self::Backend(detail) => write!(f, "{detail}"),
            Self::Deserialize(detail) => write!(f, "réponse inattendue : {detail}"),
        }
    }
}

/// Sans `window.__TAURI__`, l'appel extern renverrait `undefined` au lieu d'une promesse
/// et lèverait une exception non capturée : on vérifie donc sa présence avant.
fn is_tauri_available() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__TAURI__"))
        .is_ok_and(|tauri| !tauri.is_undefined())
}

fn backend_error(err: &JsValue) -> ApiError {
    ApiError::Backend(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}

async fn invoke<A: Serialize, R: DeserializeOwned>(command: &str, args: &A) -> Result<R, ApiError> {
    if !is_tauri_available() {
        return Err(ApiError::TauriUnavailable);
    }
    let js_args =
        serde_wasm_bindgen::to_value(args).map_err(|err| ApiError::Serialize(err.to_string()))?;
    let value = tauri_invoke(command, js_args)
        .await
        .map_err(|err| backend_error(&err))?;
    serde_wasm_bindgen::from_value(value).map_err(|err| ApiError::Deserialize(err.to_string()))
}

#[derive(Serialize)]
struct NoArgs {}

pub async fn list_contexts() -> Result<Vec<Context>, ApiError> {
    invoke(command::LIST_CONTEXTS, &NoArgs {}).await
}

pub async fn list_tasks(context_id: ContextId) -> Result<Vec<Task>, ApiError> {
    invoke(command::LIST_TASKS, &args::ListTasks { context_id }).await
}

pub async fn create_task(input: NewTask) -> Result<Task, ApiError> {
    invoke(command::CREATE_TASK, &args::CreateTask { input }).await
}

pub async fn toggle_task_completed(id: TaskId) -> Result<Task, ApiError> {
    invoke(command::TOGGLE_TASK_COMPLETED, &args::ById { id }).await
}

pub async fn delete_task(id: TaskId) -> Result<(), ApiError> {
    invoke(command::DELETE_TASK, &args::ById { id }).await
}

pub async fn get_today() -> Result<TodayView, ApiError> {
    invoke(command::GET_TODAY, &NoArgs {}).await
}

pub async fn set_frog(id: TaskId) -> Result<Task, ApiError> {
    invoke(command::SET_FROG, &args::ById { id }).await
}

pub async fn clear_frog() -> Result<(), ApiError> {
    invoke(command::CLEAR_FROG, &NoArgs {}).await
}

pub async fn capture_task(input: String) -> Result<Task, ApiError> {
    invoke(command::CAPTURE_TASK, &args::CaptureTask { input }).await
}

pub async fn hide_capture_window() -> Result<(), ApiError> {
    invoke(command::HIDE_CAPTURE_WINDOW, &NoArgs {}).await
}

/// `None` si l'utilisateur ferme le sélecteur sans choisir.
pub async fn link_resource(
    task_id: TaskId,
    kind: ResourceKind,
) -> Result<Option<LocalResource>, ApiError> {
    invoke(
        command::LINK_RESOURCE,
        &args::LinkResource { task_id, kind },
    )
    .await
}

pub async fn relink_resource(id: ResourceId) -> Result<Option<LocalResource>, ApiError> {
    invoke(command::RELINK_RESOURCE, &args::ByResourceId { id }).await
}

pub async fn unlink_resource(id: ResourceId) -> Result<(), ApiError> {
    invoke(command::UNLINK_RESOURCE, &args::ByResourceId { id }).await
}

pub async fn open_resource(id: ResourceId) -> Result<(), ApiError> {
    invoke(command::OPEN_RESOURCE, &args::ByResourceId { id }).await
}

pub async fn open_task_workspace(task_id: TaskId) -> Result<OpenReport, ApiError> {
    invoke(command::OPEN_TASK_WORKSPACE, &args::ByTaskId { task_id }).await
}

/// Libellé de la fenêtre Tauri qui héberge cette page (`None` hors de Tauri).
pub fn current_window_label() -> Option<String> {
    if !is_tauri_available() {
        return None;
    }
    let current = tauri_current_window().ok()?;
    js_sys::Reflect::get(&current, &JsValue::from_str("label"))
        .ok()?
        .as_string()
}

/// Enveloppe des événements Tauri : seule la charge utile nous intéresse.
#[derive(Deserialize)]
struct EventEnvelope<T> {
    payload: T,
}

/// Abonne `callback` à l'événement `tasks-changed` pour toute la durée de vie de
/// l'application : la closure est volontairement conservée et jamais désabonnée.
pub async fn on_tasks_changed(
    mut callback: impl FnMut(TasksChanged) + 'static,
) -> Result<(), ApiError> {
    if !is_tauri_available() {
        return Err(ApiError::TauriUnavailable);
    }
    let handler =
        Closure::<dyn FnMut(JsValue)>::new(
            move |raw: JsValue| match serde_wasm_bindgen::from_value::<EventEnvelope<TasksChanged>>(
                raw,
            ) {
                Ok(envelope) => callback(envelope.payload),
                Err(err) => logging::error!("événement {} illisible : {err}", event::TASKS_CHANGED),
            },
        );
    tauri_listen(event::TASKS_CHANGED, &handler)
        .await
        .map_err(|err| backend_error(&err))?;
    handler.forget();
    Ok(())
}
