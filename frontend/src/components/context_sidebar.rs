use leptos::prelude::*;
use shared::{Context, ContextId};

use super::ui::{Button, ButtonSize, ButtonVariant, cn};
use crate::api::ApiError;

const ITEM: &str = "flex w-full items-center gap-2.5 rounded-md px-3 py-2 text-left text-sm transition-colors outline-none hover:bg-accent hover:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";
const ITEM_ACTIVE: &str = "bg-accent text-accent-foreground font-medium";

/// Barre latérale : bascule instantanée entre les contextes (méthode PARA).
#[component]
pub fn ContextSidebar(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    selected: RwSignal<Option<ContextId>>,
    is_dark: RwSignal<bool>,
) -> impl IntoView {
    view! {
        <aside class="bg-muted/40 flex w-60 shrink-0 flex-col border-r">
            <div class="px-5 py-5">
                <span class="text-lg font-semibold tracking-tight">"TaskFlow"</span>
            </div>
            <nav class="flex flex-1 flex-col gap-1 px-2" aria-label="Contextes">
                {move || match contexts.get() {
                    None => {
                        view! { <p class="text-muted-foreground px-3 text-sm">"Chargement…"</p> }
                            .into_any()
                    }
                    Some(Err(err)) => {
                        view! { <p class="text-destructive px-3 text-sm">{err.to_string()}</p> }
                            .into_any()
                    }
                    Some(Ok(list)) => {
                        list.into_iter()
                            .map(|context| view! { <ContextItem context selected /> })
                            .collect_view()
                            .into_any()
                    }
                }}
            </nav>
            <div class="border-t p-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="w-full justify-start"
                    on:click=move |_| is_dark.update(|dark| *dark = !*dark)
                >
                    {move || if is_dark.get() { "Thème clair" } else { "Thème sombre" }}
                </Button>
            </div>
        </aside>
    }
}

#[component]
fn ContextItem(context: Context, selected: RwSignal<Option<ContextId>>) -> impl IntoView {
    let id = context.id;
    let is_active = move || selected.get() == Some(id);
    // color_hex est contraint par un CHECK SQL (#RRGGBB) : pas d'injection CSS possible.
    let dot_style = format!("background-color: {}", context.color_hex);
    view! {
        <button
            type="button"
            class=move || cn(&[ITEM, if is_active() { ITEM_ACTIVE } else { "" }])
            aria-current=move || is_active().then_some("page")
            on:click=move |_| selected.set(Some(id))
        >
            <span class="size-2.5 shrink-0 rounded-full" style=dot_style aria-hidden="true" />
            <span class="truncate">{context.name}</span>
        </button>
    }
}
