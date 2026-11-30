//! Contrat IPC entre le backend Tauri et le frontend Leptos.
//!
//! Chaque commande Tauri a un type de requête et un type de réponse définis ici,
//! afin que les deux côtés restent synchronisés à la compilation.

use serde::{Deserialize, Serialize};

/// Noms des commandes Tauri, partagés pour éviter les fautes de frappe côté frontend.
pub mod command {
    pub const PING: &str = "ping";
}

/// Arguments de la commande `ping`.
///
/// Tauri attend les arguments d'une commande sous forme d'objet dont les clés
/// correspondent aux noms des paramètres de la fonction Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingArgs {
    pub request: PingRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingRequest {
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingResponse {
    pub reply: String,
    pub backend_version: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_args_serialize_with_request_key() {
        let args = PingArgs {
            request: PingRequest {
                message: "hello".to_owned(),
            },
        };

        let json = serde_json::to_value(&args).expect("serialisation");

        assert_eq!(
            json,
            serde_json::json!({ "request": { "message": "hello" } })
        );
    }

    #[test]
    fn ping_response_round_trips() {
        let response = PingResponse {
            reply: "pong".to_owned(),
            backend_version: "0.1.0".to_owned(),
        };

        let json = serde_json::to_string(&response).expect("serialisation");
        let decoded: PingResponse = serde_json::from_str(&json).expect("deserialisation");

        assert_eq!(decoded, response);
    }
}
