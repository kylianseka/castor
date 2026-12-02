use leptos::prelude::*;

use super::cn;

const BASE: &str = "border-input dark:bg-input/30 h-9 w-full min-w-0 appearance-none rounded-md border bg-transparent py-1 pr-8 pl-3 text-sm shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50";

/// `NativeSelect` de shadcn : un `<select>` natif stylé, avec chevron.
#[component]
pub fn NativeSelect(
    value: RwSignal<String>,
    #[prop(into)] aria_label: String,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = cn(&[BASE, &class]);
    view! {
        <div class="relative w-fit shrink-0">
            <select
                class=classes
                aria-label=aria_label
                prop:value=move || value.get()
                on:change=move |ev| value.set(event_target_value(&ev))
            >
                {children()}
            </select>
            <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="text-muted-foreground pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2"
                aria-hidden="true"
            >
                <path d="m6 9 6 6 6-6" />
            </svg>
        </div>
    }
}
