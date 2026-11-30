//! Ouverture des ressources locales et sélection via les dialogues natifs Windows.
//!
//! Les chemins sont transmis à `ShellExecuteW` comme paramètres (via le plugin opener),
//! jamais concaténés dans une ligne de commande shell.

use std::path::{Path, PathBuf};

use rfd::FileDialog;
use shared::{LocalResource, OpenReport, ResourceKind, window};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::error::{AppError, AppResult};

/// Ouvre une ressource avec son application par défaut (Explorateur pour un dossier).
pub fn open(app: &AppHandle, resource: &LocalResource) -> AppResult<()> {
    if !Path::new(&resource.path).exists() {
        return Err(AppError::ResourceMissing(resource.path.clone()));
    }
    app.opener()
        .open_path(&resource.path, None::<&str>)
        .map_err(|err| AppError::Launch(format!("{} : {err}", resource.path)))
}

/// Ouvre toutes les ressources présentes et liste celles qui ont disparu.
pub fn open_all(app: &AppHandle, resources: &[LocalResource]) -> AppResult<OpenReport> {
    let mut report = OpenReport {
        opened: 0,
        missing: Vec::new(),
    };
    for resource in resources {
        match open(app, resource) {
            Ok(()) => report.opened += 1,
            Err(AppError::ResourceMissing(path)) => report.missing.push(path),
            Err(err) => return Err(err),
        }
    }
    Ok(report)
}

/// Ouvre le sélecteur natif ; `None` si l'utilisateur annule.
///
/// Bloquant : à appeler depuis une commande `async`, jamais depuis le thread principal.
pub fn pick(app: &AppHandle, kind: ResourceKind) -> AppResult<Option<PathBuf>> {
    let main = app
        .get_webview_window(window::MAIN)
        .ok_or_else(|| AppError::Window(format!("fenêtre « {} » introuvable", window::MAIN)))?;
    // Rattaché à la fenêtre principale pour rester au premier plan et modal.
    let dialog = FileDialog::new().set_parent(&main);
    Ok(match kind {
        ResourceKind::Folder => dialog.set_title("Lier un dossier").pick_folder(),
        ResourceKind::File => dialog.set_title("Lier un fichier").pick_file(),
    })
}
