mod api;
mod app;
mod components;
mod screen;
mod theme;

use shared::window;

fn main() {
    console_error_panic_hook::set_once();
    // Le même WASM sert les trois fenêtres : on choisit l'interface selon la fenêtre hôte.
    match api::current_window_label().as_deref() {
        Some(window::CAPTURE) => leptos::mount::mount_to_body(components::CapturePanel),
        Some(window::FOCUS) => leptos::mount::mount_to_body(|| {
            // Dans le montage : avant lui, l'exécuteur de Leptos n'existe pas encore
            // et `spawn_local` fait paniquer la page (barre vide).
            theme::follow_saved();
            leptos::view! { <components::FocusBar floating=true /> }
        }),
        _ => leptos::mount::mount_to_body(app::App),
    }
}
