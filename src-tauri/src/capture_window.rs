//! Fenêtre de capture rapide, ouverte par un raccourci global configurable
//! (Ctrl+Shift+Espace par défaut).

use shared::window;
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::{
    Builder, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

use crate::error::{AppError, AppResult};

/// Plugin qui affiche la fenêtre de capture. Un seul raccourci est enregistré
/// à la fois, celui de la capture : inutile de distinguer lequel a été pressé.
pub fn shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed
                && let Err(err) = show(app)
            {
                eprintln!("[capture] ouverture impossible : {err}");
            }
        })
        .build()
}

/// Valide un raccourci (`control+shift+KeyK`) et renvoie sa forme canonique.
/// Un modificateur Ctrl, Alt ou Win est exigé : une touche seule détournerait la frappe.
pub fn normalize_shortcut(raw: &str) -> AppResult<String> {
    let shortcut = parse(raw)?;
    Ok(shortcut.into_string())
}

/// Enregistre le raccourci global. Échoue s'il est déjà pris par un autre programme.
pub fn register_shortcut(app: &AppHandle, raw: &str) -> AppResult<()> {
    app.global_shortcut()
        .register(parse(raw)?)
        .map_err(|err| AppError::Shortcut(format!("« {raw} » indisponible : {err}")))
}

/// Remplace le raccourci : le nouveau est enregistré d'abord, l'ancien n'est
/// libéré qu'en cas de succès, pour ne jamais rester sans raccourci.
pub fn replace_shortcut(app: &AppHandle, old: &str, new: &str) -> AppResult<()> {
    if old == new {
        return Ok(());
    }
    register_shortcut(app, new)?;
    if let Ok(previous) = parse(old)
        && let Err(err) = app.global_shortcut().unregister(previous)
    {
        // L'ancien n'était peut-être pas enregistré (conflit au démarrage) : sans gravité.
        eprintln!("[capture] libération de « {old} » impossible : {err}");
    }
    Ok(())
}

pub fn show(app: &AppHandle) -> AppResult<()> {
    let capture = capture_window(app)?;
    capture.center().map_err(window_error)?;
    capture.show().map_err(window_error)?;
    capture.set_focus().map_err(window_error)
}

pub fn hide(app: &AppHandle) -> AppResult<()> {
    capture_window(app)?.hide().map_err(window_error)
}

fn parse(raw: &str) -> AppResult<Shortcut> {
    let shortcut: Shortcut = raw
        .parse()
        .map_err(|err| AppError::Validation(format!("raccourci « {raw} » invalide : {err}")))?;
    if !shortcut
        .mods
        .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
    {
        return Err(AppError::Validation(format!(
            "le raccourci « {raw} » doit contenir Ctrl, Alt ou Win"
        )));
    }
    Ok(shortcut)
}

fn capture_window(app: &AppHandle) -> AppResult<WebviewWindow> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_normalized_to_the_canonical_form() {
        assert_eq!(
            normalize_shortcut("control+shift+Space").expect("valide"),
            "shift+control+Space"
        );
        assert_eq!(
            normalize_shortcut("ctrl+alt+KeyK").expect("valide"),
            "control+alt+KeyK"
        );
    }

    #[test]
    fn shortcuts_without_strong_modifier_or_unknown_keys_are_rejected() {
        for invalid in ["KeyK", "shift+KeyK", "control+Inconnue", "", "control+"] {
            assert!(
                matches!(normalize_shortcut(invalid), Err(AppError::Validation(_))),
                "{invalid} aurait dû être refusé"
            );
        }
    }
}
