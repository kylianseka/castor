use chrono::NaiveDateTime;
use leptos::{ev::SubmitEvent, prelude::*};
use shared::{Context, ContextId, NewTask, Priority, Task};

use super::task_item::{TaskItem, local_now, run_reporting};
use super::ui::{
    Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Input, NativeSelect,
};
use crate::api::{self, ApiError};

/// Format produit par `<input type="datetime-local">`.
const DATETIME_LOCAL_FORMAT: &str = "%Y-%m-%dT%H:%M";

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
                    <NewTaskForm context_id action_error />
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

/// Saisie d'une tâche : titre, priorité et échéance facultative.
#[component]
fn NewTaskForm(context_id: ContextId, action_error: RwSignal<Option<String>>) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let priority = RwSignal::new(priority_value(Priority::Low).to_owned());
    let due = RwSignal::new(String::new());

    let submit = move || {
        let raw_title = title.get();
        if raw_title.trim().is_empty() {
            return;
        }
        let due_date = match parse_due(&due.get()) {
            Ok(due_date) => due_date,
            Err(message) => {
                action_error.set(Some(message));
                return;
            }
        };
        let input = NewTask {
            context_id,
            title: raw_title,
            priority: parse_priority(&priority.get()),
            due_date,
        };
        run_reporting(action_error, async move {
            api::create_task(input).await?;
            title.set(String::new());
            due.set(String::new());
            Ok(())
        });
    };

    view! {
        <form
            class="flex flex-wrap gap-2"
            on:submit=move |ev: SubmitEvent| {
                ev.prevent_default();
                submit();
            }
        >
            <Input
                value=title
                placeholder="Nouvelle tâche…"
                aria_label="Titre de la nouvelle tâche"
                class="min-w-48 flex-1"
            />
            <NativeSelect value=priority aria_label="Priorité">
                {[Priority::Low, Priority::Medium, Priority::High]
                    .into_iter()
                    .map(|level| {
                        view! { <option value=priority_value(level)>{level.label()}</option> }
                    })
                    .collect_view()}
            </NativeSelect>
            <Input
                value=due
                input_type="datetime-local"
                aria_label="Échéance"
                class="w-auto"
            />
            <Button on:click=move |_| submit()>"Ajouter"</Button>
        </form>
    }
}

const fn priority_value(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Medium => "medium",
        Priority::High => "high",
    }
}

/// Les valeurs viennent des `<option>` générées par `priority_value` : tout autre
/// texte est impossible en pratique et retombe sur la priorité par défaut.
fn parse_priority(value: &str) -> Priority {
    match value {
        "medium" => Priority::Medium,
        "high" => Priority::High,
        _ => Priority::Low,
    }
}

fn parse_due(raw: &str) -> Result<Option<NaiveDateTime>, String> {
    if raw.is_empty() {
        return Ok(None);
    }
    NaiveDateTime::parse_from_str(raw, DATETIME_LOCAL_FORMAT)
        .map(Some)
        .map_err(|err| format!("échéance « {raw} » invalide : {err}"))
}

fn summary(tasks: Option<Result<Vec<Task>, ApiError>>) -> String {
    let Some(Ok(list)) = tasks else {
        return String::new();
    };
    let done = list.iter().filter(|task| task.is_completed).count();
    let open = list.len() - done;
    format!("{open} à faire · {done} terminée(s)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_values_round_trip() {
        for level in [Priority::Low, Priority::Medium, Priority::High] {
            assert_eq!(parse_priority(priority_value(level)), level);
        }
    }

    #[test]
    fn due_date_parses_datetime_local_and_accepts_empty() {
        assert_eq!(parse_due(""), Ok(None));
        assert_eq!(
            parse_due("2026-12-04T14:00"),
            Ok(NaiveDateTime::parse_from_str("2026-12-04T14:00:00", "%Y-%m-%dT%H:%M:%S").ok())
        );
        assert!(parse_due("vendredi").is_err());
    }
}
