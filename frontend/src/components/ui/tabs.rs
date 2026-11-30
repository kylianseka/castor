use leptos::prelude::*;

/// Barre d'onglets shadcn ; le contenu affiché est piloté par le signal partagé.
#[component]
pub fn TabsList(#[prop(into)] aria_label: String, children: Children) -> impl IntoView {
    view! {
        <div
            role="tablist"
            aria-label=aria_label
            class="bg-muted text-muted-foreground inline-flex h-9 w-fit items-center justify-center rounded-lg p-[3px]"
        >
            {children()}
        </div>
    }
}

#[component]
pub fn TabsTrigger(
    value: &'static str,
    active: RwSignal<&'static str>,
    children: Children,
) -> impl IntoView {
    let is_active = move || active.get() == value;
    view! {
        <button
            type="button"
            role="tab"
            aria-selected=move || is_active().to_string()
            data-state=move || if is_active() { "active" } else { "inactive" }
            class="data-[state=active]:bg-background dark:data-[state=active]:text-foreground focus-visible:border-ring focus-visible:ring-ring/50 dark:data-[state=active]:border-input dark:data-[state=active]:bg-input/30 text-foreground dark:text-muted-foreground inline-flex h-[calc(100%-1px)] flex-1 items-center justify-center gap-1.5 rounded-md border border-transparent px-3 py-1 text-sm font-medium whitespace-nowrap transition-[color,box-shadow] outline-none focus-visible:ring-[3px] data-[state=active]:shadow-sm"
            on:click=move |_| active.set(value)
        >
            {children()}
        </button>
    }
}
