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
    pub const SETTINGS: &[&str] = &[
        "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z",
        "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
    ];
    pub const TRASH: &[&str] = &[
        "M3 6h18",
        "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6",
        "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2",
    ];
    pub const PLAY: &[&str] = &["m6 3 14 9-14 9z"];
    pub const PAUSE: &[&str] = &["M6 4h4v16H6z", "M14 4h4v16h-4z"];
    pub const SKIP_FORWARD: &[&str] = &["m5 4 10 8-10 8z", "M19 5v14"];
    pub const CHECK: &[&str] = &["M20 6 9 17l-5-5"];
    pub const SQUARE: &[&str] = &["M6 6h12v12H6z"];
    pub const MAXIMIZE: &[&str] = &["M15 3h6v6", "m21 3-7 7", "m3 21 7-7", "M9 21H3v-6"];
    pub const MINIMIZE: &[&str] = &["m14 10 7-7", "M20 10h-6V4", "m3 21 7-7", "M4 14h6v6"];
    pub const TIMER: &[&str] = &[
        "M10 2h4",
        "m12 14 3-3",
        "M20 14a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
    ];
    pub const SEARCH: &[&str] = &["m21 21-4.34-4.34", "M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0"];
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
