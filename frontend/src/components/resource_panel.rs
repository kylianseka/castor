use leptos::prelude::*;
use shared::{LocalResource, ResourceKind, TaskId};

use super::task_item::run_reporting;
use super::ui::{Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, icons};
use crate::api;

/// Dossiers et fichiers liés à une tâche : ouverture, repointage d'un lien cassé, liaison.
#[component]
pub fn ResourcePanel(
    task_id: TaskId,
    resources: Vec<LocalResource>,
    action_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let rows = if resources.is_empty() {
        view! { <p class="text-muted-foreground px-1 text-xs">"Aucun dossier ni fichier lié."</p> }
            .into_any()
    } else {
        resources
            .into_iter()
            .map(|resource| view! { <ResourceRow resource action_error /> })
            .collect_view()
            .into_any()
    };
    let link = move |kind: ResourceKind| {
        run_reporting(action_error, async move {
            api::link_resource(task_id, kind).await.map(drop)
        });
    };

    view! {
        <div class="bg-background mr-2 mb-2 ml-9 flex flex-col gap-1 rounded-md border p-2">
            {rows}
            <div class="flex flex-wrap gap-1 pt-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on:click=move |_| link(ResourceKind::Folder)
                >
                    <Icon paths=icons::FOLDER />
                    "Lier un dossier"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on:click=move |_| link(ResourceKind::File)
                >
                    <Icon paths=icons::FILE />
                    "Lier un fichier"
                </Button>
            </div>
        </div>
    }
}

#[component]
fn ResourceRow(resource: LocalResource, action_error: RwSignal<Option<String>>) -> impl IntoView {
    let id = resource.id;
    let name = resource.display_name().to_owned();
    let unlink_label = format!("Délier « {name} » (le fichier n'est pas supprimé)");
    let icon = match resource.kind {
        ResourceKind::Folder => icons::FOLDER,
        ResourceKind::File => icons::FILE,
    };
    let action = if resource.exists {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on:click=move |_| run_reporting(action_error, api::open_resource(id))
            >
                "Ouvrir"
            </Button>
        }
        .into_any()
    } else {
        view! {
            <Badge variant=BadgeVariant::Destructive>"Introuvable"</Badge>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on:click=move |_| {
                    run_reporting(action_error, async move {
                        api::relink_resource(id).await.map(drop)
                    });
                }
            >
                "Repointer"
            </Button>
        }
        .into_any()
    };

    view! {
        <div class="flex items-center gap-2 rounded px-1 py-0.5 text-sm">
            <Icon paths=icon class="text-muted-foreground" />
            <span class="flex-1 truncate" title=resource.path>{name}</span>
            {action}
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="size-7"
                on:click=move |_| run_reporting(action_error, api::unlink_resource(id))
            >
                <Icon paths=icons::X />
                <span class="sr-only">{unlink_label}</span>
            </Button>
        </div>
    }
}
