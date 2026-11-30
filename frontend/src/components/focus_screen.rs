use leptos::prelude::*;
use shared::{Context, FocusPhase, FocusSnapshot};

use super::focus_bar::{FocusSignal, elapsed_percent, format_clock, provide_focus_signal};
use super::task_item::{ContextLabel, run_reporting};
use super::ui::{
    Badge, BadgeVariant, Button, ButtonVariant, Card, CardContent, CardDescription, CardHeader,
    CardTitle, Icon, Progress, icons,
};
use crate::api::{self, ApiError};

/// Écran Focus plein (écran 4 du cahier des charges) : grand chronomètre,
/// tâche active et accès à ses ressources sans quitter le mode focus.
#[component]
pub fn FocusScreen(contexts: LocalResource<Result<Vec<Context>, ApiError>>) -> impl IntoView {
    let FocusSignal { snapshot, error } =
        use_context::<FocusSignal>().unwrap_or_else(provide_focus_signal);

    move || {
        match snapshot.get() {
        Some(current) => view! { <FocusDetails current contexts error /> }.into_any(),
        None => view! {
            <div class="mx-auto max-w-xl p-8">
                <Card>
                    <CardHeader>
                        <CardTitle>"Aucun focus en cours"</CardTitle>
                        <CardDescription>
                            "Lance un focus depuis une tâche (icône chronomètre), la grenouille du jour ou la palette Ctrl+K."
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        {move || error.get().map(|message| view! { <p class="text-destructive text-sm" role="alert">{message}</p> })}
                    </CardContent>
                </Card>
            </div>
        }
        .into_any(),
    }
    }
}

#[component]
fn FocusDetails(
    current: FocusSnapshot,
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let task_id = current.task_id;
    let is_break = current.phase == FocusPhase::Break;
    let percent = elapsed_percent(current.remaining_seconds, current.total_seconds);
    let context = move || {
        contexts
            .get()
            .and_then(Result::ok)
            .and_then(|list| list.into_iter().find(|item| item.id == current.context_id))
    };

    view! {
        <div class="mx-auto flex max-w-xl flex-col items-center gap-6 p-12 text-center">
            {move || context().map(|context| view! { <ContextLabel context /> })}
            <h1 class="text-2xl font-semibold tracking-tight">{current.task_title}</h1>
            <Badge variant=if is_break { BadgeVariant::Outline } else { BadgeVariant::Secondary }>
                {format!(
                    "{} · {} session(s) terminée(s)",
                    current.phase.label(),
                    current.completed_sessions,
                )}
            </Badge>
            <p class="font-mono text-8xl font-semibold tracking-tight tabular-nums" aria-live="polite">
                {format_clock(current.remaining_seconds)}
            </p>
            <Progress
                value=percent
                aria_label=format!("{} : {percent} %", current.phase.label())
                class=if is_break { "max-w-md [&>div]:bg-emerald-500" } else { "max-w-md" }
            />
            {move || error.get().map(|message| view! { <p class="text-destructive text-sm" role="alert">{message}</p> })}
            <div class="flex flex-wrap justify-center gap-2">
                {if current.is_paused {
                    view! {
                        <Button on:click=move |_| run_reporting(error, api::resume_focus())>
                            <Icon paths=icons::PLAY />
                            "Reprendre"
                        </Button>
                    }
                        .into_any()
                } else {
                    view! {
                        <Button on:click=move |_| run_reporting(error, api::pause_focus())>
                            <Icon paths=icons::PAUSE />
                            "Pause"
                        </Button>
                    }
                        .into_any()
                }}
                {is_break
                    .then(|| {
                        view! {
                            <Button variant=ButtonVariant::Outline on:click=move |_| run_reporting(error, api::skip_break())>
                                <Icon paths=icons::SKIP_FORWARD />
                                "Passer la pause"
                            </Button>
                        }
                    })}
                <Button
                    variant=ButtonVariant::Outline
                    on:click=move |_| {
                        run_reporting(error, async move {
                            api::open_task_workspace(task_id).await.map(drop)
                        });
                    }
                >
                    <Icon paths=icons::FOLDER_OPEN />
                    "Espace de travail"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    on:click=move |_| {
                        run_reporting(error, async move {
                            api::toggle_task_completed(task_id).await?;
                            api::stop_focus().await
                        });
                    }
                >
                    <Icon paths=icons::CHECK />
                    "Terminer la tâche"
                </Button>
                <Button variant=ButtonVariant::Outline on:click=move |_| run_reporting(error, api::show_focus_bar())>
                    <Icon paths=icons::MINIMIZE />
                    "Réduire en barre"
                </Button>
                <Button variant=ButtonVariant::Ghost on:click=move |_| run_reporting(error, api::stop_focus())>
                    <Icon paths=icons::SQUARE />
                    "Arrêter"
                </Button>
            </div>
        </div>
    }
}
