use leptos::prelude::*;
use shared::{Context, ContextId, Task};

use super::new_task_form::NewTaskForm;
use super::task_item::{TaskItem, local_now};
use super::ui::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::api::{self, ApiError};

/// Liste des tâches d'un contexte, avec ajout, complétion et suppression.
#[component]
pub fn TaskPanel(
    context_id: ContextId,
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    tasks_version: RwSignal<u32>,
) -> impl IntoView {
    let tasks = LocalResource::new(move || {
        tasks_version.track();
        api::list_tasks(context_id)
    });
    let action_error = RwSignal::new(None::<String>);

    let context_name = move || {
        contexts
            .get()
            .and_then(Result::ok)
            .and_then(|list| list.into_iter().find(|context| context.id == context_id))
            .map_or_default(|context| context.name)
    };

    view! {
        <div class="mx-auto flex max-w-3xl flex-col gap-6 p-8">
            <Card>
                <CardHeader>
                    <CardTitle class="text-xl">{context_name}</CardTitle>
                    <CardDescription>{move || summary(tasks.get())}</CardDescription>
                </CardHeader>
                <CardContent class="flex flex-col gap-4">
                    <NewTaskForm contexts action_error default_context=Some(context_id) />
                    {move || {
                        action_error
                            .get()
                            .map(|message| {
                                view! { <p class="text-destructive text-sm" role="alert">{message}</p> }
                            })
                    }}
                    {move || match tasks.get() {
                        None => view! { <p class="text-muted-foreground text-sm">"Chargement…"</p> }.into_any(),
                        Some(Err(err)) => {
                            view! { <p class="text-destructive text-sm" role="alert">{err.to_string()}</p> }
                                .into_any()
                        }
                        Some(Ok(list)) if list.is_empty() => {
                            view! {
                                <p class="text-muted-foreground py-6 text-center text-sm">
                                    "Aucune tâche dans ce contexte."
                                </p>
                            }
                                .into_any()
                        }
                        Some(Ok(list)) => {
                            let now = local_now();
                            view! {
                                <ul class="flex flex-col">
                                    {list
                                        .into_iter()
                                        .map(|task| view! { <TaskItem task now action_error /> })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }
                    }}
                </CardContent>
            </Card>
        </div>
    }
}

fn summary(tasks: Option<Result<Vec<Task>, ApiError>>) -> String {
    let Some(Ok(list)) = tasks else {
        return String::new();
    };
    let done = list.iter().filter(|task| task.is_completed).count();
    let open = list.len() - done;
    format!("{open} à faire · {done} terminée(s)")
}
