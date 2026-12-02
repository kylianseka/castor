//! Ouverture des ressources locales et sélection via les dialogues natifs Windows.
//!
//! Aucun shell n'est jamais invoqué : les chemins sont passés à `ShellExecuteW`
//! (plugin opener) ou à `Code.exe` comme arguments de processus.

use std::path::{Path, PathBuf};
use std::process::Command;

use rfd::FileDialog;
use shared::{AppSettings, FolderOpener, LocalResource, OpenReport, ResourceKind, window};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

use crate::error::{AppError, AppResult};

/// Ouvre une ressource : les dossiers avec l'application choisie dans les réglages,
/// les fichiers avec leur application par défaut.
pub fn open(app: &AppHandle, resource: &LocalResource, settings: &AppSettings) -> AppResult<()> {
    if !Path::new(&resource.path).exists() {
        return Err(AppError::ResourceMissing(resource.path.clone()));
    }
    if resource.kind == ResourceKind::Folder && settings.folder_opener == FolderOpener::VsCode {
        let code = vscode_executable(settings)?;
        return Command::new(&code)
            .arg(&resource.path)
            .spawn()
            .map(drop)
            .map_err(|err| AppError::Launch(format!("{} : {err}", code.display())));
    }
    app.opener()
        .open_path(&resource.path, None::<&str>)
        .map_err(|err| AppError::Launch(format!("{} : {err}", resource.path)))
}

/// Ouvre toutes les ressources présentes et liste celles qui ont disparu.
pub fn open_all(
    app: &AppHandle,
    resources: &[LocalResource],
    settings: &AppSettings,
) -> AppResult<OpenReport> {
    let mut report = OpenReport {
        opened: 0,
        missing: Vec::new(),
    };
    for resource in resources {
        match open(app, resource, settings) {
            Ok(()) => report.opened += 1,
            Err(AppError::ResourceMissing(path)) => report.missing.push(path),
            Err(err) => return Err(err),
        }
    }
    Ok(report)
}

/// Emplacements d'installation habituels de VS Code (utilisateur, puis machine).
pub fn detect_vscode() -> Option<PathBuf> {
    [
        ("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"),
        ("ProgramFiles", r"Microsoft VS Code\Code.exe"),
    ]
    .into_iter()
    .filter_map(|(variable, relative)| {
        std::env::var_os(variable).map(|base| PathBuf::from(base).join(relative))
    })
    .find(|candidate| candidate.exists())
}

fn vscode_executable(settings: &AppSettings) -> AppResult<PathBuf> {
    settings
        .vscode_path
        .as_ref()
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .or_else(detect_vscode)
        .ok_or_else(|| {
            AppError::Validation(
                "VS Code introuvable : indique Code.exe dans Paramètres, onglet Ouverture"
                    .to_owned(),
            )
        })
}

/// Ouvre le sélecteur natif ; `None` si l'utilisateur annule.
///
/// Bloquant : à appeler depuis une commande `async`, jamais depuis le thread principal.
pub fn pick(app: &AppHandle, kind: ResourceKind) -> AppResult<Option<PathBuf>> {
    // Rattaché à la fenêtre principale pour rester au premier plan et modal.
    let dialog = FileDialog::new().set_parent(&main_window(app)?);
    Ok(match kind {
        ResourceKind::Folder => dialog.set_title("Lier un dossier").pick_folder(),
        ResourceKind::File => dialog.set_title("Lier un fichier").pick_file(),
    })
}

/// Sélection de `Code.exe`. Bloquant, comme `pick`.
pub fn pick_executable(app: &AppHandle) -> AppResult<Option<PathBuf>> {
    Ok(FileDialog::new()
        .set_parent(&main_window(app)?)
        .set_title("Choisir l'exécutable de VS Code (Code.exe)")
        .add_filter("Programme", &["exe"])
        .pick_file())
}

fn main_window(app: &AppHandle) -> AppResult<WebviewWindow> {
    app.get_webview_window(window::MAIN)
        .ok_or_else(|| AppError::Window(format!("fenêtre « {} » introuvable", window::MAIN)))
}
