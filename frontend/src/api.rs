//! Wrappers typés autour de `invoke` de Tauri.

use std::fmt;

use serde::{Serialize, de::DeserializeOwned};
use shared::{PingArgs, PingRequest, PingResponse, command};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    TauriUnavailable,
    Serialize(String),
    Backend(String),
    Deserialize(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TauriUnavailable => {
                write!(
                    f,
                    "runtime Tauri introuvable (page ouverte hors de l'application ?)"
                )
            }
            Self::Serialize(detail) => write!(f, "arguments invalides : {detail}"),
            Self::Backend(detail) => write!(f, "erreur du backend : {detail}"),
            Self::Deserialize(detail) => write!(f, "réponse inattendue : {detail}"),
        }
    }
}

/// Sans `window.__TAURI__`, l'appel extern renverrait `undefined` au lieu d'une promesse
/// et lèverait une exception non capturée : on vérifie donc sa présence avant.
fn is_tauri_available() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__TAURI__"))
        .is_ok_and(|tauri| !tauri.is_undefined())
}

async fn invoke<A: Serialize, R: DeserializeOwned>(command: &str, args: &A) -> Result<R, ApiError> {
    if !is_tauri_available() {
        return Err(ApiError::TauriUnavailable);
    }
    let js_args =
        serde_wasm_bindgen::to_value(args).map_err(|err| ApiError::Serialize(err.to_string()))?;
    let value = tauri_invoke(command, js_args)
        .await
        .map_err(|err| ApiError::Backend(err.as_string().unwrap_or_else(|| format!("{err:?}"))))?;
    serde_wasm_bindgen::from_value(value).map_err(|err| ApiError::Deserialize(err.to_string()))
}

pub async fn ping(message: String) -> Result<PingResponse, ApiError> {
    let args = PingArgs {
        request: PingRequest { message },
    };
    invoke(command::PING, &args).await
}
