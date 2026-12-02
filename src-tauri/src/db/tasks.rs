use chrono::{DateTime, NaiveDateTime, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use shared::{ContextId, NewTask, Priority, Task, TaskId};

use super::{contexts, resources};
use crate::error::{AppError, AppResult};

const TITLE_MAX_CHARS: usize = 200;
pub(super) const DUE_DATE_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";
pub(super) const TASK_COLUMNS: &str = "id, context_id, project_id, title, priority, is_frog, is_completed, \
                            due_date, estimated_minutes, created_at";

/// Tâches d'un contexte : à faire d'abord, puis par priorité décroissante et échéance.
pub fn list_by_context(conn: &Connection, context_id: ContextId) -> AppResult<Vec<Task>> {
    let sql = format!(
        "SELECT {TASK_COLUMNS} FROM tasks WHERE context_id = ?1 \
         ORDER BY is_completed, priority DESC, due_date IS NULL, due_date, id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(params![context_id], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    load(conn, rows)
}

/// Tâches non terminées de tous les contextes, pour la palette Ctrl+K.
pub fn list_open(conn: &Connection, limit: u32) -> AppResult<Vec<Task>> {
    let sql = format!(
        "SELECT {TASK_COLUMNS} FROM tasks WHERE is_completed = 0          ORDER BY priority DESC, due_date IS NULL, due_date, id LIMIT ?1"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(params![limit], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    load(conn, rows)
}

pub fn get(conn: &Connection, id: TaskId) -> AppResult<Task> {
    let sql = format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id = ?1");
    let row = conn
        .query_row(&sql, params![id], read_row)
        .optional()?
        .ok_or(AppError::NotFound {
            entity: "tâche",
            id,
        })?;
    load_one(conn, row)
}

/// Convertit les lignes lues en tâches et leur rattache leurs ressources locales.
pub(super) fn load(conn: &Connection, rows: Vec<TaskRow>) -> AppResult<Vec<Task>> {
    let mut tasks = rows
        .into_iter()
        .map(TaskRow::into_task)
        .collect::<AppResult<Vec<_>>>()?;
    resources::attach_to(conn, &mut tasks)?;
    Ok(tasks)
}

pub(super) fn load_one(conn: &Connection, row: TaskRow) -> AppResult<Task> {
    let mut task = row.into_task()?;
    resources::attach_to(conn, std::slice::from_mut(&mut task))?;
    Ok(task)
}

pub fn create(conn: &Connection, input: &NewTask, now: DateTime<Utc>) -> AppResult<Task> {
    let title = validate_title(&input.title)?;
    if !contexts::exists(conn, input.context_id)? {
        return Err(AppError::NotFound {
            entity: "contexte",
            id: input.context_id,
        });
    }
    conn.execute(
        "INSERT INTO tasks (context_id, title, priority, due_date, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.context_id,
            title,
            input.priority.level(),
            input.due_date.map(format_due_date),
            now.to_rfc3339_opts(SecondsFormat::Secs, true),
        ],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn toggle_completed(conn: &Connection, id: TaskId) -> AppResult<Task> {
    let updated = conn.execute(
        "UPDATE tasks SET is_completed = 1 - is_completed WHERE id = ?1",
        params![id],
    )?;
    if updated == 0 {
        return Err(AppError::NotFound {
            entity: "tâche",
            id,
        });
    }
    get(conn, id)
}

/// Supprime la tâche et renvoie son contexte, pour notifier la vue concernée.
pub fn delete(conn: &Connection, id: TaskId) -> AppResult<ContextId> {
    let context_id = get(conn, id)?.context_id;
    conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    Ok(context_id)
}

fn validate_title(raw: &str) -> AppResult<&str> {
    let title = raw.trim();
    if title.is_empty() {
        return Err(AppError::Validation(
            "le titre de la tâche est vide".to_owned(),
        ));
    }
    if title.chars().count() > TITLE_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "le titre dépasse {TITLE_MAX_CHARS} caractères"
        )));
    }
    Ok(title)
}

fn format_due_date(due_date: NaiveDateTime) -> String {
    due_date.format(DUE_DATE_FORMAT).to_string()
}

/// Ligne brute lue en base, convertie ensuite avec validation des valeurs.
pub(super) struct TaskRow {
    id: TaskId,
    context_id: ContextId,
    project_id: Option<i64>,
    title: String,
    priority: i64,
    is_frog: bool,
    is_completed: bool,
    due_date: Option<String>,
    estimated_minutes: Option<u32>,
    created_at: String,
}

pub(super) fn read_row(row: &Row<'_>) -> rusqlite::Result<TaskRow> {
    Ok(TaskRow {
        id: row.get(0)?,
        context_id: row.get(1)?,
        project_id: row.get(2)?,
        title: row.get(3)?,
        priority: row.get(4)?,
        is_frog: row.get(5)?,
        is_completed: row.get(6)?,
        due_date: row.get(7)?,
        estimated_minutes: row.get(8)?,
        created_at: row.get(9)?,
    })
}

impl TaskRow {
    pub(super) fn into_task(self) -> AppResult<Task> {
        let priority = Priority::from_level(self.priority).ok_or_else(|| {
            AppError::CorruptData(format!(
                "priorité {} invalide pour la tâche {}",
                self.priority, self.id
            ))
        })?;
        let due_date = self
            .due_date
            .map(|raw| {
                NaiveDateTime::parse_from_str(&raw, DUE_DATE_FORMAT).map_err(|err| {
                    AppError::CorruptData(format!("échéance « {raw} » illisible : {err}"))
                })
            })
            .transpose()?;
        let created_at = DateTime::parse_from_rfc3339(&self.created_at)
            .map_err(|err| {
                AppError::CorruptData(format!(
                    "date de création « {} » illisible : {err}",
                    self.created_at
                ))
            })?
            .with_timezone(&Utc);
        Ok(Task {
            id: self.id,
            context_id: self.context_id,
            project_id: self.project_id,
            title: self.title,
            priority,
            is_frog: self.is_frog,
            is_completed: self.is_completed,
            due_date,
            estimated_minutes: self.estimated_minutes,
            created_at,
            resources: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    const INBOX: ContextId = 1;
    const SCHOOL: ContextId = 2;

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
            .expect("date valide")
            .with_timezone(&Utc)
    }

    fn new_task(context_id: ContextId, title: &str, priority: Priority) -> NewTask {
        NewTask {
            context_id,
            title: title.to_owned(),
            priority,
            due_date: None,
        }
    }

    #[test]
    fn create_trims_title_and_persists_fields() {
        let conn = open_in_memory();
        let due = NaiveDateTime::parse_from_str("2026-12-04T14:00:00", DUE_DATE_FORMAT).ok();
        let input = NewTask {
            due_date: due,
            ..new_task(SCHOOL, "  Rendre TP Spark  ", Priority::High)
        };

        let task = create(&conn, &input, now()).expect("création");

        assert_eq!(task.title, "Rendre TP Spark");
        assert_eq!(task.priority, Priority::High);
        assert_eq!(task.due_date, due);
        assert_eq!(task.created_at, now());
        assert!(!task.is_completed);
        assert!(!task.is_frog);
    }

    #[test]
    fn create_rejects_blank_and_too_long_titles() {
        let conn = open_in_memory();
        let blank = create(&conn, &new_task(INBOX, "   ", Priority::Low), now());
        assert!(matches!(blank, Err(AppError::Validation(_))));

        let long_title = "a".repeat(TITLE_MAX_CHARS + 1);
        let too_long = create(&conn, &new_task(INBOX, &long_title, Priority::Low), now());
        assert!(matches!(too_long, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_rejects_unknown_context() {
        let conn = open_in_memory();
        let result = create(&conn, &new_task(999, "Orpheline", Priority::Low), now());
        assert!(matches!(
            result,
            Err(AppError::NotFound {
                entity: "contexte",
                id: 999
            })
        ));
    }

    #[test]
    fn list_orders_open_tasks_by_priority_then_completed_last() {
        let conn = open_in_memory();
        let low = create(&conn, &new_task(INBOX, "Basse", Priority::Low), now()).expect("a");
        let high = create(&conn, &new_task(INBOX, "Haute", Priority::High), now()).expect("b");
        let done = create(&conn, &new_task(INBOX, "Faite", Priority::High), now()).expect("c");
        create(
            &conn,
            &new_task(SCHOOL, "Autre contexte", Priority::High),
            now(),
        )
        .expect("d");
        toggle_completed(&conn, done.id).expect("toggle");

        let ids: Vec<TaskId> = list_by_context(&conn, INBOX)
            .expect("liste")
            .iter()
            .map(|task| task.id)
            .collect();

        assert_eq!(ids, [high.id, low.id, done.id]);
    }

    #[test]
    fn list_open_spans_contexts_skips_completed_and_respects_limit() {
        let conn = open_in_memory();
        let school = create(&conn, &new_task(SCHOOL, "École", Priority::High), now()).expect("a");
        let inbox = create(&conn, &new_task(INBOX, "Inbox", Priority::Low), now()).expect("b");
        let done = create(&conn, &new_task(INBOX, "Faite", Priority::High), now()).expect("c");
        toggle_completed(&conn, done.id).expect("terminer");

        let ids: Vec<TaskId> = list_open(&conn, 10)
            .expect("liste")
            .iter()
            .map(|task| task.id)
            .collect();
        assert_eq!(ids, [school.id, inbox.id]);
        assert_eq!(list_open(&conn, 1).expect("limite").len(), 1);
    }

    #[test]
    fn toggle_completed_flips_state_both_ways() {
        let conn = open_in_memory();
        let task = create(&conn, &new_task(INBOX, "Bascule", Priority::Low), now()).expect("a");

        assert!(toggle_completed(&conn, task.id).expect("1").is_completed);
        assert!(!toggle_completed(&conn, task.id).expect("2").is_completed);
    }

    #[test]
    fn toggle_and_delete_report_missing_tasks() {
        let conn = open_in_memory();
        assert!(matches!(
            toggle_completed(&conn, 42),
            Err(AppError::NotFound { id: 42, .. })
        ));
        assert!(matches!(
            delete(&conn, 42),
            Err(AppError::NotFound { id: 42, .. })
        ));
    }

    #[test]
    fn delete_removes_task_and_returns_its_context() {
        let conn = open_in_memory();
        let task = create(
            &conn,
            &new_task(SCHOOL, "À supprimer", Priority::Low),
            now(),
        )
        .expect("a");

        assert_eq!(delete(&conn, task.id).expect("suppression"), SCHOOL);
        assert_eq!(
            list_by_context(&conn, SCHOOL).expect("liste"),
            Vec::<Task>::new()
        );
    }

    #[test]
    fn deleting_a_context_cascades_to_its_tasks() {
        let conn = open_in_memory();
        create(&conn, &new_task(SCHOOL, "En cascade", Priority::Low), now()).expect("a");

        conn.execute("DELETE FROM contexts WHERE id = ?1", params![SCHOOL])
            .expect("suppression du contexte");

        let remaining: i64 = conn
            .query_row("SELECT COUNT(id) FROM tasks", [], |row| row.get(0))
            .expect("comptage");
        assert_eq!(remaining, 0);
    }

    #[test]
    fn corrupt_priority_is_reported_instead_of_silently_defaulted() {
        let conn = open_in_memory();
        let task = create(&conn, &new_task(INBOX, "Corrompue", Priority::Low), now()).expect("a");
        conn.execute_batch("PRAGMA ignore_check_constraints = ON")
            .expect("pragma");
        conn.execute(
            "UPDATE tasks SET priority = 9 WHERE id = ?1",
            params![task.id],
        )
        .expect("corruption volontaire");

        assert!(matches!(get(&conn, task.id), Err(AppError::CorruptData(_))));
    }
}
