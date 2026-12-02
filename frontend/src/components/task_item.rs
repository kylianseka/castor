use std::future::Future;

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use leptos::{prelude::*, task::spawn_local};
use shared::{Context, Priority, Task, TaskId};

use super::resource_panel::ResourcePanel;
use super::ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Checkbox, Icon, cn, icons,
};
use crate::api::{self, ApiError};

const HOVER_ACTION: &str = "size-8 opacity-0 group-hover:opacity-100 focus-visible:opacity-100";

/// Tâche dont le panneau des ressources est déplié. Partagé par contexte Leptos pour
/// survivre au rechargement de la liste après chaque modification.
#[derive(Debug, Clone, Copy)]
pub struct ExpandedTask(pub RwSignal<Option<TaskId>>);

/// Ligne de tâche : complétion, échéance, priorité et actions.
/// `context` est affiché quand la liste mélange plusieurs contextes (écran Aujourd'hui).
#[component]
pub fn TaskItem(
    task: Task,
    now: NaiveDateTime,
    action_error: RwSignal<Option<String>>,
    #[prop(default = None)] context: Option<Context>,
) -> impl IntoView {
    let id = task.id;
    let is_overdue = !task.is_completed && task.due_date.is_some_and(|due| due < now);
    let expanded = use_context::<ExpandedTask>()
        .unwrap_or_else(|| ExpandedTask(RwSignal::new(None)))
        .0;
    let title_class = cn(&[
        "flex-1 truncate text-sm",
        if task.is_completed {
            "text-muted-foreground line-through"
        } else {
            ""
        },
    ]);
    let complete_label = format!("Marquer « {} » comme terminée", task.title);
    let actions = TaskActionsProps {
        id,
        title: task.title.clone(),
        is_frog: task.is_frog,
        has_resources: !task.resources.is_empty(),
        has_missing: task.resources.iter().any(|resource| !resource.exists),
        expanded,
        action_error,
    };
    let resources = task.resources;

    view! {
        <li class="group hover:bg-accent/50 rounded-md">
            <div class="flex items-center gap-3 px-2 py-2">
                <Checkbox
                    checked=task.is_completed
                    aria_label=complete_label
                    on:click=move |_| {
                        run_reporting(action_error, async move {
                            api::toggle_task_completed(id).await.map(drop)
                        });
                    }
                />
                <span class=title_class>{task.title}</span>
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
                {is_overdue
                    .then(|| view! { <Badge variant=BadgeVariant::Destructive>"En retard"</Badge> })}
                <Badge variant=priority_variant(task.priority)>{task.priority.label()}</Badge>
                {TaskActions(actions)}
            </div>
            <Show when=move || expanded.get() == Some(id)>
                <ResourcePanel task_id=id resources=resources.clone() action_error />
            </Show>
        </li>
    }
}

/// Boutons d'une tâche : espace de travail, ressources liées, grenouille, suppression.
#[component]
fn TaskActions(
    id: TaskId,
    title: String,
    is_frog: bool,
    has_resources: bool,
    has_missing: bool,
    expanded: RwSignal<Option<TaskId>>,
    action_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let workspace_label = format!("Ouvrir l'espace de travail de « {title} »");
    let resources_label = format!("Dossiers et fichiers liés à « {title} »");
    let frog_label = if is_frog {
        format!("Retirer « {title} » de la grenouille du jour")
    } else {
        format!("Faire de « {title} » la grenouille du jour")
    };
    let delete_label = format!("Supprimer « {title} »");
    let focus_label = format!("Démarrer un focus sur « {title} »");

    view! {
        {has_resources
            .then(|| {
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        class="size-8"
                        on:click=move |_| run_reporting(action_error, open_workspace(id))
                    >
                        <Icon paths=icons::FOLDER_OPEN />
                        <span class="sr-only">{workspace_label}</span>
                    </Button>
                }
            })}
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=cn(&[HOVER_ACTION, if has_resources { "opacity-100" } else { "" }])
            attr:aria-expanded=move || (expanded.get() == Some(id)).to_string()
            on:click=move |_| {
                expanded.update(|current| {
                    *current = if *current == Some(id) { None } else { Some(id) };
                });
            }
        >
            <Icon paths=icons::PAPERCLIP class=if has_missing { "text-amber-500" } else { "" } />
            <span class="sr-only">{resources_label}</span>
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=HOVER_ACTION
            on:click=move |_| {
                run_reporting(action_error, async move { api::start_focus(id).await.map(drop) });
            }
        >
            <Icon paths=icons::TIMER />
            <span class="sr-only">{focus_label}</span>
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=cn(&[HOVER_ACTION, if is_frog { "opacity-100" } else { "" }])
            on:click=move |_| {
                if is_frog {
                    run_reporting(action_error, api::clear_frog());
                } else {
                    run_reporting(action_error, async move { api::set_frog(id).await.map(drop) });
                }
            }
        >
            <FrogIcon filled=is_frog />
            <span class="sr-only">{frog_label}</span>
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=HOVER_ACTION
            on:click=move |_| run_reporting(action_error, api::delete_task(id))
        >
            <Icon paths=icons::TRASH />
            <span class="sr-only">{delete_label}</span>
        </Button>
    }
}

/// Ouvre l'espace de travail ; les chemins disparus sont signalés sans bloquer les autres.
async fn open_workspace(task_id: TaskId) -> Result<(), ApiError> {
    let report = api::open_task_workspace(task_id).await?;
    if report.missing.is_empty() {
        return Ok(());
    }
    Err(ApiError::Backend(format!(
        "{} élément(s) ouvert(s) ; introuvable(s), à repointer via le trombone : {}",
        report.opened,
        report.missing.join(", ")
    )))
}

/// Pastille de couleur et nom du contexte.
#[component]
pub fn ContextLabel(context: Context) -> impl IntoView {
    // color_hex est contraint par un CHECK SQL (#RRGGBB) : pas d'injection CSS possible.
    let dot_style = format!("background-color: {}", context.color_hex);
    view! {
        <span class="text-muted-foreground inline-flex shrink-0 items-center gap-1.5 text-xs">
            <span class="size-2 rounded-full" style=dot_style aria-hidden="true" />
            {context.name}
        </span>
    }
}

/// Icône « étoile » (Lucide) : pleine pour la grenouille du jour.
#[component]
pub fn FrogIcon(filled: bool) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 24 24"
            fill=if filled { "currentColor" } else { "none" }
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=if filled { "text-amber-500" } else { "" }
            aria-hidden="true"
        >
            <path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" />
        </svg>
    }
}

/// Lance une action asynchrone et affiche son erreur éventuelle au lieu de l'ignorer.
pub fn run_reporting(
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

pub const fn priority_variant(priority: Priority) -> BadgeVariant {
    match priority {
        Priority::High => BadgeVariant::Default,
        Priority::Medium => BadgeVariant::Secondary,
        Priority::Low => BadgeVariant::Outline,
    }
}

pub fn format_due_date(due: NaiveDateTime, today: NaiveDate) -> String {
    if due.date() == today {
        due.format("Aujourd'hui %H:%M").to_string()
    } else {
        due.format("%d/%m %H:%M").to_string()
    }
}

/// Date longue en français, par exemple « lundi 30 novembre ».
pub fn format_long_date(day: NaiveDate) -> String {
    const WEEKDAYS: [&str; 7] = [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ];
    const MONTHS: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    let weekday = WEEKDAYS[day.weekday().num_days_from_monday() as usize];
    let month = MONTHS[day.month0() as usize];
    format!("{weekday} {} {month}", day.day())
}

/// Heure locale du navigateur : chrono n'a pas d'horloge en WebAssembly sans feature dédiée.
pub fn local_now() -> NaiveDateTime {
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

    #[test]
    fn long_date_is_in_french() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 30).expect("date valide");
        assert_eq!(format_long_date(day), "lundi 30 novembre");
    }
}
