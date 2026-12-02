use leptos::prelude::*;

use super::cn;

/// Barre de progression shadcn ; `value` est un pourcentage de 0 à 100.
#[component]
pub fn Progress(
    #[prop(into)] value: Signal<u32>,
    #[prop(into)] aria_label: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let offset = move || format!("transform: translateX(-{}%)", 100 - value.get().min(100));
    view! {
        <div
            role="progressbar"
            aria-label=aria_label
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=move || value.get().to_string()
            class=cn(&["bg-primary/20 relative h-2 w-full overflow-hidden rounded-full", &class])
        >
            <div class="bg-primary h-full w-full flex-1 transition-all" style=offset />
        </div>
    }
}
