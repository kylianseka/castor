use leptos::{logging, prelude::*, task::spawn_local};

use crate::api;
use crate::components::{ContextSidebar, ExpandedTask, TaskPanel, TodayPanel};
use crate::screen::Screen;

#[component]
pub fn App() -> impl IntoView {
    let is_dark = RwSignal::new(false);
    Effect::new(move |_| apply_theme(is_dark.get()));

    let contexts = LocalResource::new(api::list_contexts);
    let screen = RwSignal::new(Screen::Today);
    provide_context(ExpandedTask(RwSignal::new(None)));
    // Incrémenté à chaque événement `tasks-changed` pour recharger l'écran affiché.
    let tasks_version = RwSignal::new(0_u32);

    spawn_local(async move {
        let subscription = api::on_tasks_changed(move |_| {
            tasks_version.update(|version| *version = version.wrapping_add(1));
        })
        .await;
        if let Err(err) = subscription {
            logging::error!("abonnement aux changements de tâches impossible : {err}");
        }
    });

    view! {
        <div class="flex h-screen">
            <ContextSidebar contexts screen is_dark />
            <main class="flex-1 overflow-y-auto">
                {move || match screen.get() {
                    Screen::Today => view! { <TodayPanel contexts tasks_version /> }.into_any(),
                    Screen::Context(context_id) => {
                        view! { <TaskPanel context_id contexts tasks_version /> }.into_any()
                    }
                }}
            </main>
        </div>
    }
}

fn apply_theme(is_dark: bool) {
    let Some(root) = document().document_element() else {
        logging::error!("élément racine du document introuvable");
        return;
    };
    let result = if is_dark {
        root.set_attribute("class", "dark")
    } else {
        root.remove_attribute("class")
    };
    if let Err(err) = result {
        logging::error!("impossible d'appliquer le thème : {err:?}");
    }
}
