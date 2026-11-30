use leptos::prelude::*;

use super::cn;

/// Tracés des icônes Lucide utilisées par l'application (licence ISC).
pub mod icons {
    pub const FOLDER: &[&str] = &[
        "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
    ];
    pub const FOLDER_OPEN: &[&str] = &[
        "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
    ];
    pub const FILE: &[&str] = &[
        "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z",
        "M14 2v4a2 2 0 0 0 2 2h4",
    ];
    pub const PAPERCLIP: &[&str] = &[
        "m16 6-8.414 8.586a2 2 0 0 0 2.829 2.829l8.414-8.586a4 4 0 1 0-5.657-5.657l-8.379 8.551a6 6 0 1 0 8.485 8.485l8.379-8.551",
    ];
    pub const TRASH: &[&str] = &[
        "M3 6h18",
        "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6",
        "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2",
    ];
    pub const X: &[&str] = &["M18 6 6 18", "m6 6 12 12"];
}

/// Icône SVG au trait, décorative (le libellé accessible est porté par le bouton).
#[component]
pub fn Icon(
    paths: &'static [&'static str],
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=cn(&["size-4 shrink-0", &class])
            aria-hidden="true"
        >
            {paths.iter().map(|path| view! { <path d=*path /> }).collect_view()}
        </svg>
    }
}
