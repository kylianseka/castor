//! Fenêtre de capture rapide, ouverte par le raccourci global Ctrl+Shift+Espace.

use shared::window;
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::{
    Builder, Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

use crate::error::{AppError, AppResult};

fn capture_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space)
}

/// Plugin qui affiche la fenêtre de capture à chaque appui sur le raccourci.
pub fn shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    Builder::new()
        .with_handler(|app, shortcut, event| {
            if *shortcut == capture_shortcut()
                && event.state() == ShortcutState::Pressed
                && let Err(err) = show(app)
            {
                eprintln!("[capture] ouverture impossible : {err}");
            }
        })
        .build()
}

/// Enregistre le raccourci global. Un échec (raccourci déjà pris par un autre
/// programme, poste verrouillé) n'empêche pas l'application de démarrer.
pub fn register_shortcut(app: &AppHandle) {
    if let Err(err) = app.global_shortcut().register(capture_shortcut()) {
        eprintln!("[capture] raccourci Ctrl+Shift+Espace indisponible : {err}");
    }
}

pub fn show(app: &AppHandle) -> AppResult<()> {
    let capture = window(app)?;
    capture.center().map_err(window_error)?;
    capture.show().map_err(window_error)?;
    capture.set_focus().map_err(window_error)
}

pub fn hide(app: &AppHandle) -> AppResult<()> {
    window(app)?.hide().map_err(window_error)
}

fn window(app: &AppHandle) -> AppResult<WebviewWindow> {
    app.get_webview_window(window::CAPTURE)
        .ok_or_else(|| AppError::Window(format!("fenêtre « {} » introuvable", window::CAPTURE)))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "utilisée comme `map_err`, qui fournit l'erreur par valeur"
)]
fn window_error(err: tauri::Error) -> AppError {
    AppError::Window(err.to_string())
}
