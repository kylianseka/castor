mod commands;

/// Démarre l'application Tauri et enregistre les commandes IPC.
///
/// # Panics
///
/// Panique si la fenêtre ou le runtime Tauri ne peut pas être initialisé :
/// l'application ne peut alors pas fonctionner du tout.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::ping])
        .run(tauri::generate_context!())
        .expect("échec du démarrage de l'application Tauri");
}
