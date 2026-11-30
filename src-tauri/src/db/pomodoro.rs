//! Historique des sessions Pomodoro terminées.

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{Connection, params};
use shared::TaskId;

use super::tasks;
use crate::error::AppResult;

/// Enregistre une session d'effort terminée sur la tâche.
pub fn record(
    conn: &Connection,
    task_id: TaskId,
    duration_minutes: u32,
    completed_at: DateTime<Utc>,
) -> AppResult<()> {
    tasks::get(conn, task_id)?;
    conn.execute(
        "INSERT INTO pomodoro_sessions (task_id, duration_minutes, completed_at) VALUES (?1, ?2, ?3)",
        params![
            task_id,
            duration_minutes,
            completed_at.to_rfc3339_opts(SecondsFormat::Secs, true)
        ],
    )?;
    Ok(())
}

pub fn count_for_task(conn: &Connection, task_id: TaskId) -> AppResult<u32> {
    Ok(conn.query_row(
        "SELECT COUNT(id) FROM pomodoro_sessions WHERE task_id = ?1",
        params![task_id],
        |row| row.get(0),
    )?)
}

#[cfg(test)]
mod tests {
    use shared::{NewTask, Priority};

    use super::*;
    use crate::db::open_in_memory;
    use crate::error::AppError;

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-30T10:25:00Z")
            .expect("date valide")
            .with_timezone(&Utc)
    }

    #[test]
    fn sessions_are_counted_per_task() {
        let conn = open_in_memory();
        let input = NewTask {
            context_id: 1,
            title: "Rapport M2".to_owned(),
            priority: Priority::High,
            due_date: None,
        };
        let task = tasks::create(&conn, &input, now()).expect("tâche");

        assert_eq!(count_for_task(&conn, task.id).expect("comptage"), 0);
        record(&conn, task.id, 25, now()).expect("session 1");
        record(&conn, task.id, 25, now()).expect("session 2");

        assert_eq!(count_for_task(&conn, task.id).expect("comptage"), 2);
    }

    #[test]
    fn recording_on_an_unknown_task_fails() {
        let conn = open_in_memory();
        assert!(matches!(
            record(&conn, 999, 25, now()),
            Err(AppError::NotFound { id: 999, .. })
        ));
    }
}
