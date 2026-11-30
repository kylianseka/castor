use leptos::prelude::*;

use super::cn;

const BASE: &str = "peer border-input dark:bg-input/30 data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground dark:data-[state=checked]:bg-primary data-[state=checked]:border-primary focus-visible:border-ring focus-visible:ring-ring/50 inline-flex items-center justify-center size-4 shrink-0 rounded-[4px] border shadow-xs transition-shadow outline-none focus-visible:ring-[3px] disabled:cursor-not-allowed disabled:opacity-50";

/// Case à cocher shadcn. L'état est piloté par le parent : on réagit via `on:click`.
#[component]
pub fn Checkbox(
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] aria_label: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let classes = cn(&[BASE, &class]);
    let state = move || {
        if checked.get() {
            "checked"
        } else {
            "unchecked"
        }
    };
    view! {
        <button
            type="button"
            role="checkbox"
            class=classes
            aria-checked=move || checked.get().to_string()
            aria-label=aria_label
            data-state=state
        >
            <Show when=move || checked.get()>
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="3"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    class="size-3.5"
                    aria-hidden="true"
                >
                    <path d="M20 6 9 17l-5-5" />
                </svg>
            </Show>
        </button>
    }
}
