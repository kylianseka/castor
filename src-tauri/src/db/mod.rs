pub mod contexts;
pub mod pomodoro;
pub mod reminders;
pub mod resources;
pub mod settings;
pub mod tasks;
pub mod today;

use std::path::Path;

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::error::AppResult;

const MIGRATIONS_SLICE: &[M<'_>] = &[
    M::up(include_str!("migrations/001_initial.sql")),
    M::up(include_str!("migrations/002_frog.sql")),
    M::up(include_str!("migrations/003_settings.sql")),
    M::up(include_str!("migrations/004_focus.sql")),
    M::up(include_str!("migrations/005_reminders.sql")),
];
const MIGRATIONS: Migrations<'_> = Migrations::from_slice(MIGRATIONS_SLICE);

/// Ouvre (ou crée) la base et applique les migrations en attente.
pub fn open(path: &Path) -> AppResult<Connection> {
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    prepare(&mut conn)?;
    Ok(conn)
}

/// SQLite désactive les clés étrangères par défaut : sans ce PRAGMA à chaque
/// ouverture, les suppressions en cascade ne s'appliquent pas.
fn prepare(conn: &mut Connection) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    MIGRATIONS.to_latest(conn)?;
    Ok(())
}

#[cfg(test)]
pub fn open_in_memory() -> Connection {
    let mut conn = Connection::open_in_memory().expect("base en mémoire");
    prepare(&mut conn).expect("migrations");
    conn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_valid() {
        MIGRATIONS.validate().expect("migrations valides");
    }

    #[test]
    fn foreign_keys_are_enabled() {
        let conn = open_in_memory();
        let enabled: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("lecture du pragma");
        assert_eq!(enabled, 1);
    }

    #[test]
    fn reopening_a_migrated_database_is_idempotent() {
        let mut conn = open_in_memory();
        prepare(&mut conn).expect("deuxième passage des migrations");
        let count: i64 = conn
            .query_row("SELECT COUNT(id) FROM contexts", [], |row| row.get(0))
            .expect("comptage");
        assert_eq!(count, 6);
    }
}
