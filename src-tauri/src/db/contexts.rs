use rusqlite::{Connection, OptionalExtension, params};
use shared::{Context, ContextId, ContextInput, FALLBACK_CONTEXT};

use crate::error::{AppError, AppResult};

const NAME_MAX_CHARS: usize = 40;
const CONTEXT_COLUMNS: &str = "id, name, color_hex, icon_name";

pub fn list(conn: &Connection) -> AppResult<Vec<Context>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {CONTEXT_COLUMNS} FROM contexts ORDER BY id"
    ))?;
    let contexts = statement
        .query_map([], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(contexts)
}

pub fn get(conn: &Connection, id: ContextId) -> AppResult<Context> {
    conn.query_row(
        &format!("SELECT {CONTEXT_COLUMNS} FROM contexts WHERE id = ?1"),
        params![id],
        read_row,
    )
    .optional()?
    .ok_or(AppError::NotFound {
        entity: "contexte",
        id,
    })
}

pub fn exists(conn: &Connection, id: ContextId) -> AppResult<bool> {
    let found = conn
        .query_row("SELECT 1 FROM contexts WHERE id = ?1", params![id], |_| {
            Ok(())
        })
        .optional()?;
    Ok(found.is_some())
}

pub fn create(conn: &Connection, input: &ContextInput) -> AppResult<Context> {
    let (name, color) = validate(input)?;
    ensure_name_is_free(conn, name, None)?;
    conn.execute(
        "INSERT INTO contexts (name, color_hex) VALUES (?1, ?2)",
        params![name, color],
    )?;
    get(conn, conn.last_insert_rowid())
}

/// Renomme ou recolore un contexte. Inbox peut changer de couleur, pas de nom.
pub fn update(conn: &Connection, id: ContextId, input: &ContextInput) -> AppResult<Context> {
    let current = get(conn, id)?;
    let (name, color) = validate(input)?;
    if current.name == FALLBACK_CONTEXT && name != FALLBACK_CONTEXT {
        return Err(AppError::Validation(format!(
            "« {FALLBACK_CONTEXT} » sert de repli à la capture rapide et ne peut pas être renommé"
        )));
    }
    ensure_name_is_free(conn, name, Some(id))?;
    conn.execute(
        "UPDATE contexts SET name = ?2, color_hex = ?3 WHERE id = ?1",
        params![id, name, color],
    )?;
    get(conn, id)
}

/// Supprime le contexte et, par cascade, ses projets et ses tâches.
pub fn delete(conn: &Connection, id: ContextId) -> AppResult<()> {
    if get(conn, id)?.name == FALLBACK_CONTEXT {
        return Err(AppError::Validation(format!(
            "« {FALLBACK_CONTEXT} » sert de repli à la capture rapide et ne peut pas être supprimé"
        )));
    }
    conn.execute("DELETE FROM contexts WHERE id = ?1", params![id])?;
    Ok(())
}

/// Nombre de tâches supprimées avec le contexte, affiché dans la confirmation.
pub fn count_tasks(conn: &Connection, id: ContextId) -> AppResult<u32> {
    get(conn, id)?;
    Ok(conn.query_row(
        "SELECT COUNT(id) FROM tasks WHERE context_id = ?1",
        params![id],
        |row| row.get(0),
    )?)
}

fn validate(input: &ContextInput) -> AppResult<(&str, &str)> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation(
            "le nom du contexte est vide".to_owned(),
        ));
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "le nom du contexte dépasse {NAME_MAX_CHARS} caractères"
        )));
    }
    let color = input.color_hex.as_str();
    let is_hex_color = color.len() == 7
        && color.starts_with('#')
        && color[1..].bytes().all(|byte| byte.is_ascii_hexdigit());
    if !is_hex_color {
        return Err(AppError::Validation(format!(
            "couleur « {color} » invalide (format attendu : #RRGGBB)"
        )));
    }
    Ok((name, color))
}

/// Refuse un nom déjà pris, sans tenir compte de la casse (« perso » et « Perso »).
fn ensure_name_is_free(conn: &Connection, name: &str, except: Option<ContextId>) -> AppResult<()> {
    let taken = conn
        .query_row(
            "SELECT 1 FROM contexts WHERE lower(name) = lower(?1) AND id <> ?2",
            params![name, except.unwrap_or(-1)],
            |_| Ok(()),
        )
        .optional()?;
    if taken.is_some() {
        return Err(AppError::Validation(format!(
            "un contexte « {name} » existe déjà"
        )));
    }
    Ok(())
}

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Context> {
    Ok(Context {
        id: row.get(0)?,
        name: row.get(1)?,
        color_hex: row.get(2)?,
        icon_name: row.get(3)?,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use shared::{NewTask, Priority};

    use super::*;
    use crate::db::{open_in_memory, tasks};

    const INBOX: ContextId = 1;

    fn input(name: &str, color: &str) -> ContextInput {
        ContextInput {
            name: name.to_owned(),
            color_hex: color.to_owned(),
        }
    }

    #[test]
    fn default_contexts_are_seeded_with_inbox_first() {
        let conn = open_in_memory();
        let names: Vec<String> = list(&conn)
            .expect("liste")
            .into_iter()
            .map(|context| context.name)
            .collect();
        assert_eq!(
            names,
            ["Inbox", "École", "Salarié", "Startup", "Perso", "Content"]
        );
    }

    #[test]
    fn exists_reports_unknown_ids() {
        let conn = open_in_memory();
        assert!(exists(&conn, 1).expect("requête"));
        assert!(!exists(&conn, 999).expect("requête"));
    }

    #[test]
    fn create_trims_the_name_and_rejects_duplicates_ignoring_case() {
        let conn = open_in_memory();
        let created = create(&conn, &input("  Freelance ", "#0D9488")).expect("création");
        assert_eq!(created.name, "Freelance");
        assert_eq!(created.color_hex, "#0D9488");

        assert!(matches!(
            create(&conn, &input("perso", "#0D9488")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn invalid_names_and_colors_are_rejected() {
        let conn = open_in_memory();
        for invalid in [
            input("   ", "#0D9488"),
            input(&"x".repeat(NAME_MAX_CHARS + 1), "#0D9488"),
            input("Couleur", "rouge"),
            input("Couleur", "#12345G"),
        ] {
            assert!(matches!(
                create(&conn, &invalid),
                Err(AppError::Validation(_))
            ));
        }
    }

    #[test]
    fn inbox_can_change_color_but_not_name_nor_be_deleted() {
        let conn = open_in_memory();

        let recolored = update(&conn, INBOX, &input("Inbox", "#2563EB")).expect("recoloration");
        assert_eq!(recolored.color_hex, "#2563EB");

        assert!(matches!(
            update(&conn, INBOX, &input("Boîte", "#2563EB")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(delete(&conn, INBOX), Err(AppError::Validation(_))));
    }

    #[test]
    fn renaming_keeps_own_name_free_but_refuses_another_context_name() {
        let conn = open_in_memory();
        let perso = list(&conn)
            .expect("liste")
            .into_iter()
            .find(|context| context.name == "Perso")
            .expect("Perso");

        update(&conn, perso.id, &input("PERSO", &perso.color_hex)).expect("même nom");
        assert!(matches!(
            update(&conn, perso.id, &input("École", &perso.color_hex)),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn deleting_a_context_reports_then_removes_its_tasks() {
        let conn = open_in_memory();
        let context = create(&conn, &input("Éphémère", "#DC2626")).expect("création");
        let now = DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
            .expect("date valide")
            .with_timezone(&Utc);
        for title in ["A", "B"] {
            let task = NewTask {
                context_id: context.id,
                title: title.to_owned(),
                priority: Priority::Low,
                due_date: None,
            };
            tasks::create(&conn, &task, now).expect("tâche");
        }

        assert_eq!(count_tasks(&conn, context.id).expect("comptage"), 2);
        delete(&conn, context.id).expect("suppression");

        assert!(!exists(&conn, context.id).expect("requête"));
        assert_eq!(
            tasks::list_by_context(&conn, context.id)
                .expect("liste")
                .len(),
            0
        );
    }

    #[test]
    fn unknown_context_is_reported() {
        let conn = open_in_memory();
        assert!(matches!(
            update(&conn, 999, &input("X", "#DC2626")),
            Err(AppError::NotFound { id: 999, .. })
        ));
        assert!(matches!(
            count_tasks(&conn, 999),
            Err(AppError::NotFound { .. })
        ));
    }
}
