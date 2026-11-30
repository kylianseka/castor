//! Réglages de l'application (ligne unique de `app_settings`).

use std::path::Path;

use rusqlite::{Connection, params};
use shared::{AppSettings, FolderOpener, POMODORO_MINUTES_RANGE, Theme};

use crate::error::{AppError, AppResult};

pub fn get(conn: &Connection) -> AppResult<AppSettings> {
    let (theme, capture_shortcut, work, pause, opener, vscode_path): (
        String,
        String,
        u32,
        u32,
        String,
        Option<String>,
    ) = conn.query_row(
        "SELECT theme, capture_shortcut, pomodoro_work_minutes, pomodoro_break_minutes, \
         folder_opener, vscode_path FROM app_settings WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        },
    )?;
    Ok(AppSettings {
        theme: Theme::parse(&theme)
            .ok_or_else(|| AppError::CorruptData(format!("thème « {theme} » inconnu")))?,
        capture_shortcut,
        pomodoro_work_minutes: work,
        pomodoro_break_minutes: pause,
        folder_opener: FolderOpener::parse(&opener).ok_or_else(|| {
            AppError::CorruptData(format!("ouverture des dossiers « {opener} » inconnue"))
        })?,
        vscode_path,
    })
}

/// Enregistre les réglages après validation. Le raccourci doit déjà être au format
/// canonique (vérifié par `capture_window` avant l'appel).
pub fn update(conn: &Connection, settings: &AppSettings) -> AppResult<AppSettings> {
    validate(settings)?;
    conn.execute(
        "UPDATE app_settings SET theme = ?1, capture_shortcut = ?2, pomodoro_work_minutes = ?3, \
         pomodoro_break_minutes = ?4, folder_opener = ?5, vscode_path = ?6 WHERE id = 1",
        params![
            settings.theme.as_str(),
            settings.capture_shortcut,
            settings.pomodoro_work_minutes,
            settings.pomodoro_break_minutes,
            settings.folder_opener.as_str(),
            settings.vscode_path,
        ],
    )?;
    get(conn)
}

fn validate(settings: &AppSettings) -> AppResult<()> {
    for (label, minutes) in [
        ("d'effort", settings.pomodoro_work_minutes),
        ("de pause", settings.pomodoro_break_minutes),
    ] {
        if !POMODORO_MINUTES_RANGE.contains(&minutes) {
            return Err(AppError::Validation(format!(
                "la durée {label} doit être comprise entre {} et {} minutes",
                POMODORO_MINUTES_RANGE.start(),
                POMODORO_MINUTES_RANGE.end()
            )));
        }
    }
    if settings.capture_shortcut.trim().is_empty() {
        return Err(AppError::Validation(
            "le raccourci de capture est vide".to_owned(),
        ));
    }
    if let Some(path) = &settings.vscode_path
        && !Path::new(path).is_absolute()
    {
        return Err(AppError::Validation(format!(
            "le chemin de VS Code « {path} » n'est pas absolu"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn defaults_match_the_scoping_report() {
        let conn = open_in_memory();
        let settings = get(&conn).expect("lecture");

        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.capture_shortcut, "shift+control+Space");
        assert_eq!(settings.pomodoro_work_minutes, 25);
        assert_eq!(settings.pomodoro_break_minutes, 5);
        assert_eq!(settings.folder_opener, FolderOpener::Explorer);
        assert_eq!(settings.vscode_path, None);
    }

    #[test]
    fn update_persists_every_field() {
        let conn = open_in_memory();
        let wanted = AppSettings {
            theme: Theme::Dark,
            capture_shortcut: "shift+control+KeyK".to_owned(),
            pomodoro_work_minutes: 50,
            pomodoro_break_minutes: 10,
            folder_opener: FolderOpener::VsCode,
            vscode_path: Some(r"C:\Program Files\Microsoft VS Code\Code.exe".to_owned()),
        };

        assert_eq!(update(&conn, &wanted).expect("mise à jour"), wanted);
        assert_eq!(get(&conn).expect("relecture"), wanted);
    }

    #[test]
    fn out_of_range_durations_and_relative_paths_are_rejected() {
        let conn = open_in_memory();
        let base = get(&conn).expect("lecture");

        for invalid in [
            AppSettings {
                pomodoro_work_minutes: 0,
                ..base.clone()
            },
            AppSettings {
                pomodoro_break_minutes: 121,
                ..base.clone()
            },
            AppSettings {
                capture_shortcut: "  ".to_owned(),
                ..base.clone()
            },
            AppSettings {
                vscode_path: Some("Code.exe".to_owned()),
                ..base.clone()
            },
        ] {
            assert!(matches!(
                update(&conn, &invalid),
                Err(AppError::Validation(_))
            ));
        }
        assert_eq!(get(&conn).expect("relecture"), base);
    }
}
