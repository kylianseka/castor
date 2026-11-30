//! Rappels d'échéance : vérification toutes les 30 secondes et notification Windows.

use std::time::Duration;

use chrono::{Local, Utc};
use shared::{Task, TaskId};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::commands::AppState;
use crate::db;
use crate::error::AppResult;

const CHECK_INTERVAL: Duration = Duration::from_secs(30);
/// Titres cités dans une notification groupée, au-delà on résume.
const LISTED_TITLES: usize = 3;

/// Démarre la vérification périodique pour toute la vie de l'application.
pub fn spawn_checker(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(CHECK_INTERVAL);
        loop {
            interval.tick().await;
            if let Err(err) = check_once(&app) {
                eprintln!("[rappels] {err}");
            }
        }
    });
}

fn check_once(app: &AppHandle) -> AppResult<()> {
    let due = {
        let state = app.state::<AppState>();
        let conn = state.db()?;
        let due = db::reminders::due_for_reminder(&conn, Local::now().naive_local())?;
        if due.is_empty() {
            return Ok(());
        }
        // Marquées avant l'envoi : au plus un rappel par tâche, même si l'app redémarre.
        let ids: Vec<TaskId> = due.iter().map(|task| task.id).collect();
        db::reminders::mark_reminded(&conn, &ids, Utc::now())?;
        due
    };
    let (title, body) = message(&due);
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        eprintln!(
            "[rappels] notification impossible pour {} tâche(s) : {err}",
            due.len()
        );
    }
    Ok(())
}

/// Titre et texte de la notification : détaillée pour une tâche, groupée au-delà.
fn message(due: &[Task]) -> (String, String) {
    if let [task] = due {
        let body = task.due_date.map_or_else(
            || "Échéance atteinte".to_owned(),
            |date| date.format("Prévue à %H:%M").to_string(),
        );
        return (format!("Échéance : {}", task.title), body);
    }
    let titles: Vec<&str> = due
        .iter()
        .take(LISTED_TITLES)
        .map(|task| task.title.as_str())
        .collect();
    let others = due.len().saturating_sub(LISTED_TITLES);
    let suffix = if others > 0 {
        format!(" et {others} autre(s)")
    } else {
        String::new()
    };
    (
        format!("{} tâches arrivent à échéance", due.len()),
        format!("{}{suffix}", titles.join(", ")),
    )
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDateTime};
    use shared::Priority;

    use super::*;

    fn task(id: TaskId, title: &str) -> Task {
        Task {
            id,
            context_id: 1,
            project_id: None,
            title: title.to_owned(),
            priority: Priority::Low,
            is_frog: false,
            is_completed: false,
            due_date: NaiveDateTime::parse_from_str("2026-12-04T14:00:00", "%Y-%m-%dT%H:%M:%S")
                .ok(),
            estimated_minutes: None,
            created_at: DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
                .expect("date valide")
                .with_timezone(&Utc),
            resources: Vec::new(),
        }
    }

    #[test]
    fn single_task_message_names_the_task_and_its_time() {
        assert_eq!(
            message(&[task(1, "Rendre TP Spark")]),
            (
                "Échéance : Rendre TP Spark".to_owned(),
                "Prévue à 14:00".to_owned()
            )
        );
    }

    #[test]
    fn several_tasks_are_grouped_and_summarised() {
        let due = [
            task(1, "A"),
            task(2, "B"),
            task(3, "C"),
            task(4, "D"),
            task(5, "E"),
        ];
        assert_eq!(
            message(&due),
            (
                "5 tâches arrivent à échéance".to_owned(),
                "A, B, C et 2 autre(s)".to_owned()
            )
        );
        assert_eq!(message(&due[..2]).1, "A, B");
    }
}
