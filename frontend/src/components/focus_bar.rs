use leptos::{prelude::*, task::spawn_local};
use shared::{Context, FocusPhase, FocusSnapshot, event};

use super::task_item::run_reporting;
use super::ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, Progress, cn, icons,
};
use crate::api::{self, ApiError};

/// État du focus partagé par contexte : un seul abonnement à `focus-tick` par fenêtre,
/// quel que soit le nombre de composants qui l'affichent.
#[derive(Debug, Clone, Copy)]
pub struct FocusSignal {
    pub snapshot: RwSignal<Option<FocusSnapshot>>,
    pub error: RwSignal<Option<String>>,
}

/// Crée l'état du focus de la fenêtre, s'abonne au minuteur et le fournit en contexte.
pub fn provide_focus_signal() -> FocusSignal {
    let signal = FocusSignal {
        snapshot: RwSignal::new(None),
        error: RwSignal::new(None),
    };
    spawn_local(async move {
        match api::get_focus_state().await {
            Ok(current) => signal.snapshot.set(current),
            Err(err) => signal.error.set(Some(err.to_string())),
        }
    });
    spawn_local(async move {
        let subscription = api::listen(event::FOCUS_TICK, move |next: Option<FocusSnapshot>| {
            signal.snapshot.set(next);
        });
        if let Err(err) = subscription.await {
            signal.error.set(Some(err.to_string()));
        }
    });
    provide_context(signal);
    signal
}

/// Focus en cours : barre flottante (`floating`) ou bandeau de la fenêtre principale.
/// L'état arrive chaque seconde du minuteur Rust via l'événement `focus-tick`.
#[component]
pub fn FocusBar(floating: bool) -> impl IntoView {
    let FocusSignal { snapshot, error } =
        use_context::<FocusSignal>().unwrap_or_else(provide_focus_signal);
    let contexts = LocalResource::new(api::list_contexts);

    move || {
        snapshot.get().map(|current| {
            view! { <FocusBarContent current floating contexts action_error=error /> }
        })
    }
}

#[component]
fn FocusBarContent(
    current: FocusSnapshot,
    floating: bool,
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    action_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let task_id = current.task_id;
    let is_break = current.phase == FocusPhase::Break;
    let percent = elapsed_percent(current.remaining_seconds, current.total_seconds);
    // color_hex est contraint par un CHECK SQL (#RRGGBB) : pas d'injection CSS possible.
    let dot_style = move || {
        contexts
            .get()
            .and_then(Result::ok)
            .and_then(|list| {
                list.into_iter()
                    .find(|context| context.id == current.context_id)
            })
            .map_or_default(|context| format!("background-color: {}", context.color_hex))
    };
    let container = cn(&[
        "flex items-center",
        if floating {
            "bg-background h-screen gap-2 rounded-lg border px-2.5"
        } else {
            "bg-muted/40 h-12 shrink-0 gap-3 border-b px-3"
        },
    ]);
    let phase_summary = format!(
        "{} · {} session(s) terminée(s)",
        current.phase.label(),
        current.completed_sessions
    );
    let drag_region = floating.then_some("");
    let title = current.task_title.clone();
    let title_tooltip = title.clone();

    view! {
        <div class=container data-tauri-drag-region=drag_region>
            <span class="bg-muted-foreground size-2.5 shrink-0 rounded-full" style=dot_style aria-hidden="true" />
            <span class=if floating { "min-w-0 flex-1 truncate text-xs font-medium" } else { "min-w-0 flex-1 truncate text-sm font-medium" } title=title_tooltip data-tauri-drag-region=drag_region>
                {title}
            </span>
            <Progress
                value=percent
                aria_label=format!("{} : {percent} %", current.phase.label())
                class=cn(&[
                    if floating { "w-14" } else { "w-24" },
                    if is_break { "[&>div]:bg-emerald-500" } else { "" },
                ])
            />
            <span
                class=if floating { "font-mono text-xs tabular-nums" } else { "font-mono text-sm tabular-nums" }
                title=phase_summary.clone()
            >
                {format_clock(current.remaining_seconds)}
            </span>
            {(!floating)
                .then(|| {
                    view! {
                        <Badge variant=if is_break { BadgeVariant::Outline } else { BadgeVariant::Secondary }>
                            {phase_summary}
                        </Badge>
                    }
                })}
            {move || action_error.get().map(|message| view! { <span class="text-destructive max-w-40 truncate text-xs" title=message.clone()>{message.clone()}</span> })}
            // Barre flottante : boutons de 28 px et icônes de 14 px pour tenir en 420×44.
            <div class=if floating { "flex items-center [&_button]:size-7 [&_svg]:size-3.5" } else { "flex items-center" }>
                {if current.is_paused {
                    view! {
                        <BarButton label="Reprendre" icon=icons::PLAY on_click=move || run_reporting(action_error, api::resume_focus()) />
                    }
                        .into_any()
                } else {
                    view! {
                        <BarButton label="Mettre en pause" icon=icons::PAUSE on_click=move || run_reporting(action_error, api::pause_focus()) />
                    }
                        .into_any()
                }}
                {is_break
                    .then(|| {
                        view! {
                            <BarButton label="Passer la pause" icon=icons::SKIP_FORWARD on_click=move || run_reporting(action_error, api::skip_break()) />
                        }
                    })}
                <BarButton
                    label="Ouvrir l'espace de travail"
                    icon=icons::FOLDER_OPEN
                    on_click=move || {
                        run_reporting(action_error, async move {
                            api::open_task_workspace(task_id).await.map(drop)
                        });
                    }
                />
                <BarButton
                    label="Terminer la tâche et arrêter le focus"
                    icon=icons::CHECK
                    on_click=move || {
                        run_reporting(action_error, async move {
                            api::toggle_task_completed(task_id).await?;
                            api::stop_focus().await
                        });
                    }
                />
                {if floating {
                    view! {
                        <BarButton label="Agrandir Castor" icon=icons::MAXIMIZE on_click=move || run_reporting(action_error, api::expand_focus()) />
                    }
                        .into_any()
                } else {
                    view! {
                        <BarButton label="Réduire en barre flottante" icon=icons::MINIMIZE on_click=move || run_reporting(action_error, api::show_focus_bar()) />
                    }
                        .into_any()
                }}
                <BarButton label="Arrêter le focus" icon=icons::SQUARE on_click=move || run_reporting(action_error, api::stop_focus()) />
            </div>
        </div>
    }
}

#[component]
fn BarButton(
    label: &'static str,
    icon: &'static [&'static str],
    on_click: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class="size-8"
            attr:title=label
            on:click=move |_| on_click()
        >
            <Icon paths=icon />
            <span class="sr-only">{label}</span>
        </Button>
    }
}

/// Temps restant au format `mm:ss`.
pub(super) fn format_clock(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// Part écoulée de la phase, en pourcentage entier.
pub(super) fn elapsed_percent(remaining_seconds: u32, total_seconds: u32) -> u32 {
    if total_seconds == 0 {
        return 100;
    }
    let elapsed = u64::from(total_seconds.saturating_sub(remaining_seconds));
    u32::try_from(elapsed * 100 / u64::from(total_seconds)).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_is_formatted_with_two_digits() {
        assert_eq!(format_clock(25 * 60), "25:00");
        assert_eq!(format_clock(14 * 60 + 32), "14:32");
        assert_eq!(format_clock(5), "00:05");
    }

    #[test]
    fn elapsed_percent_grows_from_zero_to_hundred() {
        assert_eq!(elapsed_percent(1500, 1500), 0);
        assert_eq!(elapsed_percent(750, 1500), 50);
        assert_eq!(elapsed_percent(0, 1500), 100);
        assert_eq!(elapsed_percent(0, 0), 100);
    }
}
