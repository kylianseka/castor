use chrono::{NaiveDateTime, NaiveTime};
use leptos::{ev::SubmitEvent, prelude::*};
use shared::{Context, ContextId, NewTask, Priority};

use super::task_item::{local_now, run_reporting};
use super::ui::{Button, Input, NativeSelect};
use crate::api::{self, ApiError};

/// Format produit par `<input type="datetime-local">`.
const DATETIME_LOCAL_FORMAT: &str = "%Y-%m-%dT%H:%M";

/// Saisie d'une tâche : titre, contexte, priorité et échéance facultative.
///
/// `default_context` présélectionne un contexte (sinon le premier, Inbox) ;
/// `due_today` pré-remplit l'échéance pour que la tâche apparaisse dans « Aujourd'hui ».
#[component]
pub fn NewTaskForm(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    action_error: RwSignal<Option<String>>,
    #[prop(default = None)] default_context: Option<ContextId>,
    #[prop(default = false)] due_today: bool,
) -> impl IntoView {
    let initial_due = move || {
        if due_today {
            default_due_for(local_now())
                .format(DATETIME_LOCAL_FORMAT)
                .to_string()
        } else {
            String::new()
        }
    };
    let title = RwSignal::new(String::new());
    let context = RwSignal::new(default_context.map_or_default(|id| id.to_string()));
    let priority = RwSignal::new(priority_value(Priority::Low).to_owned());
    let due = RwSignal::new(initial_due());

    let submit = move || {
        let raw_title = title.get();
        if raw_title.trim().is_empty() {
            return;
        }
        let parsed = parse_due(&due.get()).and_then(|due_date| {
            selected_context(&context.get(), contexts.get_untracked())
                .map(|context_id| (context_id, due_date))
        });
        let (context_id, due_date) = match parsed {
            Ok(values) => values,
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
            due.set(initial_due());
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
            {move || {
                contexts
                    .get()
                    .and_then(Result::ok)
                    .map(|list| {
                        let current = context.get_untracked();
                        view! {
                            <NativeSelect value=context aria_label="Contexte">
                                {list
                                    .into_iter()
                                    .map(|item| {
                                        let value = item.id.to_string();
                                        let selected = value == current;
                                        view! {
                                            <option value=value selected=selected>
                                                {item.name}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </NativeSelect>
                        }
                    })
            }}
            <NativeSelect value=priority aria_label="Priorité">
                {[Priority::Low, Priority::Medium, Priority::High]
                    .into_iter()
                    .map(|level| {
                        view! { <option value=priority_value(level)>{level.label()}</option> }
                    })
                    .collect_view()}
            </NativeSelect>
            <Input value=due input_type="datetime-local" aria_label="Échéance" class="w-auto" />
            <Button on:click=move |_| submit()>"Ajouter"</Button>
        </form>
    }
}

/// Contexte choisi dans la liste ; sans choix explicite, le premier (Inbox).
fn selected_context(
    value: &str,
    contexts: Option<Result<Vec<Context>, ApiError>>,
) -> Result<ContextId, String> {
    if let Ok(id) = value.parse::<ContextId>() {
        return Ok(id);
    }
    contexts
        .and_then(Result::ok)
        .and_then(|list| list.first().map(|context| context.id))
        .ok_or_else(|| "les contextes ne sont pas encore chargés".to_owned())
}

/// Aujourd'hui 18:00, ou 23:59 si 18:00 est déjà passé (pas de tâche « en retard » à la création).
fn default_due_for(now: NaiveDateTime) -> NaiveDateTime {
    let evening = NaiveTime::from_hms_opt(18, 0, 0).unwrap_or_default();
    let late = NaiveTime::from_hms_opt(23, 59, 0).unwrap_or_default();
    let today = now.date();
    if now.time() < evening {
        today.and_time(evening)
    } else {
        today.and_time(late)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S").expect("date valide")
    }

    fn contexts() -> Vec<Context> {
        vec![Context {
            id: 1,
            name: "Inbox".to_owned(),
            color_hex: "#737373".to_owned(),
            icon_name: None,
        }]
    }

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
            Ok(Some(at("2026-12-04T14:00:00")))
        );
        assert!(parse_due("vendredi").is_err());
    }

    #[test]
    fn explicit_context_wins_and_empty_choice_falls_back_to_first() {
        assert_eq!(selected_context("3", Some(Ok(contexts()))), Ok(3));
        assert_eq!(selected_context("", Some(Ok(contexts()))), Ok(1));
        assert!(selected_context("", None).is_err());
    }

    #[test]
    fn default_due_is_this_evening_or_end_of_day() {
        assert_eq!(
            default_due_for(at("2026-11-30T10:00:00")),
            at("2026-11-30T18:00:00")
        );
        assert_eq!(
            default_due_for(at("2026-11-30T19:30:00")),
            at("2026-11-30T23:59:00")
        );
    }
}
