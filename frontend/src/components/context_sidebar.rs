use leptos::prelude::*;
use shared::Context;

use super::command_palette::PaletteOpen;
use super::focus_bar::{FocusSignal, format_clock};
use super::ui::{Icon, cn, icons};
use crate::api::ApiError;
use crate::screen::Screen;

const ITEM: &str = "flex w-full items-center gap-2.5 rounded-md px-3 py-2 text-left text-sm transition-colors outline-none hover:bg-accent hover:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";
const ITEM_ACTIVE: &str = "bg-accent text-accent-foreground font-medium";

/// Barre latérale : écran Aujourd'hui et bascule entre les contextes (méthode PARA).
#[component]
pub fn ContextSidebar(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    screen: RwSignal<Screen>,
) -> impl IntoView {
    let is_today = move || screen.get() == Screen::Today;
    let is_settings = move || screen.get() == Screen::Settings;
    let palette = use_context::<PaletteOpen>().map(|PaletteOpen(open)| open);
    view! {
        <aside class="bg-muted/40 flex w-60 shrink-0 flex-col border-r">
            <div class="flex items-center gap-2.5 px-5 py-5">
                <img src="/castor.svg" alt="" class="size-8 shrink-0" />
                <span class="text-lg font-semibold tracking-tight">"Castor"</span>
            </div>
            {palette
                .map(|open| {
                    view! {
                        <div class="px-2 pb-2">
                            <button
                                type="button"
                                class="text-muted-foreground hover:bg-accent hover:text-accent-foreground bg-background flex w-full items-center gap-2 rounded-md border px-3 py-1.5 text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                on:click=move |_| open.set(true)
                            >
                                <Icon paths=icons::SEARCH />
                                <span class="flex-1 text-left">"Rechercher…"</span>
                                <kbd class="bg-muted rounded border px-1.5 font-mono text-[10px]">"Ctrl K"</kbd>
                            </button>
                        </div>
                    }
                })}
            <nav class="flex flex-1 flex-col gap-1 px-2" aria-label="Navigation">
                <button
                    type="button"
                    class=move || cn(&[ITEM, if is_today() { ITEM_ACTIVE } else { "" }])
                    aria-current=move || is_today().then_some("page")
                    on:click=move |_| screen.set(Screen::Today)
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="size-4 shrink-0"
                        aria-hidden="true"
                    >
                        <circle cx="12" cy="12" r="4" />
                        <path d="M12 2v2" />
                        <path d="M12 20v2" />
                        <path d="m4.93 4.93 1.41 1.41" />
                        <path d="m17.66 17.66 1.41 1.41" />
                        <path d="M2 12h2" />
                        <path d="M20 12h2" />
                        <path d="m6.34 17.66-1.41 1.41" />
                        <path d="m19.07 4.93-1.41 1.41" />
                    </svg>
                    "Aujourd'hui"
                </button>
                <FocusNavItem screen />
                <p class="text-muted-foreground mt-4 mb-1 px-3 text-xs font-medium">"Contextes"</p>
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
                            .map(|context| view! { <ContextItem context screen /> })
                            .collect_view()
                            .into_any()
                    }
                }}
            </nav>
            <div class="border-t p-2">
                <button
                    type="button"
                    class=move || cn(&[ITEM, if is_settings() { ITEM_ACTIVE } else { "" }])
                    aria-current=move || is_settings().then_some("page")
                    on:click=move |_| screen.set(Screen::Settings)
                >
                    <Icon paths=icons::SETTINGS />
                    "Paramètres"
                </button>
            </div>
        </aside>
    }
}

#[component]
fn ContextItem(context: Context, screen: RwSignal<Screen>) -> impl IntoView {
    let target = Screen::Context(context.id);
    let is_active = move || screen.get() == target;
    // color_hex est contraint par un CHECK SQL (#RRGGBB) : pas d'injection CSS possible.
    let dot_style = format!("background-color: {}", context.color_hex);
    view! {
        <button
            type="button"
            class=move || cn(&[ITEM, if is_active() { ITEM_ACTIVE } else { "" }])
            aria-current=move || is_active().then_some("page")
            on:click=move |_| screen.set(target)
        >
            <span class="size-2.5 shrink-0 rounded-full" style=dot_style aria-hidden="true" />
            <span class="truncate">{context.name}</span>
        </button>
    }
}

/// Entrée « Focus » avec le temps restant, visible seulement pendant un focus.
#[component]
fn FocusNavItem(screen: RwSignal<Screen>) -> impl IntoView {
    let focus = use_context::<FocusSignal>();
    let is_focus = move || screen.get() == Screen::Focus;
    move || {
        focus
            .and_then(|signal| signal.snapshot.get())
            .map(|current| {
                view! {
                    <button
                        type="button"
                        class=move || cn(&[ITEM, if is_focus() { ITEM_ACTIVE } else { "" }])
                        aria-current=move || is_focus().then_some("page")
                        on:click=move |_| screen.set(Screen::Focus)
                    >
                        <Icon paths=icons::TIMER />
                        <span class="flex-1">"Focus"</span>
                        <span class="text-muted-foreground font-mono text-xs tabular-nums">
                            {format_clock(current.remaining_seconds)}
                        </span>
                    </button>
                }
            })
    }
}
