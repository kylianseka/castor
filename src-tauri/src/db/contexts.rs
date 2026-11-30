use rusqlite::{Connection, OptionalExtension, params};
use shared::{Context, ContextId};

use crate::error::AppResult;

pub fn list(conn: &Connection) -> AppResult<Vec<Context>> {
    let mut statement =
        conn.prepare("SELECT id, name, color_hex, icon_name FROM contexts ORDER BY id")?;
    let contexts = statement
        .query_map([], |row| {
            Ok(Context {
                id: row.get(0)?,
                name: row.get(1)?,
                color_hex: row.get(2)?,
                icon_name: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(contexts)
}

pub fn exists(conn: &Connection, id: ContextId) -> AppResult<bool> {
    let found = conn
        .query_row("SELECT 1 FROM contexts WHERE id = ?1", params![id], |_| {
            Ok(())
        })
        .optional()?;
    Ok(found.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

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
}
