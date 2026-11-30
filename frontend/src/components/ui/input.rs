use leptos::{html, prelude::*};

use super::cn;

const BASE: &str = "file:text-foreground placeholder:text-muted-foreground selection:bg-primary selection:text-primary-foreground dark:bg-input/30 border-input h-9 w-full min-w-0 rounded-md border bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none file:inline-flex file:h-7 file:border-0 file:bg-transparent file:text-sm file:font-medium disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive";

/// Champ de saisie shadcn, lié en lecture/écriture au signal `value`.
#[component]
pub fn Input(
    value: RwSignal<String>,
    #[prop(default = "text")] input_type: &'static str,
    #[prop(into, optional)] placeholder: String,
    #[prop(into, optional)] aria_label: String,
    #[prop(into, optional)] class: String,
    #[prop(optional)] node_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let classes = cn(&[BASE, &class]);
    view! {
        <input
            node_ref=node_ref
            type=input_type
            class=classes
            placeholder=placeholder
            aria-label=aria_label
            bind:value=value
        />
    }
}
