use leptos::{logging, prelude::*};

use crate::api;
use crate::components::ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardFooter, CardHeader, CardTitle, Input,
};

/// Écran de démonstration de la Phase 0 : aller-retour IPC et design system.
#[component]
pub fn App() -> impl IntoView {
    let is_dark = RwSignal::new(false);
    Effect::new(move |_| apply_theme(is_dark.get()));

    view! {
        <main class="mx-auto flex min-h-screen max-w-3xl flex-col gap-6 p-8">
            <header class="flex items-center justify-between">
                <div>
                    <h1 class="text-2xl font-semibold tracking-tight">"TaskFlow Desktop"</h1>
                    <p class="text-muted-foreground text-sm">
                        "Phase 0 : socle Tauri 2 + Leptos + design system shadcn"
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on:click=move |_| is_dark.update(|dark| *dark = !*dark)
                >
                    {move || if is_dark.get() { "Thème clair" } else { "Thème sombre" }}
                </Button>
            </header>
            <PingCard />
            <ShowcaseCard />
        </main>
    }
}

#[component]
fn PingCard() -> impl IntoView {
    let message = RwSignal::new("Bonjour TaskFlow".to_owned());
    let ping_action = Action::new_local(|message: &String| api::ping(message.clone()));

    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Aller-retour IPC"</CardTitle>
                <CardDescription>
                    "Le frontend WASM appelle la commande Rust « ping » via invoke()."
                </CardDescription>
            </CardHeader>
            <CardContent class="flex gap-2">
                <Input value=message placeholder="Message à envoyer" aria_label="Message à envoyer" />
                <Button
                    disabled=ping_action.pending()
                    on:click=move |_| {
                        ping_action.dispatch(message.get());
                    }
                >
                    "Ping"
                </Button>
            </CardContent>
            <CardFooter class="gap-2">
                {move || match ping_action.value().get() {
                    None => view! { <Badge variant=BadgeVariant::Outline>"En attente"</Badge> }.into_any(),
                    Some(Ok(response)) => view! {
                        <Badge>"OK"</Badge>
                        <span class="text-sm">{response.reply}</span>
                        <Badge variant=BadgeVariant::Secondary>
                            {format!("backend v{}", response.backend_version)}
                        </Badge>
                    }
                        .into_any(),
                    Some(Err(err)) => view! {
                        <Badge variant=BadgeVariant::Destructive>"Erreur"</Badge>
                        <span class="text-destructive text-sm">{err.to_string()}</span>
                    }
                        .into_any(),
                }}
            </CardFooter>
        </Card>
    }
}

#[component]
fn ShowcaseCard() -> impl IntoView {
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Composants de base"</CardTitle>
                <CardDescription>"Variantes portées depuis shadcn/ui."</CardDescription>
            </CardHeader>
            <CardContent class="flex flex-col gap-4">
                <div class="flex flex-wrap gap-2">
                    <Button>"Default"</Button>
                    <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                    <Button variant=ButtonVariant::Outline>"Outline"</Button>
                    <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                    <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
                    <Button variant=ButtonVariant::Link>"Link"</Button>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <Button size=ButtonSize::Sm>"Petit"</Button>
                    <Button>"Normal"</Button>
                    <Button size=ButtonSize::Lg>"Grand"</Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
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
                            <path d="M5 12h14" />
                            <path d="M12 5v14" />
                        </svg>
                        <span class="sr-only">"Ajouter"</span>
                    </Button>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Badge>"Haute"</Badge>
                    <Badge variant=BadgeVariant::Secondary>"Moyenne"</Badge>
                    <Badge variant=BadgeVariant::Outline>"Basse"</Badge>
                    <Badge variant=BadgeVariant::Destructive>"En retard"</Badge>
                </div>
            </CardContent>
        </Card>
    }
}

fn apply_theme(is_dark: bool) {
    let Some(root) = document().document_element() else {
        logging::error!("élément racine du document introuvable");
        return;
    };
    let result = if is_dark {
        root.set_attribute("class", "dark")
    } else {
        root.remove_attribute("class")
    };
    if let Err(err) = result {
        logging::error!("impossible d'appliquer le thème : {err:?}");
    }
}
