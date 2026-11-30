use leptos::{ev, logging, prelude::*, task::spawn_local};
use serde::de::DeserializeOwned;
use shared::{AppSettings, TasksChanged, event};

use crate::api;
use crate::components::{
    CommandPalette, ContextSidebar, ExpandedTask, FocusBar, FocusScreen, PaletteOpen,
    SettingsPanel, TaskPanel, TodayPanel, provide_focus_signal,
};
use crate::screen::Screen;
use crate::theme;

#[component]
pub fn App() -> impl IntoView {
    // Incrémentés à chaque événement du backend pour recharger les données concernées.
    let tasks_version = RwSignal::new(0_u32);
    let contexts_version = RwSignal::new(0_u32);
    let contexts = LocalResource::new(move || {
        contexts_version.track();
        api::list_contexts()
    });
    let settings = LocalResource::new(api::get_settings);
    let screen = RwSignal::new(Screen::Today);
    provide_context(ExpandedTask(RwSignal::new(None)));
    provide_focus_signal();
    let palette_open = RwSignal::new(false);
    provide_context(PaletteOpen(palette_open));
    // Ctrl+K ouvre ou ferme la palette depuis n'importe quel écran.
    let _palette_shortcut = window_event_listener(ev::keydown, move |event| {
        if (event.ctrl_key() || event.meta_key()) && event.key().eq_ignore_ascii_case("k") {
            event.prevent_default();
            palette_open.update(|open| *open = !*open);
        }
    });

    subscribe(event::TASKS_CHANGED, move |_: TasksChanged| {
        bump(tasks_version);
    });
    // Supprimer un contexte supprime aussi ses tâches : on recharge les deux.
    subscribe(event::CONTEXTS_CHANGED, move |(): ()| {
        bump(contexts_version);
        bump(tasks_version);
    });
    subscribe(event::SETTINGS_CHANGED, move |_: AppSettings| {
        settings.refetch();
    });
    // « Agrandir » depuis la barre flottante ouvre l'écran Focus plein.
    subscribe(event::FOCUS_EXPANDED, move |(): ()| {
        screen.set(Screen::Focus);
    });

    Effect::new(move |_| {
        if let Some(Ok(current)) = settings.get() {
            theme::apply(current.theme);
        }
    });
    // Revient à « Aujourd'hui » si le contexte affiché vient d'être supprimé.
    Effect::new(move |_| {
        if let Some(Ok(list)) = contexts.get()
            && let Screen::Context(id) = screen.get_untracked()
            && !list.iter().any(|context| context.id == id)
        {
            screen.set(Screen::Today);
        }
    });

    view! {
        <div class="flex h-screen">
            <ContextSidebar contexts screen />
            <div class="flex min-w-0 flex-1 flex-col">
            <Show when=move || screen.get() != Screen::Focus>
                <FocusBar floating=false />
            </Show>
            <main class="flex-1 overflow-y-auto">
                {move || match screen.get() {
                    Screen::Today => view! { <TodayPanel contexts tasks_version /> }.into_any(),
                    Screen::Context(context_id) => {
                        view! { <TaskPanel context_id contexts tasks_version /> }.into_any()
                    }
                    Screen::Settings => view! { <SettingsPanel contexts settings /> }.into_any(),
                    Screen::Focus => view! { <FocusScreen contexts /> }.into_any(),
                }}
            </main>
            </div>
            <CommandPalette contexts screen />
        </div>
    }
}

fn bump(version: RwSignal<u32>) {
    version.update(|value| *value = value.wrapping_add(1));
}

fn subscribe<T: DeserializeOwned + 'static>(name: &'static str, callback: impl FnMut(T) + 'static) {
    spawn_local(async move {
        if let Err(err) = api::listen(name, callback).await {
            logging::error!("abonnement à « {name} » impossible : {err}");
        }
    });
}
