//! Écran « Aujourd'hui » : Grenouille du jour et tâches à échéance.

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};
use shared::{Task, TaskId};

use super::tasks::{self, TASK_COLUMNS, TaskRow, read_row};
use crate::error::{AppError, AppResult};

const DAY_FORMAT: &str = "%Y-%m-%d";

/// Retire le statut de grenouille désigné un autre jour que `today`.
pub fn expire_stale_frog(conn: &Connection, today: NaiveDate) -> AppResult<()> {
    conn.execute(
        "UPDATE tasks SET is_frog = 0, frog_date = NULL \
         WHERE is_frog = 1 AND (frog_date IS NULL OR frog_date <> ?1)",
        params![format_day(today)],
    )?;
    Ok(())
}

pub fn get_frog(conn: &Connection, today: NaiveDate) -> AppResult<Option<Task>> {
    let sql = format!("SELECT {TASK_COLUMNS} FROM tasks WHERE is_frog = 1 AND frog_date = ?1");
    conn.query_row(&sql, params![format_day(today)], read_row)
        .optional()?
        .map(TaskRow::into_task)
        .transpose()
}

/// Désigne la grenouille du jour ; l'ancienne est remplacée dans la même transaction.
pub fn set_frog(conn: &mut Connection, id: TaskId, today: NaiveDate) -> AppResult<Task> {
    let transaction = conn.transaction()?;
    transaction.execute(
        "UPDATE tasks SET is_frog = 0, frog_date = NULL WHERE is_frog = 1",
        [],
    )?;
    let updated = transaction.execute(
        "UPDATE tasks SET is_frog = 1, frog_date = ?2 WHERE id = ?1",
        params![id, format_day(today)],
    )?;
    if updated == 0 {
        // La transaction est annulée à sa destruction : l'ancienne grenouille est conservée.
        return Err(AppError::NotFound {
            entity: "tâche",
            id,
        });
    }
    transaction.commit()?;
    tasks::get(conn, id)
}

/// Retire la grenouille courante et renvoie la tâche concernée, s'il y en avait une.
pub fn clear_frog(conn: &Connection, today: NaiveDate) -> AppResult<Option<Task>> {
    let Some(frog) = get_frog(conn, today)? else {
        return Ok(None);
    };
    conn.execute(
        "UPDATE tasks SET is_frog = 0, frog_date = NULL WHERE id = ?1",
        params![frog.id],
    )?;
    tasks::get(conn, frog.id).map(Some)
}

/// Tâches du jour hors grenouille : à faire dont l'échéance est aujourd'hui ou dépassée,
/// puis celles terminées dont l'échéance est aujourd'hui.
pub fn list_due_today(conn: &Connection, today: NaiveDate) -> AppResult<Vec<Task>> {
    let tomorrow = today
        .succ_opt()
        .ok_or_else(|| AppError::Validation(format!("date hors limites : {today}")))?;
    let sql = format!(
        "SELECT {TASK_COLUMNS} FROM tasks \
         WHERE is_frog = 0 AND due_date IS NOT NULL AND due_date < ?2 \
           AND (is_completed = 0 OR due_date >= ?1) \
         ORDER BY is_completed, priority DESC, due_date, id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(params![start_of(today), start_of(tomorrow)], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(TaskRow::into_task).collect()
}

fn format_day(day: NaiveDate) -> String {
    day.format(DAY_FORMAT).to_string()
}

/// Début de journée au format des échéances, pour une comparaison de chaînes ISO 8601.
fn start_of(day: NaiveDate) -> String {
    format!("{}T00:00:00", format_day(day))
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDateTime, Utc};
    use shared::{ContextId, NewTask, Priority};

    use super::*;
    use crate::db::open_in_memory;

    const INBOX: ContextId = 1;
    const SCHOOL: ContextId = 2;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 30).expect("date valide")
    }

    fn created_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-29T08:00:00Z")
            .expect("date valide")
            .with_timezone(&Utc)
    }

    fn add(conn: &Connection, title: &str, priority: Priority, due: Option<&str>) -> Task {
        let input = NewTask {
            context_id: INBOX,
            title: title.to_owned(),
            priority,
            due_date: due.map(|raw| {
                NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S").expect("échéance valide")
            }),
        };
        tasks::create(conn, &input, created_at()).expect("création")
    }

    fn frog_count(conn: &Connection) -> i64 {
        conn.query_row("SELECT COUNT(id) FROM tasks WHERE is_frog = 1", [], |row| {
            row.get(0)
        })
        .expect("comptage")
    }

    #[test]
    fn designating_a_new_frog_replaces_the_previous_one() {
        let mut conn = open_in_memory();
        let first = add(&conn, "Rapport M2", Priority::High, None);
        let second = add(&conn, "TP Spark", Priority::High, None);

        set_frog(&mut conn, first.id, today()).expect("première");
        let frog = set_frog(&mut conn, second.id, today()).expect("seconde");

        assert!(frog.is_frog);
        assert_eq!(frog_count(&conn), 1);
        assert_eq!(
            get_frog(&conn, today()).expect("lecture").map(|t| t.id),
            Some(second.id)
        );
        assert!(!tasks::get(&conn, first.id).expect("ancienne").is_frog);
    }

    #[test]
    fn database_rejects_a_second_frog() {
        let conn = open_in_memory();
        let first = add(&conn, "A", Priority::Low, None);
        let second = add(&conn, "B", Priority::Low, None);
        conn.execute(
            "UPDATE tasks SET is_frog = 1, frog_date = '2026-11-30' WHERE id = ?1",
            params![first.id],
        )
        .expect("première grenouille");

        let duplicate = conn.execute(
            "UPDATE tasks SET is_frog = 1, frog_date = '2026-11-30' WHERE id = ?1",
            params![second.id],
        );

        assert!(duplicate.is_err());
    }

    #[test]
    fn failed_designation_keeps_the_current_frog() {
        let mut conn = open_in_memory();
        let frog = add(&conn, "Grenouille", Priority::High, None);
        set_frog(&mut conn, frog.id, today()).expect("désignation");

        let result = set_frog(&mut conn, 999, today());

        assert!(matches!(result, Err(AppError::NotFound { id: 999, .. })));
        assert_eq!(
            get_frog(&conn, today()).expect("lecture").map(|t| t.id),
            Some(frog.id)
        );
    }

    #[test]
    fn yesterdays_frog_expires() {
        let mut conn = open_in_memory();
        let frog = add(&conn, "Hier", Priority::High, None);
        let yesterday = today().pred_opt().expect("veille");
        set_frog(&mut conn, frog.id, yesterday).expect("désignation");

        expire_stale_frog(&conn, today()).expect("expiration");

        assert_eq!(get_frog(&conn, today()).expect("lecture"), None);
        assert_eq!(frog_count(&conn), 0);
    }

    #[test]
    fn clear_frog_removes_the_flag_and_is_a_no_op_without_frog() {
        let mut conn = open_in_memory();
        assert_eq!(clear_frog(&conn, today()).expect("sans grenouille"), None);

        let frog = add(&conn, "Grenouille", Priority::High, None);
        set_frog(&mut conn, frog.id, today()).expect("désignation");
        let cleared = clear_frog(&conn, today()).expect("retrait").expect("tâche");

        assert_eq!(cleared.id, frog.id);
        assert!(!cleared.is_frog);
        assert_eq!(frog_count(&conn), 0);
    }

    #[test]
    fn today_list_selects_due_and_overdue_tasks_in_priority_order() {
        let mut conn = open_in_memory();
        let overdue = add(
            &conn,
            "En retard",
            Priority::Low,
            Some("2026-11-28T10:00:00"),
        );
        let today_high = add(&conn, "Haute", Priority::High, Some("2026-11-30T18:00:00"));
        let today_low_early = add(
            &conn,
            "Basse tôt",
            Priority::Low,
            Some("2026-11-30T08:00:00"),
        );
        let done_today = add(&conn, "Faite", Priority::High, Some("2026-11-30T09:00:00"));
        let done_overdue = add(
            &conn,
            "Faite hier",
            Priority::High,
            Some("2026-11-29T09:00:00"),
        );
        add(&conn, "Demain", Priority::High, Some("2026-12-01T09:00:00"));
        add(&conn, "Sans échéance", Priority::High, None);
        let frog = add(
            &conn,
            "Grenouille",
            Priority::High,
            Some("2026-11-30T12:00:00"),
        );
        tasks::toggle_completed(&conn, done_today.id).expect("terminer");
        tasks::toggle_completed(&conn, done_overdue.id).expect("terminer");
        set_frog(&mut conn, frog.id, today()).expect("grenouille");

        let ids: Vec<TaskId> = list_due_today(&conn, today())
            .expect("liste")
            .iter()
            .map(|task| task.id)
            .collect();

        assert_eq!(
            ids,
            [today_high.id, overdue.id, today_low_early.id, done_today.id]
        );
    }

    #[test]
    fn today_list_covers_all_contexts() {
        let conn = open_in_memory();
        let input = NewTask {
            context_id: SCHOOL,
            title: "Cours".to_owned(),
            priority: Priority::Medium,
            due_date: NaiveDateTime::parse_from_str("2026-11-30T14:00:00", "%Y-%m-%dT%H:%M:%S")
                .ok(),
        };
        let task = tasks::create(&conn, &input, created_at()).expect("création");

        let listed = list_due_today(&conn, today()).expect("liste");

        assert_eq!(listed.iter().map(|t| t.id).collect::<Vec<_>>(), [task.id]);
    }
}
