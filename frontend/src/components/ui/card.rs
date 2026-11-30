use leptos::prelude::*;

use super::cn;

#[component]
pub fn Card(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&[
        "bg-card text-card-foreground flex flex-col gap-6 rounded-xl border py-6 shadow-sm",
        &class,
    ]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CardHeader(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&["grid auto-rows-min items-start gap-1.5 px-6", &class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CardTitle(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&["leading-none font-semibold", &class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CardDescription(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&["text-muted-foreground text-sm", &class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CardContent(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&["px-6", &class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CardFooter(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let classes = cn(&["flex items-center px-6", &class]);
    view! { <div class=classes>{children()}</div> }
}
