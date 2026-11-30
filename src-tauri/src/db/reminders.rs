//! Rappels d'échéance : tâches arrivées à échéance et pas encore notifiées.

use chrono::{DateTime, Duration, NaiveDateTime, SecondsFormat, Utc};
use rusqlite::{Connection, params, params_from_iter};
use shared::{Task, TaskId};

use super::tasks::{self, DUE_DATE_FORMAT, TASK_COLUMNS, read_row};
use crate::error::AppResult;

/// Fenêtre de rattrapage : une échéance plus ancienne ne déclenche plus de rappel,
/// pour éviter une rafale de notifications après une longue absence.
const CATCH_UP_HOURS: i64 = 24;

/// Tâches non terminées dont l'échéance est atteinte (dans les dernières 24 h)
/// et qui n'ont jamais été rappelées.
pub fn due_for_reminder(conn: &Connection, now: NaiveDateTime) -> AppResult<Vec<Task>> {
    let oldest = now - Duration::hours(CATCH_UP_HOURS);
    let sql = format!(
        "SELECT {TASK_COLUMNS} FROM tasks \
         WHERE is_completed = 0 AND reminded_at IS NULL \
           AND due_date IS NOT NULL AND due_date <= ?1 AND due_date > ?2 \
         ORDER BY due_date, id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(
            params![
                now.format(DUE_DATE_FORMAT).to_string(),
                oldest.format(DUE_DATE_FORMAT).to_string()
            ],
            read_row,
        )?
        .collect::<Result<Vec<_>, _>>()?;
    tasks::load(conn, rows)
}

/// Note les tâches comme rappelées ; rejouable sans effet de bord.
pub fn mark_reminded(conn: &Connection, ids: &[TaskId], at: DateTime<Utc>) -> AppResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let placeholders = vec!["?"; ids.len()].join(", ");
    let sql = format!(
        "UPDATE tasks SET reminded_at = ? WHERE id IN ({placeholders}) AND reminded_at IS NULL"
    );
    let at = at.to_rfc3339_opts(SecondsFormat::Secs, true);
    let values = std::iter::once(rusqlite::types::Value::from(at))
        .chain(ids.iter().map(|id| rusqlite::types::Value::from(*id)));
    conn.execute(&sql, params_from_iter(values))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use shared::{NewTask, Priority};

    use super::*;
    use crate::db::open_in_memory;

    fn at(raw: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S").expect("date valide")
    }

    fn created_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-29T08:00:00Z")
            .expect("date valide")
            .with_timezone(&Utc)
    }

    fn add(conn: &Connection, title: &str, due: Option<&str>) -> Task {
        let input = NewTask {
            context_id: 1,
            title: title.to_owned(),
            priority: Priority::Low,
            due_date: due.map(at),
        };
        tasks::create(conn, &input, created_at()).expect("création")
    }

    fn ids(list: &[Task]) -> Vec<TaskId> {
        list.iter().map(|task| task.id).collect()
    }

    #[test]
    fn selects_due_tasks_within_the_catch_up_window() {
        let conn = open_in_memory();
        let now = at("2026-11-30T14:00:00");
        let due_now = add(&conn, "À l'instant", Some("2026-11-30T14:00:00"));
        let this_morning = add(&conn, "Ce matin", Some("2026-11-30T09:00:00"));
        add(&conn, "Plus tard", Some("2026-11-30T15:00:00"));
        add(&conn, "Il y a deux jours", Some("2026-11-28T09:00:00"));
        add(&conn, "Sans échéance", None);
        let done = add(&conn, "Déjà faite", Some("2026-11-30T10:00:00"));
        tasks::toggle_completed(&conn, done.id).expect("terminer");

        let selected = due_for_reminder(&conn, now).expect("sélection");

        assert_eq!(ids(&selected), [this_morning.id, due_now.id]);
    }

    #[test]
    fn reminded_tasks_are_never_selected_again() {
        let conn = open_in_memory();
        let now = at("2026-11-30T14:00:00");
        let task = add(&conn, "Rendre TP Spark", Some("2026-11-30T13:00:00"));

        mark_reminded(&conn, &[task.id], created_at()).expect("rappel");
        mark_reminded(&conn, &[task.id], created_at()).expect("rejeu sans effet");

        assert_eq!(
            ids(&due_for_reminder(&conn, now).expect("sélection")),
            Vec::<TaskId>::new()
        );
    }

    #[test]
    fn marking_nothing_is_a_no_op() {
        let conn = open_in_memory();
        mark_reminded(&conn, &[], created_at()).expect("aucune tâche");
    }
}
