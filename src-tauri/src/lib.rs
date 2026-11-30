mod commands;
mod db;
mod error;

use tauri::Manager;

const DATABASE_FILE: &str = "taskflow.db";

/// Démarre l'application Tauri, ouvre la base SQLite et enregistre les commandes IPC.
///
/// # Panics
///
/// Panique si la fenêtre, le runtime Tauri ou la base ne peuvent pas être
/// initialisés : l'application ne peut alors pas fonctionner du tout.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let conn = db::open(&data_dir.join(DATABASE_FILE))?;
            app.manage(commands::AppState::new(conn));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_contexts,
            commands::list_tasks,
            commands::create_task,
            commands::toggle_task_completed,
            commands::delete_task,
            commands::get_today,
            commands::set_frog,
            commands::clear_frog,
        ])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application Tauri");
}
