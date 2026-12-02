//! Application du thème clair, sombre ou système (classe `dark` sur `<html>`).

use leptos::{logging, prelude::document, task::spawn_local};
use shared::{AppSettings, Theme, event};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = matchMedia)]
    fn match_media(query: &str) -> JsValue;
}

/// Applique le thème enregistré, puis le suit à chaque modification des réglages.
/// Pour les fenêtres secondaires qui n'affichent pas les Paramètres.
pub fn follow_saved() {
    spawn_local(async {
        match crate::api::get_settings().await {
            Ok(settings) => apply(settings.theme),
            Err(err) => logging::error!("lecture du thème impossible : {err}"),
        }
    });
    spawn_local(async {
        let subscription = crate::api::listen(event::SETTINGS_CHANGED, |settings: AppSettings| {
            apply(settings.theme);
        });
        if let Err(err) = subscription.await {
            logging::error!("suivi du thème impossible : {err}");
        }
    });
}

pub fn apply(theme: Theme) {
    let dark = match theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => system_prefers_dark(),
    };
    let Some(root) = document().document_element() else {
        logging::error!("élément racine du document introuvable");
        return;
    };
    let result = if dark {
        root.set_attribute("class", "dark")
    } else {
        root.remove_attribute("class")
    };
    if let Err(err) = result {
        logging::error!("impossible d'appliquer le thème : {err:?}");
    }
}

/// Préférence de Windows, lue au moment de l'application du thème.
fn system_prefers_dark() -> bool {
    let query = match_media("(prefers-color-scheme: dark)");
    js_sys::Reflect::get(&query, &JsValue::from_str("matches"))
        .ok()
        .and_then(|matches| matches.as_bool())
        .unwrap_or(false)
}
