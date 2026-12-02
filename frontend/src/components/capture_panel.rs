use leptos::{
    ev::{self, KeyboardEvent, SubmitEvent},
    html, logging,
    prelude::*,
    task::spawn_local,
};
use shared::Context;

use super::task_item::{ContextLabel, format_due_date, local_now, priority_variant};
use super::ui::{Badge, Input};
use crate::api::{self, ApiError};
use crate::theme;

/// Fenêtre de capture rapide : saisie en langage naturel avec aperçu du parsing.
#[component]
pub fn CapturePanel() -> impl IntoView {
    let contexts = LocalResource::new(api::list_contexts);
    let settings = LocalResource::new(api::get_settings);
    Effect::new(move |_| {
        if let Some(Ok(current)) = settings.get() {
            theme::apply(current.theme);
        }
    });
    let text = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<html::Input>::new();

    let focus_input = move || {
        if let Some(input) = input_ref.get_untracked() {
            if let Err(err) = input.focus() {
                logging::error!("focus de la saisie impossible : {err:?}");
            }
            input.select();
        }
    };
    // Au montage, puis à chaque réouverture de la fenêtre par le raccourci global.
    Effect::new(move |_| {
        if input_ref.get().is_some() {
            focus_input();
        }
    });
    // Contextes et thème ont pu changer dans la fenêtre principale depuis la dernière ouverture.
    let _refresh_on_show = window_event_listener(ev::focus, move |_| {
        contexts.refetch();
        settings.refetch();
        focus_input();
    });

    let submit = move || {
        let input = text.get();
        if input.trim().is_empty() {
            return;
        }
        spawn_local(async move {
            match api::capture_task(input).await {
                Ok(_) => {
                    text.set(String::new());
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
        });
    };

    let on_keydown = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" {
            spawn_local(async move {
                if let Err(err) = api::hide_capture_window().await {
                    error.set(Some(err.to_string()));
                }
            });
        }
    };

    view! {
        <div class="bg-background flex h-screen flex-col gap-3 border p-4">
            <form on:submit=move |ev: SubmitEvent| {
                ev.prevent_default();
                submit();
            }>
                <Input
                    value=text
                    node_ref=input_ref
                    placeholder="Rendre TP Spark vendredi 14h #ecole !haute"
                    aria_label="Saisie rapide d'une tâche"
                    class="h-11 text-base md:text-base"
                    on:keydown=on_keydown
                />
            </form>
            <CapturePreview text contexts />
            {move || match error.get() {
                Some(message) => {
                    view! { <p class="text-destructive text-xs" role="alert">{message}</p> }.into_any()
                }
                None => {
                    view! {
                        <p class="text-muted-foreground text-xs">
                            "Entrée pour enregistrer · Échap pour fermer"
                        </p>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// Aperçu en direct de ce que le parseur a compris.
#[component]
fn CapturePreview(
    text: RwSignal<String>,
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
) -> impl IntoView {
    move || {
        let input = text.get();
        if input.trim().is_empty() {
            return None;
        }
        let now = local_now();
        let parsed = capture::parse(&input, now);
        let context = contexts.get().and_then(Result::ok).and_then(|list| {
            capture::resolve_context(parsed.context_tag.as_deref(), &list).cloned()
        });
        let title = if parsed.title.is_empty() {
            view! { <span class="text-destructive">"Titre manquant"</span> }.into_any()
        } else {
            view! { <span class="truncate font-medium">{parsed.title}</span> }.into_any()
        };
        Some(view! {
            <div class="flex min-h-6 flex-wrap items-center gap-2 text-sm">
                {title}
                {context.map(|context| view! { <ContextLabel context /> })}
                {parsed
                    .priority
                    .map(|priority| {
                        view! { <Badge variant=priority_variant(priority)>{priority.label()}</Badge> }
                    })}
                {parsed
                    .due_date
                    .map(|due| {
                        view! {
                            <span class="text-muted-foreground text-xs tabular-nums">
                                {format_due_date(due, now.date())}
                            </span>
                        }
                    })}
            </div>
        })
    }
}
