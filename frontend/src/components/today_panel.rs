use chrono::NaiveDateTime;
use leptos::prelude::*;
use shared::{Context, ContextId, Task, TodayView};

use super::new_task_form::NewTaskForm;
use super::task_item::{
    ContextLabel, FrogIcon, TaskItem, format_due_date, format_long_date, local_now,
    priority_variant, run_reporting,
};
use super::ui::{
    Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader,
    CardTitle, Checkbox, Icon, icons,
};
use crate::api::{self, ApiError};

/// Écran « Aujourd'hui » : la grenouille épinglée en haut, puis les tâches à échéance.
#[component]
pub fn TodayPanel(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    tasks_version: RwSignal<u32>,
) -> impl IntoView {
    let today_view = LocalResource::new(move || {
        tasks_version.track();
        api::get_today()
    });
    let action_error = RwSignal::new(None::<String>);
    let context_of = move |id: ContextId| {
        contexts
            .get()
            .and_then(Result::ok)
            .and_then(|list| list.into_iter().find(|context| context.id == id))
    };

    view! {
        <div class="mx-auto flex max-w-3xl flex-col gap-6 p-8">
            <header>
                <h1 class="text-2xl font-semibold tracking-tight">"Aujourd'hui"</h1>
                <p class="text-muted-foreground text-sm first-letter:uppercase">
                    {format_long_date(local_now().date())}
                </p>
            </header>
            <NewTaskForm contexts action_error due_today=true />
            {move || {
                action_error
                    .get()
                    .map(|message| {
                        view! { <p class="text-destructive text-sm" role="alert">{message}</p> }
                    })
            }}
            {move || match today_view.get() {
                None => view! { <p class="text-muted-foreground text-sm">"Chargement…"</p> }.into_any(),
                Some(Err(err)) => {
                    view! { <p class="text-destructive text-sm" role="alert">{err.to_string()}</p> }
                        .into_any()
                }
                Some(Ok(TodayView { frog, tasks })) => {
                    let now = local_now();
                    let frog_context = frog.as_ref().and_then(|task| context_of(task.context_id));
                    view! {
                        <FrogCard frog context=frog_context now action_error />
                        <DueTasksCard tasks now action_error context_of />
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

#[component]
fn FrogCard(
    frog: Option<Task>,
    context: Option<Context>,
    now: NaiveDateTime,
    action_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let Some(task) = frog else {
        return view! {
            <div class="text-muted-foreground flex items-center gap-3 rounded-xl border border-dashed p-6 text-sm">
                <span class="size-5 shrink-0">
                    <FrogIcon filled=false />
                </span>
                "Pas encore de grenouille. Choisis la tâche la plus importante de la journée avec l'étoile d'une liste."
            </div>
        }
            .into_any();
    };
    let id = task.id;
    let title_class = if task.is_completed {
        "text-muted-foreground text-lg font-semibold line-through"
    } else {
        "text-lg font-semibold"
    };
    let complete_label = format!("Marquer « {} » comme terminée", task.title);

    view! {
        <Card class="border-amber-500/40 bg-amber-500/5 gap-4">
            <CardHeader>
                <CardDescription class="flex items-center gap-1.5 font-medium text-amber-600 dark:text-amber-400">
                    <span class="size-4">
                        <FrogIcon filled=true />
                    </span>
                    "Grenouille du jour"
                </CardDescription>
            </CardHeader>
            <CardContent class="flex items-center gap-3">
                <Checkbox
                    checked=task.is_completed
                    aria_label=complete_label
                    on:click=move |_| {
                        run_reporting(action_error, async move {
                            api::toggle_task_completed(id).await.map(drop)
                        });
                    }
                />
                <div class="flex flex-1 flex-col gap-1">
                    <span class=title_class>{task.title}</span>
                    <div class="flex flex-wrap items-center gap-2">
                        {context.map(|context| view! { <ContextLabel context /> })}
                        {task
                            .due_date
                            .map(|due| {
                                view! {
                                    <span class="text-muted-foreground text-xs tabular-nums">
                                        {format_due_date(due, now.date())}
                                    </span>
                                }
                            })}
                        <Badge variant=priority_variant(task.priority)>{task.priority.label()}</Badge>
                    </div>
                </div>
                <Button
                    size=ButtonSize::Sm
                    on:click=move |_| {
                        run_reporting(action_error, async move {
                            api::start_focus(id).await.map(drop)
                        });
                    }
                >
                    <Icon paths=icons::TIMER />
                    "Focus"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on:click=move |_| run_reporting(action_error, api::clear_frog())
                >
                    "Retirer"
                </Button>
            </CardContent>
        </Card>
    }
        .into_any()
}

#[component]
fn DueTasksCard(
    tasks: Vec<Task>,
    now: NaiveDateTime,
    action_error: RwSignal<Option<String>>,
    context_of: impl Fn(ContextId) -> Option<Context> + 'static,
) -> impl IntoView {
    let open = tasks.iter().filter(|task| !task.is_completed).count();
    let content = if tasks.is_empty() {
        view! {
            <p class="text-muted-foreground py-6 text-center text-sm">
                "Rien à échéance aujourd'hui."
            </p>
        }
        .into_any()
    } else {
        view! {
            <ul class="flex flex-col">
                {tasks
                    .into_iter()
                    .map(|task| {
                        let context = context_of(task.context_id);
                        view! { <TaskItem task now action_error context /> }
                    })
                    .collect_view()}
            </ul>
        }
        .into_any()
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"À échéance"</CardTitle>
                <CardDescription>{format!("{open} à faire, retards compris")}</CardDescription>
            </CardHeader>
            <CardContent>{content}</CardContent>
        </Card>
    }
}
