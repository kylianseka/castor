use leptos::{
    ev::{self, KeyboardEvent},
    html, logging,
    prelude::*,
    task::spawn_local,
};
use shared::{Context, Task, TaskId};

use super::ui::{Icon, cn, icons};
use crate::api::{self, ApiError};
use crate::screen::Screen;

/// Nombre maximal de lignes « tâche » affichées, pour garder la liste lisible.
const MAX_TASK_ITEMS: usize = 30;

/// Ouverture de la palette, partagée pour que la barre latérale puisse l'ouvrir.
#[derive(Debug, Clone, Copy)]
pub struct PaletteOpen(pub RwSignal<bool>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum PaletteAction {
    Goto(Screen),
    Focus(TaskId),
    OpenWorkspace(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PaletteItem {
    group: &'static str,
    label: String,
    hint: Option<String>,
    action: PaletteAction,
}

/// Palette de commandes (Ctrl+K) : navigation, contextes, focus et espaces de travail.
#[component]
pub fn CommandPalette(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    screen: RwSignal<Screen>,
) -> impl IntoView {
    let open = use_context::<PaletteOpen>()
        .unwrap_or_else(|| PaletteOpen(RwSignal::new(false)))
        .0;
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(0_usize);
    let error = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<html::Input>::new();
    // Rechargées à chaque ouverture : la liste reflète les dernières modifications.
    let tasks = LocalResource::new(move || {
        open.track();
        api::list_open_tasks()
    });
    let items = Memo::new(move |_| {
        let context_list = contexts.get().and_then(Result::ok).unwrap_or_default();
        let task_list = tasks.get().and_then(Result::ok).unwrap_or_default();
        build_items(&query.get(), &context_list, &task_list)
    });

    Effect::new(move |_| {
        query.track();
        selected.set(0);
    });
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        query.set(String::new());
        error.set(None);
        if let Some(input) = input_ref.get()
            && let Err(err) = input.focus()
        {
            logging::error!("focus de la palette impossible : {err:?}");
        }
    });

    let run = move |item: PaletteItem| run_action(item, screen, open, error);

    let on_keydown = move |event: KeyboardEvent| {
        let count = items.with_untracked(Vec::len);
        match event.key().as_str() {
            "ArrowDown" => {
                event.prevent_default();
                selected.update(|index| *index = (*index + 1).min(count.saturating_sub(1)));
            }
            "ArrowUp" => {
                event.prevent_default();
                selected.update(|index| *index = index.saturating_sub(1));
            }
            "Enter" => {
                event.prevent_default();
                if let Some(item) =
                    items.with_untracked(|list| list.get(selected.get_untracked()).cloned())
                {
                    run(item);
                }
            }
            "Escape" => open.set(false),
            _ => {}
        }
    };

    view! {
        <Show when=move || open.get()>
            <div
                class="fixed inset-0 z-50 flex justify-center bg-black/50 px-4 pt-[15vh]"
                on:click=move |_| open.set(false)
            >
                <div
                    role="dialog"
                    aria-modal="true"
                    aria-label="Palette de commandes"
                    class="bg-popover text-popover-foreground flex h-fit w-full max-w-xl flex-col overflow-hidden rounded-lg border shadow-lg"
                    on:click=|event: ev::MouseEvent| event.stop_propagation()
                >
                    <div class="flex items-center gap-2 border-b px-3">
                        <Icon paths=icons::SEARCH class="text-muted-foreground" />
                        // Champ nu, comme le CommandInput de shadcn : pas de bordure ni de
                        // contour de focus, la boîte entière fait office de champ.
                        <input
                            node_ref=input_ref
                            type="text"
                            class="placeholder:text-muted-foreground h-11 w-full bg-transparent py-3 text-sm outline-none focus:outline-none focus-visible:outline-none"
                            placeholder="Rechercher une tâche, un contexte, une action…"
                            aria-label="Rechercher dans la palette"
                            bind:value=query
                            on:keydown=on_keydown
                        />
                    </div>
                    <PaletteResults items selected on_run=Callback::new(run) />
                    <div class="text-muted-foreground flex items-center justify-between border-t px-3 py-2 text-xs">
                        {move || match error.get() {
                            Some(message) => view! { <span class="text-destructive" role="alert">{message}</span> }.into_any(),
                            None => view! { <span>"↑↓ naviguer · Entrée valider · Échap fermer"</span> }.into_any(),
                        }}
                    </div>
                </div>
            </div>
        </Show>
    }
}

/// Exécute l'action choisie ; la palette se ferme en cas de succès,
/// sinon l'erreur s'affiche en bas de la palette.
fn run_action(
    item: PaletteItem,
    screen: RwSignal<Screen>,
    open: RwSignal<bool>,
    error: RwSignal<Option<String>>,
) {
    match item.action {
        PaletteAction::Goto(target) => {
            screen.set(target);
            open.set(false);
        }
        PaletteAction::Focus(task_id) => spawn_local(async move {
            match api::start_focus(task_id).await {
                Ok(_) => open.set(false),
                Err(err) => error.set(Some(err.to_string())),
            }
        }),
        PaletteAction::OpenWorkspace(task_id) => spawn_local(async move {
            match api::open_task_workspace(task_id).await {
                Ok(report) if report.missing.is_empty() => open.set(false),
                Ok(report) => error.set(Some(format!(
                    "Introuvable(s) : {}",
                    report.missing.join(", ")
                ))),
                Err(err) => error.set(Some(err.to_string())),
            }
        }),
    }
}

/// Résultats groupés ; la ligne sélectionnée suit les flèches et la souris.
#[component]
fn PaletteResults(
    items: Memo<Vec<PaletteItem>>,
    selected: RwSignal<usize>,
    on_run: Callback<PaletteItem>,
) -> impl IntoView {
    view! {
        <ul role="listbox" aria-label="Résultats" class="max-h-80 overflow-y-auto p-1 [scrollbar-width:thin]">
            {move || {
                let list = items.get();
                if list.is_empty() {
                    return view! {
                        <li class="text-muted-foreground py-6 text-center text-sm">"Aucun résultat."</li>
                    }
                        .into_any();
                }
                let current = selected.get();
                let mut previous_group = "";
                list.into_iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let heading = (item.group != previous_group).then_some(item.group);
                        previous_group = item.group;
                        let is_selected = index == current;
                        let label = item.label.clone();
                        let hint = item.hint.clone();
                        view! {
                            {heading.map(|group| view! {
                                <li class="text-muted-foreground px-2 pt-2 pb-1 text-xs font-medium" role="presentation">{group}</li>
                            })}
                            <li
                                role="option"
                                aria-selected=is_selected.to_string()
                                class=cn(&[
                                    "flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm",
                                    if is_selected { "bg-accent text-accent-foreground" } else { "" },
                                ])
                                on:mousemove=move |_| selected.set(index)
                                on:click=move |_| on_run.run(item.clone())
                            >
                                <span class="flex-1 truncate">{label}</span>
                                {hint.map(|text| view! { <span class="text-muted-foreground text-xs">{text}</span> })}
                            </li>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </ul>
    }
}

/// Construit les lignes de la palette pour la recherche, sans tenir compte de
/// la casse ni des accents (« ecole » trouve « École »).
fn build_items(query: &str, contexts: &[Context], tasks: &[Task]) -> Vec<PaletteItem> {
    let wanted = normalize(query.trim());
    let keep = |text: &str| wanted.is_empty() || normalize(text).contains(&wanted);
    let mut items = Vec::new();

    for (label, target) in [
        ("Aujourd'hui", Screen::Today),
        ("Paramètres", Screen::Settings),
    ] {
        if keep(label) {
            items.push(PaletteItem {
                group: "Navigation",
                label: label.to_owned(),
                hint: None,
                action: PaletteAction::Goto(target),
            });
        }
    }
    for context in contexts.iter().filter(|context| keep(&context.name)) {
        items.push(PaletteItem {
            group: "Contextes",
            label: context.name.clone(),
            hint: Some("Ouvrir".to_owned()),
            action: PaletteAction::Goto(Screen::Context(context.id)),
        });
    }

    let context_name = |id| {
        contexts
            .iter()
            .find(|context| context.id == id)
            .map(|context| context.name.clone())
    };
    let task_items = tasks
        .iter()
        .filter(|task| keep(&task.title))
        .flat_map(|task| {
            let focus = PaletteItem {
                group: "Tâches",
                label: format!("Focus : {}", task.title),
                hint: context_name(task.context_id),
                action: PaletteAction::Focus(task.id),
            };
            let workspace = (!task.resources.is_empty()).then(|| PaletteItem {
                group: "Tâches",
                label: format!("Ouvrir l'espace de travail : {}", task.title),
                hint: context_name(task.context_id),
                action: PaletteAction::OpenWorkspace(task.id),
            });
            std::iter::once(focus).chain(workspace)
        })
        .take(MAX_TASK_ITEMS);
    items.extend(task_items);
    items
}

/// Minuscules sans accents, pour une recherche tolérante.
fn normalize(raw: &str) -> String {
    raw.chars()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use shared::{LocalResource, Priority, ResourceKind};

    use super::*;

    fn context(id: i64, name: &str) -> Context {
        Context {
            id,
            name: name.to_owned(),
            color_hex: "#737373".to_owned(),
            icon_name: None,
        }
    }

    fn task(id: i64, context_id: i64, title: &str, with_folder: bool) -> Task {
        Task {
            id,
            context_id,
            project_id: None,
            title: title.to_owned(),
            priority: Priority::Low,
            is_frog: false,
            is_completed: false,
            due_date: None,
            estimated_minutes: None,
            created_at: DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
                .expect("date valide")
                .with_timezone(&Utc),
            resources: with_folder
                .then(|| LocalResource {
                    id: 1,
                    task_id: id,
                    kind: ResourceKind::Folder,
                    path: r"D:\M2_Data\TP_Spark".to_owned(),
                    label: None,
                    exists: true,
                })
                .into_iter()
                .collect(),
        }
    }

    fn labels(items: &[PaletteItem]) -> Vec<&str> {
        items.iter().map(|item| item.label.as_str()).collect()
    }

    #[test]
    fn empty_query_lists_navigation_contexts_then_tasks() {
        let items = build_items("", &[context(2, "École")], &[task(10, 2, "TP Spark", true)]);
        assert_eq!(
            labels(&items),
            [
                "Aujourd'hui",
                "Paramètres",
                "École",
                "Focus : TP Spark",
                "Ouvrir l'espace de travail : TP Spark",
            ]
        );
        assert_eq!(items[3].hint.as_deref(), Some("École"));
        assert_eq!(items[3].action, PaletteAction::Focus(10));
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let contexts = [context(2, "École"), context(3, "Perso")];
        let tasks = [
            task(10, 2, "Réviser Spark", false),
            task(11, 3, "Courses", false),
        ];

        assert_eq!(labels(&build_items("ECOLE", &contexts, &tasks)), ["École"]);
        assert_eq!(
            labels(&build_items("reviser", &contexts, &tasks)),
            ["Focus : Réviser Spark"]
        );
        assert_eq!(
            build_items("inexistant", &contexts, &tasks),
            Vec::<PaletteItem>::new()
        );
    }

    #[test]
    fn workspace_action_requires_linked_resources() {
        let items = build_items("spark", &[], &[task(10, 2, "TP Spark", false)]);
        assert_eq!(labels(&items), ["Focus : TP Spark"]);
    }
}
