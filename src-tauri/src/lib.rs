mod capture_window;
mod commands;
mod db;
mod error;
mod focus;
mod launcher;
mod quick_capture;
mod reminders;

use shared::window;
use tauri::{Manager, WindowEvent};

const DATABASE_FILE: &str = "taskflow.db";

/// Démarre l'application Tauri, ouvre la base SQLite, enregistre le raccourci
/// global de capture et les commandes IPC.
///
/// # Panics
///
/// Panique si la fenêtre, le runtime Tauri ou la base ne peuvent pas être
/// initialisés : l'application ne peut alors pas fonctionner du tout.
pub fn run() {
    tauri::Builder::default()
        .plugin(capture_window::shortcut_plugin())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(focus::FocusState::default())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let conn = db::open(&data_dir.join(DATABASE_FILE))?;
            let shortcut = db::settings::get(&conn)?.capture_shortcut;
            app.manage(commands::AppState::new(conn));
            // Un raccourci déjà pris par un autre programme ne bloque pas le démarrage :
            // il se change dans Paramètres.
            if let Err(err) = capture_window::register_shortcut(app.handle(), &shortcut) {
                eprintln!("[capture] {err}");
            }
            focus::spawn_ticker(app.handle().clone());
            reminders::spawn_checker(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // La fenêtre de capture, cachée, garderait sinon l'application en vie.
            WindowEvent::CloseRequested { .. } if window.label() == window::MAIN => {
                window.app_handle().exit(0);
            }
            WindowEvent::Focused(false) if window.label() == window::CAPTURE => {
                if let Err(err) = window.hide() {
                    eprintln!("[capture] masquage impossible : {err}");
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_contexts,
            commands::list_tasks,
            commands::list_open_tasks,
            commands::create_task,
            commands::toggle_task_completed,
            commands::delete_task,
            commands::get_today,
            commands::set_frog,
            commands::clear_frog,
            commands::capture_task,
            commands::hide_capture_window,
            commands::link_resource,
            commands::relink_resource,
            commands::unlink_resource,
            commands::open_resource,
            commands::open_task_workspace,
            commands::create_context,
            commands::update_context,
            commands::delete_context,
            commands::count_context_tasks,
            commands::get_settings,
            commands::update_settings,
            commands::pick_vscode_path,
            commands::start_focus,
            commands::pause_focus,
            commands::resume_focus,
            commands::skip_break,
            commands::stop_focus,
            commands::get_focus_state,
            commands::show_focus_bar,
            commands::expand_focus,
        ])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application Tauri");
}
