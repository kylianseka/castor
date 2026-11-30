use std::future::Future;

use chrono::{NaiveDate, NaiveDateTime};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};
use shared::{Context, ContextId, NewTask, Priority, Task};

use super::ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardHeader, CardTitle, Checkbox, Input, cn,
};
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
    let new_title = RwSignal::new(String::new());

    let context_name = move || {
        contexts
            .get()
            .and_then(Result::ok)
            .and_then(|list| list.into_iter().find(|context| context.id == context_id))
            .map_or_default(|context| context.name)
    };

    let submit = move || {
        let title = new_title.get();
        if title.trim().is_empty() {
            return;
        }
        let input = NewTask {
            context_id,
            title,
            priority: Priority::Low,
            due_date: None,
        };
        run_reporting(action_error, async move {
            api::create_task(input).await?;
            new_title.set(String::new());
            Ok(())
        });
    };

    view! {
        <div class="mx-auto flex max-w-3xl flex-col gap-6 p-8">
            <Card>
                <CardHeader>
                    <CardTitle class="text-xl">{context_name}</CardTitle>
                    <CardDescription>{move || summary(tasks.get())}</CardDescription>
                </CardHeader>
                <CardContent class="flex flex-col gap-4">
                    <form
                        class="flex gap-2"
                        on:submit=move |ev: SubmitEvent| {
                            ev.prevent_default();
                            submit();
                        }
                    >
                        <Input
                            value=new_title
                            placeholder="Nouvelle tâche…"
                            aria_label="Titre de la nouvelle tâche"
                        />
                        <Button on:click=move |_| submit()>"Ajouter"</Button>
                    </form>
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

#[component]
fn TaskItem(
    task: Task,
    now: NaiveDateTime,
    action_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let id = task.id;
    let is_overdue = !task.is_completed && task.due_date.is_some_and(|due| due < now);
    let title_class = cn(&[
        "flex-1 truncate text-sm",
        if task.is_completed {
            "text-muted-foreground line-through"
        } else {
            ""
        },
    ]);
    let aria_label = format!("Marquer « {} » comme terminée", task.title);
    let delete_label = format!("Supprimer « {} »", task.title);

    view! {
        <li class="group hover:bg-accent/50 flex items-center gap-3 rounded-md px-2 py-2">
            <Checkbox
                checked=task.is_completed
                aria_label=aria_label
                on:click=move |_| {
                    run_reporting(action_error, async move {
                        api::toggle_task_completed(id).await.map(drop)
                    });
                }
            />
            <span class=title_class>{task.title}</span>
            {task
                .due_date
                .map(|due| {
                    view! {
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {format_due_date(due, now.date())}
                        </span>
                    }
                })}
            {is_overdue.then(|| view! { <Badge variant=BadgeVariant::Destructive>"En retard"</Badge> })}
            <Badge variant=priority_variant(task.priority)>{task.priority.label()}</Badge>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="size-8 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
                on:click=move |_| run_reporting(action_error, api::delete_task(id))
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d="M3 6h18" />
                    <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
                    <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
                </svg>
                <span class="sr-only">{delete_label}</span>
            </Button>
        </li>
    }
}

/// Lance une action asynchrone et affiche son erreur éventuelle au lieu de l'ignorer.
fn run_reporting(
    action_error: RwSignal<Option<String>>,
    action: impl Future<Output = Result<(), ApiError>> + 'static,
) {
    spawn_local(async move {
        match action.await {
            Ok(()) => action_error.set(None),
            Err(err) => action_error.set(Some(err.to_string())),
        }
    });
}

fn summary(tasks: Option<Result<Vec<Task>, ApiError>>) -> String {
    let Some(Ok(list)) = tasks else {
        return String::new();
    };
    let done = list.iter().filter(|task| task.is_completed).count();
    let open = list.len() - done;
    format!("{open} à faire · {done} terminée(s)")
}

const fn priority_variant(priority: Priority) -> BadgeVariant {
    match priority {
        Priority::High => BadgeVariant::Default,
        Priority::Medium => BadgeVariant::Secondary,
        Priority::Low => BadgeVariant::Outline,
    }
}

fn format_due_date(due: NaiveDateTime, today: NaiveDate) -> String {
    if due.date() == today {
        due.format("Aujourd'hui %H:%M").to_string()
    } else {
        due.format("%d/%m %H:%M").to_string()
    }
}

/// Heure locale du navigateur : chrono n'a pas d'horloge en WebAssembly sans feature dédiée.
fn local_now() -> NaiveDateTime {
    let date = js_sys::Date::new_0();
    let parts = (
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date(),
        date.get_hours(),
        date.get_minutes(),
        date.get_seconds(),
    );
    #[allow(
        clippy::cast_possible_wrap,
        reason = "l'année JavaScript tient largement dans un i32"
    )]
    let year = parts.0 as i32;
    NaiveDate::from_ymd_opt(year, parts.1, parts.2)
        .and_then(|day| day.and_hms_opt(parts.3, parts.4, parts.5))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S").expect("date valide")
    }

    #[test]
    fn due_date_today_is_labelled() {
        let today = at("2026-12-04T09:00:00").date();
        assert_eq!(
            format_due_date(at("2026-12-04T14:00:00"), today),
            "Aujourd'hui 14:00"
        );
        assert_eq!(
            format_due_date(at("2026-12-05T08:30:00"), today),
            "05/12 08:30"
        );
    }
}
