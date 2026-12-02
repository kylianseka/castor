use leptos::{ev, prelude::*, task::spawn_local};
use shared::{
    AppSettings, CONTEXT_PALETTE, Context, ContextId, ContextInput, FALLBACK_CONTEXT, FolderOpener,
    Theme,
};

use super::ui::{
    AlertDialog, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader,
    CardTitle, Checkbox, Icon, Input, TabsList, TabsTrigger, cn, icons,
};
use crate::api::{self, ApiError};

/// Résultat de la dernière modification, affiché sous les onglets.
type Status = RwSignal<Option<Result<String, String>>>;

/// Écran Paramètres : contextes, apparence, raccourci de capture, Pomodoro, ouverture.
#[component]
pub fn SettingsPanel(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    settings: LocalResource<Result<AppSettings, ApiError>>,
) -> impl IntoView {
    let tab = RwSignal::new("contexts");
    let status: Status = RwSignal::new(None);
    Effect::new(move |_| {
        tab.track();
        status.set(None);
    });

    view! {
        <div class="mx-auto flex max-w-3xl flex-col gap-6 p-8">
            <header>
                <h1 class="text-2xl font-semibold tracking-tight">"Paramètres"</h1>
                <p class="text-muted-foreground text-sm">
                    "Les réglages sont enregistrés localement et appliqués immédiatement."
                </p>
            </header>
            <TabsList aria_label="Sections des paramètres">
                <TabsTrigger value="contexts" active=tab>"Contextes"</TabsTrigger>
                <TabsTrigger value="appearance" active=tab>"Apparence"</TabsTrigger>
                <TabsTrigger value="capture" active=tab>"Capture"</TabsTrigger>
                <TabsTrigger value="pomodoro" active=tab>"Pomodoro"</TabsTrigger>
                <TabsTrigger value="opening" active=tab>"Ouverture"</TabsTrigger>
            </TabsList>
            {move || {
                status
                    .get()
                    .map(|outcome| match outcome {
                        Ok(message) => {
                            view! { <p class="text-sm text-emerald-600 dark:text-emerald-400" role="status">{message}</p> }
                                .into_any()
                        }
                        Err(message) => {
                            view! { <p class="text-destructive text-sm" role="alert">{message}</p> }
                                .into_any()
                        }
                    })
            }}
            {move || {
                if tab.get() == "contexts" {
                    return view! { <ContextsSettings contexts status /> }.into_any();
                }
                match settings.get() {
                    None => view! { <p class="text-muted-foreground text-sm">"Chargement…"</p> }.into_any(),
                    Some(Err(err)) => {
                        view! { <p class="text-destructive text-sm" role="alert">{err.to_string()}</p> }
                            .into_any()
                    }
                    Some(Ok(current)) => match tab.get() {
                        "appearance" => view! { <AppearanceSettings current status /> }.into_any(),
                        "capture" => view! { <CaptureSettings current status /> }.into_any(),
                        "pomodoro" => view! { <PomodoroSettings current status /> }.into_any(),
                        _ => view! { <OpeningSettings current status /> }.into_any(),
                    },
                }
            }}
        </div>
    }
}

/// Enregistre des réglages complets et affiche le résultat.
fn save_settings(settings: AppSettings, status: Status, success: &'static str) {
    spawn_local(async move {
        match api::update_settings(settings).await {
            Ok(_) => status.set(Some(Ok(success.to_owned()))),
            Err(err) => status.set(Some(Err(err.to_string()))),
        }
    });
}

#[component]
fn ContextsSettings(
    contexts: LocalResource<Result<Vec<Context>, ApiError>>,
    status: Status,
) -> impl IntoView {
    let pending_delete = RwSignal::new(None::<(ContextId, String, u32)>);
    let dialog_open = RwSignal::new(false);
    let description = Signal::derive(move || {
        pending_delete.get().map_or_default(|(_, name, count)| {
            format!(
                "« {name} » et ses {count} tâche(s) seront supprimés définitivement. \
                 Les fichiers liés restent sur le disque."
            )
        })
    });
    let on_confirm = Callback::new(move |()| {
        let Some((id, name, _)) = pending_delete.get_untracked() else {
            return;
        };
        spawn_local(async move {
            match api::delete_context(id).await {
                Ok(()) => status.set(Some(Ok(format!("Contexte « {name} » supprimé.")))),
                Err(err) => status.set(Some(Err(err.to_string()))),
            }
        });
    });

    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Contextes"</CardTitle>
                <CardDescription>
                    "Renomme, recolore ou supprime tes domaines d'activité. Inbox reçoit les captures sans #contexte : il peut changer de couleur mais pas de nom."
                </CardDescription>
            </CardHeader>
            <CardContent class="flex flex-col gap-2">
                {move || match contexts.get() {
                    None => view! { <p class="text-muted-foreground text-sm">"Chargement…"</p> }.into_any(),
                    Some(Err(err)) => {
                        view! { <p class="text-destructive text-sm" role="alert">{err.to_string()}</p> }
                            .into_any()
                    }
                    Some(Ok(list)) => {
                        list.into_iter()
                            .map(|context| {
                                view! { <ContextEditor context status pending_delete dialog_open /> }
                            })
                            .collect_view()
                            .into_any()
                    }
                }}
                <NewContextForm status />
            </CardContent>
        </Card>
        <AlertDialog
            open=dialog_open
            title="Supprimer ce contexte ?"
            description=description
            confirm_label="Supprimer"
            on_confirm=on_confirm
        />
    }
}

#[component]
fn ContextEditor(
    context: Context,
    status: Status,
    pending_delete: RwSignal<Option<(ContextId, String, u32)>>,
    dialog_open: RwSignal<bool>,
) -> impl IntoView {
    let id = context.id;
    let is_fallback = context.name == FALLBACK_CONTEXT;
    let saved = StoredValue::new((context.name.clone(), context.color_hex.clone()));
    let name = RwSignal::new(context.name.clone());
    let color = RwSignal::new(context.color_hex);
    let is_dirty = move || saved.with_value(|(n, c)| name.get() != *n || color.get() != *c);

    let save = move || {
        let input = ContextInput {
            name: name.get(),
            color_hex: color.get(),
        };
        spawn_local(async move {
            match api::update_context(id, input).await {
                Ok(updated) => status.set(Some(Ok(format!("« {} » enregistré.", updated.name)))),
                Err(err) => status.set(Some(Err(err.to_string()))),
            }
        });
    };
    let ask_delete = move || {
        let name = name.get_untracked();
        spawn_local(async move {
            match api::count_context_tasks(id).await {
                Ok(count) => {
                    pending_delete.set(Some((id, name, count)));
                    dialog_open.set(true);
                }
                Err(err) => status.set(Some(Err(err.to_string()))),
            }
        });
    };
    let delete_label = format!("Supprimer le contexte « {} »", context.name);

    view! {
        <div class="flex flex-wrap items-center gap-3 rounded-md border px-3 py-2">
            {if is_fallback {
                view! { <span class="min-w-40 flex-1 text-sm font-medium">{context.name}</span> }
                    .into_any()
            } else {
                view! {
                    <Input value=name aria_label="Nom du contexte" class="h-8 min-w-40 flex-1" />
                }
                    .into_any()
            }}
            <ColorPicker color />
            <Show when=is_dirty>
                <Button size=ButtonSize::Sm on:click=move |_| save()>"Enregistrer"</Button>
            </Show>
            {(!is_fallback)
                .then(|| {
                    view! {
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            class="size-8"
                            on:click=move |_| ask_delete()
                        >
                            <Icon paths=icons::TRASH />
                            <span class="sr-only">{delete_label}</span>
                        </Button>
                    }
                })}
        </div>
    }
}

#[component]
fn NewContextForm(status: Status) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let color = RwSignal::new(CONTEXT_PALETTE[6].to_owned());
    let submit = move || {
        if name.get().trim().is_empty() {
            return;
        }
        let input = ContextInput {
            name: name.get(),
            color_hex: color.get(),
        };
        spawn_local(async move {
            match api::create_context(input).await {
                Ok(created) => {
                    name.set(String::new());
                    status.set(Some(Ok(format!("Contexte « {} » ajouté.", created.name))));
                }
                Err(err) => status.set(Some(Err(err.to_string()))),
            }
        });
    };

    view! {
        <form
            class="flex flex-wrap items-center gap-3 rounded-md border border-dashed px-3 py-2"
            on:submit=move |ev: ev::SubmitEvent| {
                ev.prevent_default();
                submit();
            }
        >
            <Input
                value=name
                placeholder="Nouveau contexte…"
                aria_label="Nom du nouveau contexte"
                class="h-8 min-w-40 flex-1"
            />
            <ColorPicker color />
            <Button size=ButtonSize::Sm on:click=move |_| submit()>"Ajouter"</Button>
        </form>
    }
}

/// Pastilles de la palette ; la couleur choisie est entourée.
#[component]
fn ColorPicker(color: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Couleur">
            {CONTEXT_PALETTE
                .into_iter()
                .map(|swatch| {
                    let is_selected = move || color.get() == swatch;
                    view! {
                        <button
                            type="button"
                            role="radio"
                            aria-checked=move || is_selected().to_string()
                            aria-label=format!("Couleur {swatch}")
                            class=move || {
                                cn(&[
                                    "size-5 rounded-full outline-none ring-offset-2 ring-offset-background focus-visible:ring-2 focus-visible:ring-ring",
                                    if is_selected() { "ring-2 ring-foreground" } else { "" },
                                ])
                            }
                            style=format!("background-color: {swatch}")
                            on:click=move |_| color.set(swatch.to_owned())
                        />
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
fn AppearanceSettings(current: AppSettings, status: Status) -> impl IntoView {
    let selected = current.theme;
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Apparence"</CardTitle>
                <CardDescription>"« Système » suit le mode clair ou sombre de Windows."</CardDescription>
            </CardHeader>
            <CardContent class="flex gap-2">
                {Theme::ALL
                    .into_iter()
                    .map(|theme| {
                        let settings = AppSettings {
                            theme,
                            ..current.clone()
                        };
                        view! {
                            <Button
                                variant=if theme == selected {
                                    ButtonVariant::Default
                                } else {
                                    ButtonVariant::Outline
                                }
                                attr:aria-pressed=(theme == selected).to_string()
                                on:click=move |_| save_settings(settings.clone(), status, "Thème appliqué.")
                            >
                                {theme.label()}
                            </Button>
                        }
                    })
                    .collect_view()}
            </CardContent>
        </Card>
    }
}

#[component]
fn CaptureSettings(current: AppSettings, status: Status) -> impl IntoView {
    let recording = RwSignal::new(false);
    let shortcut = current.capture_shortcut.clone();
    let base = StoredValue::new(current);
    let listener = window_event_listener(ev::keydown, move |event| {
        if !recording.get_untracked() {
            return;
        }
        event.prevent_default();
        if event.key() == "Escape" {
            recording.set(false);
            return;
        }
        let pressed = [
            event.shift_key(),
            event.ctrl_key(),
            event.alt_key(),
            event.meta_key(),
        ];
        let Some(combination) = shortcut_from_keys(pressed, &event.code()) else {
            return;
        };
        recording.set(false);
        let settings = AppSettings {
            capture_shortcut: combination,
            ..base.get_value()
        };
        save_settings(settings, status, "Raccourci de capture modifié.");
    });
    on_cleanup(move || listener.remove());

    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Raccourci de capture"</CardTitle>
                <CardDescription>
                    "Ouvre la fenêtre de saisie rapide depuis n'importe quelle application. Il doit contenir Ctrl, Alt ou Win."
                </CardDescription>
            </CardHeader>
            <CardContent class="flex flex-wrap items-center gap-3">
                <kbd class="bg-muted rounded-md border px-2 py-1 font-mono text-sm">
                    {humanize_shortcut(&shortcut)}
                </kbd>
                <Button
                    variant=ButtonVariant::Outline
                    on:click=move |_| recording.set(true)
                >
                    {move || if recording.get() { "Appuie sur la combinaison…" } else { "Modifier" }}
                </Button>
                <Show when=move || recording.get()>
                    <span class="text-muted-foreground text-xs">"Échap pour annuler"</span>
                </Show>
            </CardContent>
        </Card>
    }
}

#[component]
fn PomodoroSettings(current: AppSettings, status: Status) -> impl IntoView {
    let work = RwSignal::new(current.pomodoro_work_minutes.to_string());
    let pause = RwSignal::new(current.pomodoro_break_minutes.to_string());
    let opens_workspace = current.focus_opens_workspace;
    let base = StoredValue::new(current);
    let submit = move || {
        let (Ok(work_minutes), Ok(break_minutes)) = (work.get().parse(), pause.get().parse())
        else {
            status.set(Some(Err(
                "les durées doivent être des nombres entiers de minutes".to_owned(),
            )));
            return;
        };
        let settings = AppSettings {
            pomodoro_work_minutes: work_minutes,
            pomodoro_break_minutes: break_minutes,
            ..base.get_value()
        };
        save_settings(settings, status, "Durées Pomodoro enregistrées.");
    };

    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Pomodoro"</CardTitle>
                <CardDescription>"Durées en minutes, entre 1 et 120. Le chronomètre arrive en semaine 4."</CardDescription>
            </CardHeader>
            <CardContent>
                <form
                    class="flex flex-wrap items-end gap-4"
                    on:submit=move |ev: ev::SubmitEvent| {
                        ev.prevent_default();
                        submit();
                    }
                >
                    <label class="flex flex-col gap-1.5 text-sm font-medium">
                        "Effort"
                        <Input value=work input_type="number" aria_label="Durée d'effort en minutes" class="w-28" />
                    </label>
                    <label class="flex flex-col gap-1.5 text-sm font-medium">
                        "Pause"
                        <Input value=pause input_type="number" aria_label="Durée de pause en minutes" class="w-28" />
                    </label>
                    <Button on:click=move |_| submit()>"Enregistrer"</Button>
                </form>
                <label class="mt-4 flex items-center gap-2 text-sm">
                    <Checkbox
                        checked=opens_workspace
                        aria_label="Ouvrir l'espace de travail au démarrage du focus"
                        on:click=move |_| {
                            let settings = AppSettings {
                                focus_opens_workspace: !opens_workspace,
                                ..base.get_value()
                            };
                            save_settings(settings, status, "Option du focus enregistrée.");
                        }
                    />
                    "Ouvrir les dossiers et fichiers liés au démarrage du focus"
                </label>
            </CardContent>
        </Card>
    }
}

#[component]
fn OpeningSettings(current: AppSettings, status: Status) -> impl IntoView {
    let selected = current.folder_opener;
    let vscode_path = current.vscode_path.clone();
    let base = StoredValue::new(current);
    let choose_executable = move || {
        spawn_local(async move {
            match api::pick_vscode_path().await {
                Ok(Some(path)) => {
                    let settings = AppSettings {
                        folder_opener: FolderOpener::VsCode,
                        vscode_path: Some(path),
                        ..base.get_value()
                    };
                    save_settings(settings, status, "VS Code sera utilisé pour les dossiers.");
                }
                Ok(None) => {}
                Err(err) => status.set(Some(Err(err.to_string()))),
            }
        });
    };

    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Ouverture des dossiers"</CardTitle>
                <CardDescription>
                    "Application utilisée pour les dossiers liés aux tâches. Les fichiers s'ouvrent toujours avec leur application par défaut."
                </CardDescription>
            </CardHeader>
            <CardContent class="flex flex-col gap-4">
                <div class="flex gap-2">
                    {FolderOpener::ALL
                        .into_iter()
                        .map(|opener| {
                            let settings = AppSettings {
                                folder_opener: opener,
                                ..base.get_value()
                            };
                            view! {
                                <Button
                                    variant=if opener == selected {
                                        ButtonVariant::Default
                                    } else {
                                        ButtonVariant::Outline
                                    }
                                    attr:aria-pressed=(opener == selected).to_string()
                                    on:click=move |_| {
                                        save_settings(settings.clone(), status, "Ouverture des dossiers enregistrée.");
                                    }
                                >
                                    {opener.label()}
                                </Button>
                            }
                        })
                        .collect_view()}
                </div>
                {(selected == FolderOpener::VsCode)
                    .then(|| {
                        view! {
                            <div class="flex flex-wrap items-center gap-3 text-sm">
                                {match vscode_path {
                                    Some(path) => {
                                        view! { <code class="bg-muted rounded px-2 py-1 text-xs">{path}</code> }
                                            .into_any()
                                    }
                                    None => {
                                        view! {
                                            <span class="text-amber-600 dark:text-amber-400">
                                                "VS Code n'a pas été trouvé automatiquement : indique Code.exe."
                                            </span>
                                        }
                                            .into_any()
                                    }
                                }}
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| choose_executable()
                                >
                                    "Choisir Code.exe"
                                </Button>
                            </div>
                        }
                    })}
            </CardContent>
        </Card>
    }
}

/// Modificateurs dans l'ordre canonique de `global-hotkey`.
const MODIFIER_NAMES: [&str; 4] = ["shift", "control", "alt", "super"];

/// Construit un raccourci au format `global-hotkey` depuis une touche pressée.
/// `pressed` suit l'ordre de `MODIFIER_NAMES`. `None` tant que seule une touche
/// de modification est enfoncée.
fn shortcut_from_keys(pressed: [bool; 4], code: &str) -> Option<String> {
    let is_modifier = ["Control", "Shift", "Alt", "Meta", "OS"]
        .iter()
        .any(|prefix| code.starts_with(prefix));
    if is_modifier || code.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = MODIFIER_NAMES
        .into_iter()
        .zip(pressed)
        .filter_map(|(name, is_pressed)| is_pressed.then_some(name))
        .collect();
    parts.push(code);
    Some(parts.join("+"))
}

/// « shift+control+Space » devient « Maj + Ctrl + Espace ».
fn humanize_shortcut(raw: &str) -> String {
    raw.split('+')
        .map(|part| match part {
            "shift" => "Maj".to_owned(),
            "control" => "Ctrl".to_owned(),
            "alt" => "Alt".to_owned(),
            "super" => "Win".to_owned(),
            "Space" => "Espace".to_owned(),
            other => other
                .strip_prefix("Key")
                .or_else(|| other.strip_prefix("Digit"))
                .unwrap_or(other)
                .to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_is_built_in_canonical_modifier_order() {
        assert_eq!(
            shortcut_from_keys([true, true, false, false], "Space"),
            Some("shift+control+Space".to_owned())
        );
        assert_eq!(
            shortcut_from_keys([false, true, true, false], "KeyK"),
            Some("control+alt+KeyK".to_owned())
        );
    }

    #[test]
    fn lone_modifiers_do_not_produce_a_shortcut() {
        assert_eq!(
            shortcut_from_keys([false, true, false, false], "ControlLeft"),
            None
        );
        assert_eq!(
            shortcut_from_keys([true, false, false, false], "ShiftRight"),
            None
        );
    }

    #[test]
    fn shortcuts_are_displayed_in_french() {
        assert_eq!(
            humanize_shortcut("shift+control+Space"),
            "Maj + Ctrl + Espace"
        );
        assert_eq!(humanize_shortcut("control+alt+KeyK"), "Ctrl + Alt + K");
        assert_eq!(humanize_shortcut("control+Digit1"), "Ctrl + 1");
    }
}
