use leptos::{logging, prelude::*, task::spawn_local};
use shared::ContextId;

use crate::api;
use crate::components::{ContextSidebar, TaskPanel};

#[component]
pub fn App() -> impl IntoView {
    let is_dark = RwSignal::new(false);
    Effect::new(move |_| apply_theme(is_dark.get()));

    let contexts = LocalResource::new(api::list_contexts);
    let selected = RwSignal::new(None::<ContextId>);
    // Incrémenté à chaque événement `tasks-changed` pour recharger la liste affichée.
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

    // Sélectionne le premier contexte (Inbox) une fois la liste chargée.
    Effect::new(move |_| {
        if selected.get_untracked().is_some() {
            return;
        }
        if let Some(Ok(list)) = contexts.get()
            && let Some(first) = list.first()
        {
            selected.set(Some(first.id));
        }
    });

    view! {
        <div class="flex h-screen">
            <ContextSidebar contexts selected is_dark />
            <main class="flex-1 overflow-y-auto">
                {move || {
                    selected
                        .get()
                        .map(|context_id| view! { <TaskPanel context_id contexts tasks_version /> })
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
