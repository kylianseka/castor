//! Ressources locales (dossiers, fichiers) liées aux tâches, sans déplacer les originaux.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};
use shared::{LocalResource, ResourceId, ResourceKind, Task, TaskId};

use super::tasks;
use crate::error::{AppError, AppResult};

const RESOURCE_COLUMNS: &str = "id, task_id, resource_type, path_or_url, label";

/// Remplit `resources` de chaque tâche en une seule requête.
pub fn attach_to(conn: &Connection, tasks: &mut [Task]) -> AppResult<()> {
    if tasks.is_empty() {
        return Ok(());
    }
    let placeholders = vec!["?"; tasks.len()].join(", ");
    let sql = format!(
        "SELECT {RESOURCE_COLUMNS} FROM local_resources WHERE task_id IN ({placeholders}) ORDER BY id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(params_from_iter(tasks.iter().map(|task| task.id)), read_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut by_task: HashMap<TaskId, Vec<LocalResource>> = HashMap::new();
    for row in rows {
        let resource = row.into_resource()?;
        by_task.entry(resource.task_id).or_default().push(resource);
    }
    for task in tasks {
        task.resources = by_task.remove(&task.id).unwrap_or_default();
    }
    Ok(())
}

pub fn list_for_task(conn: &Connection, task_id: TaskId) -> AppResult<Vec<LocalResource>> {
    let sql =
        format!("SELECT {RESOURCE_COLUMNS} FROM local_resources WHERE task_id = ?1 ORDER BY id");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map(params![task_id], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(ResourceRow::into_resource).collect()
}

pub fn get(conn: &Connection, id: ResourceId) -> AppResult<LocalResource> {
    let sql = format!("SELECT {RESOURCE_COLUMNS} FROM local_resources WHERE id = ?1");
    conn.query_row(&sql, params![id], read_row)
        .optional()?
        .ok_or(AppError::NotFound {
            entity: "ressource",
            id,
        })?
        .into_resource()
}

pub fn create(
    conn: &Connection,
    task_id: TaskId,
    kind: ResourceKind,
    path: &Path,
) -> AppResult<LocalResource> {
    let path = validate_path(path)?;
    tasks::get(conn, task_id)?;
    conn.execute(
        "INSERT INTO local_resources (task_id, resource_type, path_or_url) VALUES (?1, ?2, ?3)",
        params![task_id, kind.as_str(), path],
    )?;
    get(conn, conn.last_insert_rowid())
}

/// Repointe un lien cassé vers son nouvel emplacement.
pub fn update_path(conn: &Connection, id: ResourceId, path: &Path) -> AppResult<LocalResource> {
    let path = validate_path(path)?;
    let updated = conn.execute(
        "UPDATE local_resources SET path_or_url = ?2 WHERE id = ?1",
        params![id, path],
    )?;
    if updated == 0 {
        return Err(AppError::NotFound {
            entity: "ressource",
            id,
        });
    }
    get(conn, id)
}

/// Supprime le lien (jamais le fichier lui-même) et renvoie la tâche concernée.
pub fn delete(conn: &Connection, id: ResourceId) -> AppResult<TaskId> {
    let task_id = get(conn, id)?.task_id;
    conn.execute("DELETE FROM local_resources WHERE id = ?1", params![id])?;
    Ok(task_id)
}

fn validate_path(path: &Path) -> AppResult<&str> {
    if !path.is_absolute() {
        return Err(AppError::Validation(format!(
            "le chemin « {} » n'est pas absolu",
            path.display()
        )));
    }
    path.to_str().ok_or_else(|| {
        AppError::Validation(format!(
            "le chemin « {} » contient des caractères non pris en charge",
            path.display()
        ))
    })
}

struct ResourceRow {
    id: ResourceId,
    task_id: TaskId,
    resource_type: String,
    path: String,
    label: Option<String>,
}

fn read_row(row: &Row<'_>) -> rusqlite::Result<ResourceRow> {
    Ok(ResourceRow {
        id: row.get(0)?,
        task_id: row.get(1)?,
        resource_type: row.get(2)?,
        path: row.get(3)?,
        label: row.get(4)?,
    })
}

impl ResourceRow {
    fn into_resource(self) -> AppResult<LocalResource> {
        let kind = ResourceKind::parse(&self.resource_type).ok_or_else(|| {
            AppError::CorruptData(format!(
                "type de ressource « {} » non pris en charge (ressource {})",
                self.resource_type, self.id
            ))
        })?;
        let exists = Path::new(&self.path).exists();
        Ok(LocalResource {
            id: self.id,
            task_id: self.task_id,
            kind,
            path: self.path,
            label: self.label,
            exists,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::{DateTime, Utc};
    use shared::{NewTask, Priority};

    use super::*;
    use crate::db::open_in_memory;

    fn add_task(conn: &Connection, title: &str) -> Task {
        let input = NewTask {
            context_id: 1,
            title: title.to_owned(),
            priority: Priority::Low,
            due_date: None,
        };
        let now = DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
            .expect("date valide")
            .with_timezone(&Utc);
        tasks::create(conn, &input, now).expect("création")
    }

    /// Dossier qui existe forcément sur la machine de test.
    fn existing_dir() -> PathBuf {
        std::env::temp_dir()
    }

    fn missing_dir() -> PathBuf {
        std::env::temp_dir().join("taskflow-dossier-qui-n-existe-pas-0b7c")
    }

    #[test]
    fn linked_resources_are_loaded_with_their_task() {
        let conn = open_in_memory();
        let task = add_task(&conn, "TP Spark");
        let other = add_task(&conn, "Sans ressource");
        create(&conn, task.id, ResourceKind::Folder, &existing_dir()).expect("lien");

        let loaded = tasks::get(&conn, task.id).expect("tâche");
        let listed = tasks::list_by_context(&conn, 1).expect("liste");

        assert_eq!(loaded.resources.len(), 1);
        assert_eq!(loaded.resources[0].kind, ResourceKind::Folder);
        assert!(loaded.resources[0].exists);
        let other_listed = listed.iter().find(|t| t.id == other.id).expect("autre");
        assert_eq!(other_listed.resources, Vec::<LocalResource>::new());
    }

    #[test]
    fn moved_folder_is_flagged_missing_then_repointed() {
        let conn = open_in_memory();
        let task = add_task(&conn, "Rushs vidéo");
        let resource = create(&conn, task.id, ResourceKind::Folder, &missing_dir()).expect("lien");
        assert!(!resource.exists);

        let repointed = update_path(&conn, resource.id, &existing_dir()).expect("repointage");

        assert!(repointed.exists);
        assert_eq!(repointed.path, existing_dir().to_str().expect("utf-8"));
    }

    #[test]
    fn relative_paths_are_rejected() {
        let conn = open_in_memory();
        let task = add_task(&conn, "Relatif");
        let result = create(
            &conn,
            task.id,
            ResourceKind::File,
            Path::new(r"docs\sujet.pdf"),
        );
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn linking_to_an_unknown_task_fails() {
        let conn = open_in_memory();
        let result = create(&conn, 999, ResourceKind::Folder, &existing_dir());
        assert!(matches!(result, Err(AppError::NotFound { id: 999, .. })));
    }

    #[test]
    fn unlinking_returns_the_task_and_deleting_a_task_cascades() {
        let conn = open_in_memory();
        let task = add_task(&conn, "Cascade");
        let first = create(&conn, task.id, ResourceKind::Folder, &existing_dir()).expect("a");
        create(&conn, task.id, ResourceKind::File, &existing_dir()).expect("b");

        assert_eq!(delete(&conn, first.id).expect("délier"), task.id);
        assert_eq!(list_for_task(&conn, task.id).expect("liste").len(), 1);

        tasks::delete(&conn, task.id).expect("suppression de la tâche");
        let remaining: i64 = conn
            .query_row("SELECT COUNT(id) FROM local_resources", [], |row| {
                row.get(0)
            })
            .expect("comptage");
        assert_eq!(remaining, 0);
    }

    #[test]
    fn unsupported_resource_type_is_reported() {
        let conn = open_in_memory();
        let task = add_task(&conn, "URL");
        conn.execute(
            "INSERT INTO local_resources (task_id, resource_type, path_or_url) VALUES (?1, 'url', 'https://example.org')",
            params![task.id],
        )
        .expect("insertion");

        assert!(matches!(
            tasks::get(&conn, task.id),
            Err(AppError::CorruptData(_))
        ));
    }
}
