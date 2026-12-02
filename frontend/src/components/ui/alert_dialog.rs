use leptos::{ev, prelude::*};

use super::{Button, ButtonVariant};

/// Boîte de confirmation shadcn pour une action irréversible. Échap ou « Annuler » ferment.
#[component]
pub fn AlertDialog(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(into)] description: Signal<String>,
    #[prop(into)] confirm_label: String,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let title = StoredValue::new(title);
    let confirm_label = StoredValue::new(confirm_label);
    let close_on_escape = window_event_listener(ev::keydown, move |event| {
        if open.get_untracked() && event.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || close_on_escape.remove());

    view! {
        <Show when=move || open.get()>
            <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
                <div
                    role="alertdialog"
                    aria-modal="true"
                    aria-labelledby="alert-dialog-title"
                    aria-describedby="alert-dialog-description"
                    class="bg-background flex w-full max-w-md flex-col gap-4 rounded-lg border p-6 shadow-lg"
                >
                    <h2 id="alert-dialog-title" class="text-lg font-semibold">
                        {title.get_value()}
                    </h2>
                    <p id="alert-dialog-description" class="text-muted-foreground text-sm">
                        {move || description.get()}
                    </p>
                    <div class="flex justify-end gap-2">
                        <Button variant=ButtonVariant::Outline on:click=move |_| open.set(false)>
                            "Annuler"
                        </Button>
                        <Button
                            variant=ButtonVariant::Destructive
                            on:click=move |_| {
                                open.set(false);
                                on_confirm.run(());
                            }
                        >
                            {confirm_label.get_value()}
                        </Button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
